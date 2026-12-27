-- ieo coordinator DB schema v0 (02-03). PostgreSQL 17.
-- Pre-release: `CREATE ... IF NOT EXISTS` only creates missing objects and does not alter
-- existing tables, so a dev DB created from an earlier commit of this PR must be recreated.
-- Every write goes through one transaction per request; a non-2xx answer rolls it back,
-- so a refused request leaves 0 rows behind (OpenAPI: "Every non-2xx response leaves
-- server state unchanged").

CREATE TABLE IF NOT EXISTS schema_meta (
    k text PRIMARY KEY,
    v text NOT NULL
);

CREATE OR REPLACE FUNCTION iso(t timestamptz) RETURNS text
    LANGUAGE sql IMMUTABLE AS
$$ SELECT to_char(t AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') $$;

-- Registered SprintSpec v0 revisions. Immutable once stored, except that the stored
-- mode only widens (draft → executable, 01-07) and the semantic review is recorded once.
CREATE TABLE IF NOT EXISTS sprint_revisions (
    sprint_id          text        NOT NULL,
    revision           bigint      NOT NULL CHECK (revision >= 1),
    repo_id            text        NOT NULL,
    digest             text        NOT NULL CHECK (digest ~ '^[a-f0-9]{64}$'),
    spec               jsonb       NOT NULL,
    mode               text        NOT NULL CHECK (mode IN ('draft', 'executable')),
    registration_state text        NOT NULL CHECK (registration_state IN ('draft', 'ready')),
    review_state       text        NOT NULL DEFAULT 'pending_semantic_review'
                       CHECK (review_state IN ('pending_semantic_review', 'semantic_review_passed', 'semantic_review_rejected')),
    registered_by      text        NOT NULL,
    registered_at      timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (sprint_id, revision)
);

-- Semantic review (P01) is separate from the format/reference check that registration runs.
-- One decision per revision; the reviewer must differ from the registrant (policy G3).
CREATE TABLE IF NOT EXISTS semantic_reviews (
    sprint_id   text        NOT NULL,
    revision    bigint      NOT NULL,
    digest      text        NOT NULL,
    decision    text        NOT NULL CHECK (decision IN ('passed', 'rejected')),
    reason      text        NOT NULL,
    reviewer    text        NOT NULL,
    reviewed_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (sprint_id, revision),
    FOREIGN KEY (sprint_id, revision) REFERENCES sprint_revisions (sprint_id, revision)
);

-- Stored answers of idempotent client requests, scoped per principal and endpoint.
CREATE TABLE IF NOT EXISTS idempotency (
    principal   text        NOT NULL,
    endpoint    text        NOT NULL,
    key         text        NOT NULL,
    body_digest text        NOT NULL,
    mode        text        NOT NULL,
    response    jsonb       NOT NULL,
    stored_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (principal, endpoint, key)
);

-- Every (assignment, generation) the coordinator issued. Append-only history: rows are
-- never updated or deleted. `target_sha` is the coordinator's record (never an agent body).
CREATE TABLE IF NOT EXISTS assignments (
    assignment_id   text        NOT NULL,
    generation      bigint      NOT NULL CHECK (generation >= 0),
    repo_id         text        NOT NULL,
    role            text        NOT NULL CHECK (role IN ('development', 'guardrail')),
    sprint_id       text        NOT NULL,
    sprint_revision bigint      NOT NULL,
    task_id         text        NOT NULL,
    target_sha      text        NOT NULL CHECK (target_sha ~ '^[a-f0-9]{40,64}$'),
    issued_by       text        NOT NULL,
    policy_digest   text        NOT NULL,
    request         jsonb       NOT NULL,
    issued_at       timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (assignment_id, generation),
    FOREIGN KEY (sprint_id, sprint_revision) REFERENCES sprint_revisions (sprint_id, revision)
);

-- The one current (assignment, generation) per (repo, role): the ownership/permission head.
-- Changed only by compare-and-swap on the previous head under a row lock.
CREATE TABLE IF NOT EXISTS assignment_heads (
    repo_id       text   NOT NULL,
    role          text   NOT NULL,
    assignment_id text   NOT NULL,
    generation    bigint NOT NULL,
    PRIMARY KEY (repo_id, role),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

-- Cumulative attempts per (sprint, task, role) across assignments and generations (policy G4/G5).
CREATE TABLE IF NOT EXISTS task_attempts (
    sprint_id     text    NOT NULL,
    task_id       text    NOT NULL,
    role          text    NOT NULL,
    issued        bigint  NOT NULL DEFAULT 0,
    limit_reached boolean NOT NULL DEFAULT false,
    -- ceiling at which the one decision request was recorded (a raised ceiling asks again)
    reached_ceiling bigint,
    PRIMARY KEY (sprint_id, task_id, role)
);

-- Progress report v0 events (claims and verified reports), append-only. `sprint_seq` is the
-- commit order within a sprint: inserts take a per-sprint advisory lock held to commit, so a
-- later sequence number never becomes visible before an earlier one (cursor safety).
CREATE TABLE IF NOT EXISTS events (
    sprint_id      text        NOT NULL,
    sprint_seq     bigint      NOT NULL,
    scope_repo     text        NOT NULL,
    scope_role     text        NOT NULL CHECK (scope_role IN ('development', 'guardrail', 'coordinator')),
    event_id       text        NOT NULL,
    event_revision bigint      NOT NULL,
    task_id        text,
    report_type    text        NOT NULL,
    evidence_level text        NOT NULL CHECK (evidence_level IN ('claim', 'verified')),
    disposition    text        CHECK (disposition IN ('current', 'preserved_late')),
    assignment_id  text,
    generation     bigint,
    attributed_sha text,
    policy_digest  text,
    report         jsonb       NOT NULL,
    stored_at      timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (sprint_id, sprint_seq),
    UNIQUE (scope_repo, scope_role, event_id, event_revision),
    -- a claim is stored only with its disposition and the coordinator's SHA attribution
    CHECK (evidence_level = 'verified' OR (disposition IS NOT NULL AND attributed_sha IS NOT NULL))
);

-- Guardrail reproduction requests (01-02 §2.1). The runner itself is 02-06.
CREATE TABLE IF NOT EXISTS repro_requests (
    repo_id    text        NOT NULL,
    request_id text        NOT NULL,
    body       jsonb       NOT NULL,
    state      text        NOT NULL CHECK (state IN ('queued', 'running', 'finished', 'runner_failed', 'rejected_stale_generation')),
    target_sha text        NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, request_id)
);

-- GitHub and execution evidence ingested by an evidence service. Inputs to verdicts.
CREATE TABLE IF NOT EXISTS evidence (
    repo_id     text        NOT NULL,
    evidence_id text        NOT NULL,
    kind        text        NOT NULL CHECK (kind IN ('ci_run', 'run_record', 'review', 'merge', 'main_ci', 'output', 'followups', 'branch_head', 'pr_review_state', 'document_change')),
    sha         text        NOT NULL CHECK (sha ~ '^[a-f0-9]{40,64}$'),
    body        jsonb       NOT NULL,
    ingested_by text        NOT NULL,
    seq         bigserial,
    stored_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, evidence_id)
);

-- Verdicts (coordinator_verdict) with the facts and policy digest they were made under.
CREATE TABLE IF NOT EXISTS judgments (
    repo_id       text        NOT NULL,
    judgment_id   text        NOT NULL,
    request       jsonb       NOT NULL,
    sprint_id     text        NOT NULL,
    -- revision whose task definition was judged (a prerequisite counts only while unchanged)
    sprint_revision bigint    NOT NULL,
    task_id       text        NOT NULL,
    outcome       text        NOT NULL CHECK (outcome IN ('accepted', 'not_accepted')),
    head_sha      text        NOT NULL,
    merged_sha    text,
    facts         jsonb       NOT NULL,
    policy_digest text        NOT NULL,
    event_sprint  text        NOT NULL,
    event_seq     bigint      NOT NULL,
    judged_by     text        NOT NULL,
    judged_at     timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, judgment_id),
    FOREIGN KEY (sprint_id, sprint_revision) REFERENCES sprint_revisions (sprint_id, revision),
    FOREIGN KEY (event_sprint, event_seq) REFERENCES events (sprint_id, sprint_seq)
);

-- Outbox: written in the same transaction as the verified event it delivers.
CREATE TABLE IF NOT EXISTS outbox (
    outbox_id   bigserial   PRIMARY KEY,
    sprint_id   text        NOT NULL,
    sprint_seq  bigint      NOT NULL,
    destination text        NOT NULL,
    state       text        NOT NULL DEFAULT 'pending' CHECK (state IN ('pending', 'sent', 'unknown')),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (sprint_id, sprint_seq, destination),
    FOREIGN KEY (sprint_id, sprint_seq) REFERENCES events (sprint_id, sprint_seq)
);

-- History of every accepted state change (who, what, when). Append-only.
CREATE TABLE IF NOT EXISTS history (
    seq       bigserial   PRIMARY KEY,
    actor     text        NOT NULL,
    action    text        NOT NULL,
    subject   jsonb       NOT NULL,
    at        timestamptz NOT NULL DEFAULT now()
);

-- Notion imports (X-01): one row per (page, content digest). Same content again is a replay;
-- changed content becomes the next revision of the test sprint. Rows are never changed.
CREATE TABLE IF NOT EXISTS notion_imports (
    page_id          text        NOT NULL,
    content_digest   text        NOT NULL CHECK (content_digest ~ '^[a-f0-9]{64}$'),
    test_id          text        NOT NULL,
    url              text        NOT NULL,
    last_edited_time text        NOT NULL,
    source           jsonb       NOT NULL,
    sprint_revision  bigint      NOT NULL,
    response         jsonb       NOT NULL,
    imported_by      text        NOT NULL,
    -- X-01 C2: queue gates and missing facts as the import service recorded them (not spec text);
    -- NULL = imported before C2 (derived fail-closed from the stored response, see notion_gate)
    gates            jsonb,
    missing          jsonb,
    imported_at      timestamptz NOT NULL DEFAULT now(),
    -- one row per import, i.e. per test-sprint revision it created: content that returns to an
    -- earlier digest is a new row (review 9a421b7 F2). Keyed by the sprint revision, which never
    -- conflicts on earlier data where a page was imported under two test ids (review 7afd4d1 G4);
    -- "latest import" (of a page or of a test id) is ordered by sprint_revision, assigned under the
    -- registry lock (review f0c4e87 J2: clock independent), then imported_at, which new rows stamp
    -- with clock_timestamp() after the lock (review e908a8c H2).
    PRIMARY KEY (test_id, sprint_revision),
    FOREIGN KEY (test_id, sprint_revision) REFERENCES sprint_revisions (sprint_id, revision)
);

-- C2 migration for databases created before C2 (columns stay NULL on earlier rows)
ALTER TABLE notion_imports ADD COLUMN IF NOT EXISTS gates jsonb;
ALTER TABLE notion_imports ADD COLUMN IF NOT EXISTS missing jsonb;
DO $$ BEGIN
  IF EXISTS (SELECT 1 FROM pg_constraint c JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = ANY (c.conkey)
             WHERE c.conname = 'notion_imports_pkey' AND a.attname = 'content_digest') THEN
    ALTER TABLE notion_imports DROP CONSTRAINT notion_imports_pkey;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'notion_imports_pkey') THEN
    ALTER TABLE notion_imports ADD PRIMARY KEY (test_id, sprint_revision);
  ELSIF EXISTS (SELECT 1 FROM pg_constraint c JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = ANY (c.conkey)
                WHERE c.conname = 'notion_imports_pkey' AND a.attname = 'page_id') THEN
    -- (page_id, sprint_revision) from 7afd4d1
    ALTER TABLE notion_imports DROP CONSTRAINT notion_imports_pkey;
    ALTER TABLE notion_imports ADD PRIMARY KEY (test_id, sprint_revision);
  END IF;
END $$;

-- X-01 C2: user-approved execution exceptions for an imported test sprint. They lift the
-- recorded queue gates only, for exactly one (test_id, repo); never missing facts or other checks.
CREATE TABLE IF NOT EXISTS exec_exceptions (
    exception_id text        PRIMARY KEY,
    test_id      text        NOT NULL,
    repo_id      text        NOT NULL,
    lifts        text        NOT NULL CHECK (lifts = 'queue_gates'),
    scope        jsonb       NOT NULL,
    decision_ref text        NOT NULL,
    request      jsonb       NOT NULL,
    approved_by  text        NOT NULL,
    -- content digest of the import the exception was approved against (review 9a421b7 F4);
    -- a later, different gated import needs a new approval. NULL (earlier rows) never matches.
    content_digest text,
    -- the Notion page of that import (review 7afd4d1 G2: digests do not name a page). NULL never matches.
    page_id      text,
    approved_at  timestamptz NOT NULL DEFAULT now()
);
ALTER TABLE exec_exceptions ADD COLUMN IF NOT EXISTS content_digest text;
ALTER TABLE exec_exceptions ADD COLUMN IF NOT EXISTS page_id text;

-- 02-05 step 5: an assignment generation's limits (the request's, else the revision's; never
-- above the revision's). NULL for generations issued before the column existed: read as the
-- revision's limits.
ALTER TABLE assignments ADD COLUMN IF NOT EXISTS limits jsonb;

-- Append-only history: UPDATE/DELETE on these tables is refused by the database itself.
CREATE OR REPLACE FUNCTION forbid_change() RETURNS trigger LANGUAGE plpgsql AS
$$ BEGIN RAISE EXCEPTION 'append-only table %', TG_TABLE_NAME; END $$;
CREATE OR REPLACE TRIGGER assignments_append_only BEFORE UPDATE OR DELETE ON assignments
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER events_append_only BEFORE UPDATE OR DELETE ON events
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER evidence_append_only BEFORE UPDATE OR DELETE ON evidence
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER judgments_append_only BEFORE UPDATE OR DELETE ON judgments
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER semantic_reviews_append_only BEFORE UPDATE OR DELETE ON semantic_reviews
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER history_append_only BEFORE UPDATE OR DELETE ON history
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER notion_imports_append_only BEFORE UPDATE OR DELETE ON notion_imports
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER exec_exceptions_append_only BEFORE UPDATE OR DELETE ON exec_exceptions
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- Central checkpoint record (runtime contract §2.1, §5-1, §5-2, §5-6; 02-04 decision item 9).
-- One row per checkpoint a role supervisor wrote, in its sequence; the digest is computed here
-- over the exact bytes reported. Linked to the assignment (and through it the sprint revision
-- and target SHA). Append-only.
CREATE TABLE IF NOT EXISTS role_checkpoints (
    repo_id           text        NOT NULL,
    role              text        NOT NULL CHECK (role IN ('development', 'guardrail')),
    seq               bigint      NOT NULL CHECK (seq >= 1),
    checkpoint_sha256 text        NOT NULL CHECK (checkpoint_sha256 ~ '^[a-f0-9]{64}$'),
    phase             text        NOT NULL CHECK (phase IN ('takeover', 'after_run', 'error')),
    session_id        text        NOT NULL,
    assignment_id     text        NOT NULL,
    generation        bigint      NOT NULL,
    sprint_id         text        NOT NULL,
    sprint_revision   bigint      NOT NULL,
    spec_digest       text        NOT NULL,
    target_sha        text        NOT NULL,
    image_digest      text        NOT NULL,
    profile_id        text        NOT NULL,
    profile_revision  bigint      NOT NULL,
    settings_digest   text        NOT NULL,
    checkpoint        jsonb       NOT NULL,
    reported_by       text        NOT NULL,
    -- false: a later checkpoint of a run whose assignment moved on during the run
    current_assignment boolean    NOT NULL,
    received_at       timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, role, seq),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

-- `config_tamper_detected` reports (§5-6): one per new session started after a detection.
CREATE TABLE IF NOT EXISTS role_tamper_events (
    repo_id           text        NOT NULL,
    role              text        NOT NULL,
    new_session_id    text        NOT NULL,
    old_session_id    text        NOT NULL,
    checkpoint_digest text        NOT NULL,
    observed_digest   text        NOT NULL,
    seq               bigint      NOT NULL,
    reported_by       text        NOT NULL,
    received_at       timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, role, new_session_id),
    FOREIGN KEY (repo_id, role, seq) REFERENCES role_checkpoints (repo_id, role, seq)
);

-- a database created before the column existed (review accd6c8 Info)
ALTER TABLE role_checkpoints ADD COLUMN IF NOT EXISTS current_assignment boolean NOT NULL DEFAULT true;

CREATE OR REPLACE TRIGGER role_checkpoints_append_only BEFORE UPDATE OR DELETE ON role_checkpoints
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER role_tamper_events_append_only BEFORE UPDATE OR DELETE ON role_tamper_events
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- 02-05 step 2: facts a role supervisor reports with its `checkpoint:report` credential. Claims,
-- never completion signals (PLAN §1.1, T1). Append-only.
--
-- The first actual action of one attempt, observed in its stream (runtime contract §7 status
-- `last_actual_action_at`). Key (repo, role, assignment, generation, attempt). Recorded only for a
-- session whose takeover checkpoint is stored under that assignment and generation.
CREATE TABLE IF NOT EXISTS role_first_actions (
    repo_id            text        NOT NULL,
    role               text        NOT NULL CHECK (role IN ('development', 'guardrail')),
    assignment_id      text        NOT NULL,
    generation         bigint      NOT NULL,
    attempt_id         text        NOT NULL,
    session_id         text        NOT NULL,
    event_offset       bigint      NOT NULL CHECK (event_offset >= 0),
    observed_at        timestamptz NOT NULL,
    kind               text        NOT NULL CHECK (kind IN ('tool_use', 'text')),
    body               jsonb       NOT NULL,
    evidence_level     text        NOT NULL DEFAULT 'claim' CHECK (evidence_level = 'claim'),
    -- false: the assignment moved on after the takeover of this session
    current_assignment boolean     NOT NULL,
    reported_by        text        NOT NULL,
    received_at        timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, role, assignment_id, generation, attempt_id),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

-- Session status history (runtime contract §7 status items), one row per idempotency key of the
-- reporting (repo, role). `stale_on_arrival`: a status observed at or before an already stored one
-- (never read as the current value).
CREATE TABLE IF NOT EXISTS role_session_status (
    repo_id            text        NOT NULL,
    role               text        NOT NULL CHECK (role IN ('development', 'guardrail')),
    idempotency_key    text        NOT NULL,
    status             jsonb       NOT NULL,
    observed_at        timestamptz NOT NULL,
    assignment_id      text,
    generation         bigint,
    -- NULL when the status names no assignment
    current_assignment boolean,
    stale_on_arrival   boolean     NOT NULL,
    evidence_level     text        NOT NULL DEFAULT 'claim' CHECK (evidence_level = 'claim'),
    reported_by        text        NOT NULL,
    received_at        timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, role, idempotency_key),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

CREATE OR REPLACE TRIGGER role_first_actions_append_only BEFORE UPDATE OR DELETE ON role_first_actions
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER role_session_status_append_only BEFORE UPDATE OR DELETE ON role_session_status
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- Deliveries of the current assignment to a role supervisor (02-05 step 3, deliverAssignment).
-- What the coordinator itself did, so `verified`: the request as the operator sent it, the
-- coordinator record and target SHA built from this database (never from the request), the
-- logical session name (mapping record, runtime contract §4.2: never a resume key), and the
-- cause (`operator`; 02-08 adds others). Key: the Idempotency-Key within (repo, role).
CREATE TABLE IF NOT EXISTS role_deliveries (
    delivery_id        text        PRIMARY KEY,
    -- order of the deliveries (the newest is the one getOwnAssignment names)
    seq                bigserial   NOT NULL UNIQUE,
    repo_id            text        NOT NULL,
    role               text        NOT NULL CHECK (role IN ('development', 'guardrail')),
    request_id         text        NOT NULL,
    body               jsonb       NOT NULL,
    assignment_id      text        NOT NULL,
    generation         bigint      NOT NULL,
    attempt_id         text        NOT NULL,
    session_id         text        NOT NULL,
    logical_name       text        NOT NULL,
    coordinator_record jsonb       NOT NULL,
    target_sha         text        NOT NULL,
    cause              text        NOT NULL DEFAULT 'operator' CHECK (cause IN ('operator')),
    evidence_level     text        NOT NULL DEFAULT 'verified' CHECK (evidence_level = 'verified'),
    requested_by       text        NOT NULL,
    requested_at       timestamptz NOT NULL DEFAULT now(),
    UNIQUE (repo_id, role, request_id),
    UNIQUE (repo_id, role, attempt_id),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

-- Each result of a delivery, in order (`n` from 1): the resume judgment, the budget check, the
-- supervisor's answer, or `unknown` when the answer was lost; a re-query of an unknown result
-- adds the next row. The newest row is the delivery's result.
CREATE TABLE IF NOT EXISTS role_delivery_results (
    delivery_id       text        NOT NULL REFERENCES role_deliveries (delivery_id),
    n                 integer     NOT NULL CHECK (n >= 1),
    decision          text,
    reasons           jsonb       NOT NULL,
    op                text        CHECK (op IN ('start', 'reconnect')),
    outcome           text        NOT NULL CHECK (outcome IN ('not_called', 'budget_refused',
                                      'accepted', 'refused', 'unknown', 'not_accepted')),
    limits            jsonb,
    sent_sha256       text,
    supervisor_status integer,
    supervisor_body   jsonb,
    requeried         boolean     NOT NULL DEFAULT false,
    recorded_at       timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (delivery_id, n)
);

CREATE OR REPLACE TRIGGER role_deliveries_append_only BEFORE UPDATE OR DELETE ON role_deliveries
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER role_delivery_results_append_only BEFORE UPDATE OR DELETE ON role_delivery_results
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- Takeovers (02-05 step 4, PLAN §3.2 step 4): a takeover checkpoint the coordinator stored, linked
-- to the delivery it names. Written in the same transaction as the checkpoint row; one takeover
-- per delivery (a second one is refused and its checkpoint rolled back). The revision and digest
-- are the ones the supervisor applied (the checkpoint's). Reported by the supervisor: a claim.
CREATE TABLE IF NOT EXISTS role_takeovers (
    delivery_id       text        PRIMARY KEY REFERENCES role_deliveries (delivery_id),
    repo_id           text        NOT NULL,
    role              text        NOT NULL CHECK (role IN ('development', 'guardrail')),
    seq               bigint      NOT NULL,
    checkpoint_sha256 text        NOT NULL,
    session_id        text        NOT NULL,
    assignment_id     text        NOT NULL,
    generation        bigint      NOT NULL,
    sprint_id         text        NOT NULL,
    sprint_revision   bigint      NOT NULL,
    spec_digest       text        NOT NULL,
    evidence_level    text        NOT NULL DEFAULT 'claim' CHECK (evidence_level = 'claim'),
    reported_by       text        NOT NULL,
    received_at       timestamptz NOT NULL DEFAULT now(),
    UNIQUE (repo_id, role, seq),
    FOREIGN KEY (repo_id, role, seq) REFERENCES role_checkpoints (repo_id, role, seq),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

CREATE OR REPLACE TRIGGER role_takeovers_append_only BEFORE UPDATE OR DELETE ON role_takeovers
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- where a first action was recorded from: the supervisor's report, or the `first_action` of a
-- later checkpoint of the same run when the report was lost (02-05 step 4)
ALTER TABLE role_first_actions ADD COLUMN IF NOT EXISTS source text NOT NULL DEFAULT 'report'
    CHECK (source IN ('report', 'checkpoint'));

-- 02-05 step 5: what each delivered run used, as the shared budget library measured and charged
-- it (02-01 meter; resume = cumulative difference; children by transcript) — copied from the
-- budget ledger's record of the attempt. A new row whenever the delivery's settled state
-- changes; the newest row (by `seq`) counts. States:
--   measured   — the four token counts and the time;
--   unmeasured — never counted as 0: it stops the assignment;
--   missing    — the ledger had (or should have) a record and has none now: it stops the
--                assignment like an unmeasured run and keeps the last known counts (a missing
--                record never lowers consumption; review 97ff0bc M-1);
--   withdrawn  — an explicit ledger entry naming the attempt says no model request ran
--                (`model_request: false`): counts nothing.
-- `ledger` is the ledger the row was settled from (budget name @ ledger_dir); rows are never
-- settled from another one. The coordinator's own measurement: verified.
CREATE TABLE IF NOT EXISTS assignment_run_usage (
    seq               bigserial   PRIMARY KEY,
    delivery_id       text        NOT NULL REFERENCES role_deliveries (delivery_id),
    record_sha256     text        NOT NULL,
    ledger            text        NOT NULL,
    assignment_id     text        NOT NULL,
    generation        bigint      NOT NULL,
    attempt_id        text        NOT NULL,
    state             text        NOT NULL CHECK (state IN ('measured', 'unmeasured', 'missing',
                                                            'withdrawn')),
    -- duration_ms rounded up to seconds; NULL when the record has none
    seconds           bigint      CHECK (seconds >= 0),
    input_tokens      bigint      CHECK (input_tokens >= 0),
    output_tokens     bigint      CHECK (output_tokens >= 0),
    cache_creation_tokens bigint  CHECK (cache_creation_tokens >= 0),
    cache_read_tokens bigint      CHECK (cache_read_tokens >= 0),
    reason            text,
    settled_at        timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation),
    CHECK (state <> 'measured' OR (input_tokens IS NOT NULL AND output_tokens IS NOT NULL
           AND cache_creation_tokens IS NOT NULL AND cache_read_tokens IS NOT NULL
           AND seconds IS NOT NULL))
);

-- A delivery refused because the assignment reached a limit or has an unmeasured run (409, the
-- delivery itself is not recorded): one row per (generation, code, settled runs), so the
-- refusal is visible while the operational state is "awaiting a person's decision".
CREATE TABLE IF NOT EXISTS assignment_limit_events (
    assignment_id   text        NOT NULL,
    generation      bigint      NOT NULL,
    code            text        NOT NULL CHECK (code IN ('ASSIGNMENT_LIMIT_REACHED',
                                                         'ASSIGNMENT_USAGE_UNMEASURED')),
    settled_runs    bigint      NOT NULL,
    usage           jsonb       NOT NULL,
    reason          text        NOT NULL,
    requested_by    text        NOT NULL,
    recorded_at     timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (assignment_id, generation, code, settled_runs),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

CREATE OR REPLACE TRIGGER assignment_run_usage_append_only BEFORE UPDATE OR DELETE ON assignment_run_usage
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER assignment_limit_events_append_only BEFORE UPDATE OR DELETE ON assignment_limit_events
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- 02-05 step 7 (PLAN §3.2 step 7, C10): the GitHub branch head as an evidence kind, the input of
-- the resume judgment's final basis. Databases created before it get the wider CHECK.
DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conrelid = 'evidence'::regclass AND conname = 'evidence_kind_check'
                   AND pg_get_constraintdef(oid) LIKE '%document_change%') THEN
    ALTER TABLE evidence DROP CONSTRAINT IF EXISTS evidence_kind_check;
    ALTER TABLE evidence ADD CONSTRAINT evidence_kind_check CHECK (kind IN ('ci_run', 'run_record',
        'review', 'merge', 'main_ci', 'output', 'followups', 'branch_head', 'pr_review_state', 'document_change'));
  END IF;
END $$;
-- the GitHub comparison a delivery's judgment made (head, CI at the head, CI claim), as compare
-- returned it; NULL when the judgment made none (02-05 step 7)
ALTER TABLE role_delivery_results ADD COLUMN IF NOT EXISTS github jsonb;

-- 02-05 step 7b (user decision 2026-11-16 (나)): the official recovery after a crash. A person's
-- approval to start a new session over one unfinished checkpoint (takeover/error), with the
-- facts it was judged on; `needs_confirmation` is a recorded hold (nothing may use it). Append-only:
-- earlier checkpoints, deliveries and evidence are never changed.
CREATE TABLE IF NOT EXISTS role_recoveries (
    recovery_id       text        PRIMARY KEY,
    repo_id           text        NOT NULL,
    role              text        NOT NULL CHECK (role IN ('development', 'guardrail')),
    request_id        text        NOT NULL,
    body              jsonb       NOT NULL,
    assignment_id     text        NOT NULL,
    generation        bigint      NOT NULL,
    checkpoint_seq    bigint      NOT NULL,
    checkpoint_sha256 text        NOT NULL,
    checkpoint_phase  text        NOT NULL CHECK (checkpoint_phase IN ('takeover', 'error')),
    state             text        NOT NULL CHECK (state IN ('approved', 'needs_confirmation')),
    reasons           jsonb       NOT NULL,
    facts             jsonb       NOT NULL,
    github            jsonb,
    approved_by       text        NOT NULL,
    approver_kind     text        NOT NULL CHECK (approver_kind = 'user'),
    reason            text        NOT NULL,
    approved_at       timestamptz NOT NULL DEFAULT now(),
    UNIQUE (repo_id, role, request_id),
    FOREIGN KEY (assignment_id, generation) REFERENCES assignments (assignment_id, generation)
);

-- The one use of an approval: written (and committed) right before the supervisor's start is
-- sent. One row per approval. A checkpoint is consumed by a use whose delivery may have run
-- (accepted, unknown, or no result yet); a new use of it is then refused under the recovery lock.
CREATE TABLE IF NOT EXISTS role_recovery_uses (
    recovery_id       text        PRIMARY KEY REFERENCES role_recoveries (recovery_id),
    delivery_id       text        NOT NULL UNIQUE REFERENCES role_deliveries (delivery_id),
    repo_id           text        NOT NULL,
    role              text        NOT NULL,
    checkpoint_seq    bigint      NOT NULL,
    github            jsonb,
    used_at           timestamptz NOT NULL DEFAULT now()
);
-- review 185d12b M-1: a use whose delivery ran nothing (refused, not called, not accepted) does
-- not consume its checkpoint; whether a use consumes it is read from the delivery's result under
-- the recovery lock, not from a per-checkpoint key (dropped from databases made before)
ALTER TABLE role_recovery_uses DROP CONSTRAINT IF EXISTS role_recovery_uses_repo_id_role_checkpoint_seq_key;

CREATE OR REPLACE TRIGGER role_recoveries_append_only BEFORE UPDATE OR DELETE ON role_recoveries
    FOR EACH ROW EXECUTE FUNCTION forbid_change();
CREATE OR REPLACE TRIGGER role_recovery_uses_append_only BEFORE UPDATE OR DELETE ON role_recovery_uses
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

INSERT INTO schema_meta (k, v) VALUES ('schema_version', 'ieo-coord-v0') ON CONFLICT (k) DO NOTHING;

-- Review transitions are serialized under both role locks. Keep every recorded
-- request, including late results, so restart cannot reset review counters.
CREATE TABLE IF NOT EXISTS review_transitions (
    seq bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    repo_id text NOT NULL,
    sprint_id text NOT NULL,
    task_id text NOT NULL,
    event_id text NOT NULL,
    principal text NOT NULL,
    request jsonb NOT NULL,
    response jsonb NOT NULL,
    recorded_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    UNIQUE (repo_id, sprint_id, task_id, event_id)
);

CREATE OR REPLACE TRIGGER review_transitions_append_only BEFORE UPDATE OR DELETE ON review_transitions
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- An observed departure also retires any already issued reviewer for
-- the departed SHA, including before the first PR transition. Submission
-- can start a new round but cannot restore the retired generation.
CREATE OR REPLACE FUNCTION review_guard_retired(text,text,bigint)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT EXISTS (SELECT FROM history WHERE action='review.guardrail_retired'
        AND subject->>'repo_id'=$1 AND subject->>'assignment_id'=$2
        AND subject->>'generation'=$3::text)
$$;

-- Per-round fence shared by status, receipts, judgment and reproduction.
-- Only starting a fresh review can supersede a recorded departure.
CREATE OR REPLACE FUNCTION review_head_departed(text,text,text)
RETURNS boolean LANGUAGE sql STABLE AS $$
    -- A terminal rejection retains the CAS pointer. An older violation
    -- belongs to its own submission, not to a later corrected generation.
    SELECT coalesce((SELECT t.request->>'action'='development_changed'
            OR EXISTS (SELECT FROM review_transitions v
                WHERE (v.repo_id,v.sprint_id,v.task_id)=($1,$2,$3)
                  AND v.request->>'action'='prior_violation'
                  AND v.request->>'review_seq'=t.seq::text AND v.response->>'outcome'='recorded')
        FROM review_transitions t
        WHERE t.repo_id=$1 AND t.sprint_id=$2 AND t.task_id=$3
          AND t.response->>'outcome'='recorded'
          AND t.request->>'action' IN ('submit','head_changed','reassign','replace','development_changed')
        ORDER BY t.seq DESC LIMIT 1), false)
        OR EXISTS (SELECT FROM assignment_heads h JOIN assignments a
            USING(repo_id,role,assignment_id,generation)
            WHERE h.repo_id=$1 AND h.role='guardrail' AND a.sprint_id=$2 AND a.task_id=$3
              AND review_guard_retired(h.repo_id,h.assignment_id,h.generation))
$$;

-- Durable intent before an external write. A missing result is unresolved and
-- blocks further writes on that PR until the original effect can be reconciled.
CREATE TABLE IF NOT EXISTS github_write_intents (
    repo_id text NOT NULL,
    request_id text NOT NULL,
    pull_request bigint NOT NULL,
    principal text NOT NULL,
    request jsonb NOT NULL,
    result jsonb,
    PRIMARY KEY (repo_id, request_id)
);

ALTER TABLE review_transitions ADD COLUMN IF NOT EXISTS recorded_at timestamptz
    NOT NULL DEFAULT clock_timestamp();

-- Before history_cut, issued_at and history.at recorded transaction
-- start even if the writer waited on a scope lock. A transaction cannot
-- append before an earlier journal position was allocated. Its predecessor's
-- start is a lower bound, never an exact wall-clock time for the write.
CREATE OR REPLACE FUNCTION review_journal_floor(pos bigint, started timestamptz)
RETURNS timestamptz LANGUAGE sql STABLE AS $$
    SELECT greatest(started,(SELECT max(at) FROM history WHERE seq<pos AND at>started))
$$;

CREATE OR REPLACE VIEW review_developer_issues AS
SELECT a.repo_id,a.sprint_id,a.task_id,a.assignment_id,a.generation,a.target_sha,a.request,
       h.seq,review_journal_floor(h.seq,a.issued_at) AS not_before
FROM assignments a JOIN history h
  ON h.action='assignment.issued' AND h.subject->>'repo_id'=a.repo_id
 AND h.subject->>'role'=a.role AND h.subject->>'assignment_id'=a.assignment_id
 AND h.subject->>'generation'=a.generation::text
WHERE a.role='development';

-- A direct submission required the developer's current SHA under the
-- same lock. If B was issued and no return to A was possible by then,
-- B necessarily follows the submission of A. Do not use that inference
-- to order branch reads or other independent streams.
CREATE OR REPLACE FUNCTION review_developer_at(repo text,sprint text,task text,target text,cut_at timestamptz)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT max(d.seq) FROM review_developer_issues d
    WHERE (d.repo_id,d.sprint_id,d.task_id)=(repo,sprint,task)
      AND d.target_sha=target AND d.not_before<=cut_at
$$;

-- Reconstruct the first explicit ref at or after the original PR
-- assignment. An open identifies the issuance exactly. A direct submit
-- names the reviewer, so anchor it to the matching developer at that
-- transition. An unlabelled open can acquire its ref on a later issuance.
WITH first_pr AS (
    SELECT DISTINCT ON (repo_id,sprint_id,task_id)
           repo_id,sprint_id,task_id,request,recorded_at
    FROM review_transitions
    WHERE request->>'action' IN ('open','submit') AND response->>'outcome'='recorded'
    ORDER BY repo_id,sprint_id,task_id,seq
)
INSERT INTO history (actor,action,subject)
SELECT 'coordinator-migration','review.branch_bound',
       jsonb_build_object('repo_id',p.repo_id,'sprint_id',p.sprint_id,'task_id',p.task_id,
         'pull_request',p.request->'pull_request','branch_ref',dev.request->>'branch_ref',
         'assignment_id',dev.assignment_id,'generation',dev.generation)
FROM first_pr p
JOIN LATERAL (
    SELECT a.seq FROM review_developer_issues a
    WHERE (a.repo_id,a.sprint_id,a.task_id)=(p.repo_id,p.sprint_id,p.task_id)
      AND CASE WHEN p.request->>'action'='open'
               THEN a.assignment_id=p.request->>'assignment_id' AND a.generation::text=p.request->>'generation'
               ELSE a.seq=review_developer_at(p.repo_id,p.sprint_id,p.task_id,
                                          p.request->>'head_sha',p.recorded_at) END
    ORDER BY a.seq DESC LIMIT 1
) anchor ON true
JOIN LATERAL (
    SELECT a.* FROM review_developer_issues a
    WHERE (a.repo_id,a.sprint_id,a.task_id)=(p.repo_id,p.sprint_id,p.task_id)
      AND a.seq>=anchor.seq AND a.request->>'branch_ref' IS NOT NULL
    ORDER BY a.seq LIMIT 1
) dev ON true
WHERE NOT EXISTS (SELECT FROM history h WHERE h.action='review.branch_bound'
      AND h.subject->>'repo_id'=p.repo_id AND h.subject->>'sprint_id'=p.sprint_id
      AND h.subject->>'task_id'=p.task_id);

-- An intent has no completion sequence in the old schema. Never sort
-- successes by request ID. Import the unambiguous ref value once, or
-- require new evidence if outcomes or the existing ref disagree.
WITH legacy AS (
    SELECT repo_id,'refs/heads/' || (request->>'branch') AS ref,
           CASE WHEN count(DISTINCT result->>'head_sha')=1 THEN min(result->>'head_sha') END AS sha
    FROM github_write_intents WHERE result->>'outcome'='pushed'
      AND request->'merge'='false' AND request->>'branch' IS NOT NULL
    GROUP BY repo_id,request->>'branch'
)
INSERT INTO history(actor,action,subject)
SELECT 'coordinator-migration','review.remote_head',jsonb_build_object(
     'repo_id',p.repo_id,'branch_ref',p.ref,'source','legacy_push',
     'head_sha',CASE WHEN e.sha IS NULL OR e.sha=p.sha THEN p.sha END,
     'prior_branch_seq',coalesce(e.seq,0))
FROM legacy p
LEFT JOIN LATERAL (
    SELECT sha,seq FROM evidence WHERE repo_id=p.repo_id
       AND kind='branch_head' AND body->>'ref'=p.ref ORDER BY seq DESC LIMIT 1
) e ON true
WHERE NOT EXISTS (SELECT FROM history h WHERE h.action='review.remote_head'
    AND h.subject->>'repo_id'=p.repo_id AND h.subject->>'branch_ref'=p.ref);

-- New rounds capture both append-only cursors under the scope locks.
-- A timeout clock adjustment must not move this cut. Older rows have
-- only recorded_at, issued_at and stored_at.
ALTER TABLE review_transitions ADD COLUMN IF NOT EXISTS history_cut bigint;
ALTER TABLE review_transitions ADD COLUMN IF NOT EXISTS evidence_cut bigint;

-- Link a reconstructed terminal decision without changing the response
-- returned for the original idempotency key.
CREATE OR REPLACE FUNCTION review_has_stop(bigint,jsonb)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT $2 ? 'decision_event_id' OR EXISTS (SELECT FROM history h
        WHERE h.action='review.stop_restored' AND h.subject->>'transition_seq'=$1::text)
$$;

-- An old conditional PUT recorded a 409 without the replacement SHA.
-- It establishes a departure for that approved PR, never the new head.
-- Do not give a generic refusal, a different PR or a push this meaning.
CREATE OR REPLACE VIEW legacy_merge_conflicts AS
SELECT w.repo_id,w.pull_request,w.request_id,c->>'sprint_id' AS sprint_id,
       c->>'task_id' AS task_id,c->>'head_sha' AS candidate,
       'refs/heads/' || (w.request->>'branch') AS branch_ref
FROM github_write_intents w
CROSS JOIN LATERAL (SELECT w.request->'candidate' AS c) candidate
JOIN assignments a ON a.repo_id=w.repo_id AND a.role='development'
    AND a.assignment_id=c->>'assignment_id' AND a.generation::text=c->>'generation'
    AND a.sprint_id=c->>'sprint_id' AND a.task_id=c->>'task_id'
    AND a.target_sha=c->>'head_sha' AND a.request->>'branch_ref'='refs/heads/' || (w.request->>'branch')
WHERE w.request->'merge'='true' AND w.result='{"outcome":"refused","github_status":409}'::jsonb
  AND w.repo_id=c->>'repo_id' AND w.pull_request::text=c->>'pull_request'
  AND EXISTS (SELECT FROM review_transitions t
      WHERE (t.repo_id,t.sprint_id,t.task_id)=(a.repo_id,a.sprint_id,a.task_id)
        AND t.history_cut IS NULL AND t.request->>'action'='approve'
        AND t.request->>'pull_request'=w.pull_request::text AND t.response->>'approved_head'=a.target_sha);

INSERT INTO history(actor,action,subject)
SELECT 'coordinator-migration','review.remote_head',jsonb_build_object(
    'repo_id',m.repo_id,'branch_ref',m.branch_ref,'head_sha',null,
    'source','legacy_merge_conflict','request_id',m.request_id,
    'prior_branch_seq',coalesce((SELECT max(seq) FROM evidence e WHERE e.repo_id=m.repo_id
        AND e.kind='branch_head' AND e.body->>'ref'=m.branch_ref),0))
FROM legacy_merge_conflicts m
WHERE NOT EXISTS (SELECT FROM history h WHERE h.action='review.remote_head'
    AND h.subject->>'repo_id'=m.repo_id AND h.subject->>'source'='legacy_merge_conflict'
    AND h.subject->>'request_id'=m.request_id);

-- Prior invalidate responses had no revoked_assignment. Remove only
-- the original authority, retaining its identity for the next null CAS.
WITH revoked AS (
    DELETE FROM assignment_heads h USING review_transitions t,assignments a
    WHERE (h.repo_id,h.role,h.assignment_id,h.generation)=(a.repo_id,a.role,a.assignment_id,a.generation)
      AND h.role='guardrail' AND (t.repo_id,t.sprint_id,t.task_id)=(a.repo_id,a.sprint_id,a.task_id)
      AND t.history_cut IS NULL AND t.request->>'action'='invalidate'
      AND t.response->>'outcome'='recorded' AND t.request->>'assignment_id'=a.assignment_id
      AND t.request->>'generation'=a.generation::text
    RETURNING h.repo_id,h.assignment_id,h.generation,t.seq
)
INSERT INTO history(actor,action,subject)
SELECT 'coordinator-migration','review.revocation_restored',to_jsonb(r) FROM revoked r;

-- Earlier issuances did not record an evidence cursor. Map a branch
-- observation to its unique immutable ingest entry when possible.
CREATE OR REPLACE FUNCTION review_observation_seq(repo text, pos bigint, from_evidence boolean)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT CASE WHEN NOT from_evidence THEN pos ELSE (
        SELECT CASE WHEN count(*)=1 THEN min(h.seq) END
        FROM evidence e JOIN history h ON h.action='evidence.ingested'
          AND h.at=e.stored_at AND h.subject->>'kind'='branch_head'
          AND h.subject->>'sha'=e.sha AND h.subject->>'evidence_id'=e.evidence_id
          AND coalesce(h.subject->>'repo_id',repo)=repo
        WHERE e.repo_id=repo AND e.kind='branch_head' AND e.seq=pos
    ) END
$$;

-- Shared by upgrade and the transaction that first names a branch.
-- A local issuance is a departure, never proof of a remote return.
CREATE OR REPLACE FUNCTION review_changes(
    repo text, sprint text, task text, ref text, target text,
    h_cut bigint, e_cut bigint, since_time timestamptz
) RETURNS TABLE (sha text, source text, observed timestamptz, seq bigint, is_evidence boolean)
LANGUAGE sql STABLE AS $$
    SELECT d.* FROM (
        SELECT a.target_sha AS sha,'assignment'::text AS source,a.not_before AS observed,a.seq,false AS is_evidence
        FROM review_developer_issues a
        WHERE (a.repo_id,a.sprint_id,a.task_id)=(repo,sprint,task)
          AND coalesce(a.seq>h_cut, a.not_before>=since_time
              OR a.seq>review_developer_at(repo,sprint,task,target,since_time))
        UNION ALL
        -- The legacy evidence timestamp is the collector's transaction
        -- start. Use the same journal lower bound for both window ends.
        SELECT e.sha,'branch_head:' || e.evidence_id,f.observed,e.seq,true FROM evidence e
        CROSS JOIN LATERAL (SELECT review_observation_seq(repo,e.seq,true) AS pos) h
        CROSS JOIN LATERAL (SELECT review_journal_floor(h.pos,e.stored_at) AS observed) f
        WHERE e.repo_id=repo AND e.kind='branch_head' AND e.body->>'ref'=ref
          AND coalesce(e.seq>e_cut,h.pos>h_cut,f.observed>=since_time)
        UNION ALL
        SELECT h.subject->>'head_sha',h.subject->>'source',h.at,h.seq,false FROM history h
        WHERE h.action='review.remote_head' AND h.subject->>'repo_id'=repo
          AND h.subject->>'branch_ref'=ref AND coalesce(h.seq>h_cut,h.at>=since_time)
          -- Neither import happened at its journal insertion time. The
          -- 409 is matched separately to the original approved PR.
          AND h.subject->>'source' NOT IN ('legacy_push','legacy_merge_conflict')
    ) d WHERE d.sha IS DISTINCT FROM target
$$;

CREATE OR REPLACE FUNCTION review_departure(
    repo text, sprint text, task text, ref text, target text,
    h_cut bigint, e_cut bigint, since_time timestamptz
) RETURNS TABLE (sha text, source text) LANGUAGE sql STABLE AS $$
    SELECT d.sha,d.source FROM review_changes(repo,sprint,task,ref,target,h_cut,e_cut,since_time) d
    ORDER BY review_observation_seq(repo,d.seq,d.is_evidence),d.observed,d.seq,d.source LIMIT 1
$$;

-- The reviewer issuance is an immutable lower bound for a submission.
-- A replacement and its issuance share the same locked transaction, so
-- the latter is also the exact legacy boundary between those two reviews.
CREATE OR REPLACE FUNCTION review_issuance_seq(repo text,sprint text,task text,owner_request jsonb)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT max(h.seq) FROM history h WHERE h.action='assignment.issued'
        AND h.subject->>'repo_id'=repo AND h.subject->>'role'='guardrail'
        AND h.subject->>'sprint_id'=sprint AND h.subject->>'task_id'=task
        AND h.subject->>'assignment_id'=owner_request->>'assignment_id'
        AND h.subject->>'generation'=owner_request->>'generation'
$$;

CREATE OR REPLACE FUNCTION review_transition_cut(t review_transitions)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT coalesce(t.history_cut,CASE WHEN t.request->>'action'='replace'
                                       THEN review_issuance_seq(t.repo_id,t.sprint_id,t.task_id,t.request) END)
$$;

-- Qualify the judgment once for G1, reviewer release, handoff and
-- post-transfer rejudgment. A PR-less acceptance may share both the SHA
-- and immutable claim with a later review. Prefer the explicit approval
-- identity, then the serialized history cut. Old rows without either
-- require positive ordering evidence. No PR preserves external verdicts.
CREATE OR REPLACE FUNCTION review_judgment_current(repo text,sprint text,task text,event_no bigint)
RETURNS boolean LANGUAGE sql STABLE AS $$
    WITH latest AS (
        SELECT t.seq,t.recorded_at,t.history_cut,t.request,t.response
        FROM review_transitions t
        WHERE (t.repo_id,t.sprint_id,t.task_id)=(repo,sprint,task)
          AND t.response->>'outcome'<>'preserved_late'
        ORDER BY t.seq DESC LIMIT 1
    )
    SELECT NOT EXISTS (SELECT FROM latest) OR EXISTS (
        SELECT FROM latest t JOIN judgments j ON j.repo_id=repo AND j.sprint_id=sprint
          AND j.task_id=task AND j.event_seq=event_no
        JOIN history v ON v.action='verdict.recorded' AND v.at=j.judged_at
          AND v.subject->>'judgment_id'=j.judgment_id AND v.subject->>'task_id'=task
          AND coalesce(v.subject->>'repo_id',repo)=repo
          AND coalesce(v.subject->>'sprint_id',sprint)=sprint
        WHERE t.request->>'action'='approve' AND t.response->>'outcome'='recorded'
          AND t.response->>'approved_head'=j.head_sha
          AND CASE WHEN v.subject ? 'approval_seq' THEN v.subject->>'approval_seq'=t.seq::text
                   WHEN t.history_cut IS NOT NULL THEN v.seq>t.history_cut
                   ELSE review_journal_floor(v.seq,j.judged_at)>t.recorded_at
                     -- On the previous release an accepted judgment
                     -- required an approved state. If this transaction
                     -- began after the matching submission, it could
                     -- not have accepted while that review was pending.
                     -- Approval itself has no legacy journal entry.
                     OR (j.outcome='accepted' AND EXISTS (
                         SELECT FROM review_transitions start
                         WHERE (start.repo_id,start.sprint_id,start.task_id)=(repo,sprint,task)
                           AND start.seq<t.seq AND start.response->>'outcome'='recorded'
                           AND start.request->>'action' IN ('submit','replace','head_changed','reassign')
                           AND start.response->>'phase'='Pending'
                           AND start.request->'pull_request'=t.request->'pull_request'
                           AND start.request->'head_sha'=t.request->'head_sha'
                           AND start.request->'assignment_id'=t.request->'assignment_id'
                           AND start.request->'generation'=t.request->'generation'
                           AND start.recorded_at<j.judged_at
                           AND NOT EXISTS (SELECT FROM review_transitions x
                               WHERE (x.repo_id,x.sprint_id,x.task_id)=(repo,sprint,task)
                                 AND x.seq>start.seq AND x.seq<t.seq
                                 AND x.response->>'outcome'<>'preserved_late'))) END
    )
$$;

-- Resolve each successful push against its original active developer.
-- The first subsequent developer issuance is a strict upper bound for
-- the push. Never infer a completion time from request names or import.
CREATE OR REPLACE VIEW review_push_bounds AS
    SELECT w.repo_id,'refs/heads/' || (w.request->>'branch') AS ref,
           w.result->>'head_sha' AS sha,d.seq AS issued,
           (SELECT min(n.seq) FROM review_developer_issues n
            WHERE n.repo_id=w.repo_id AND n.seq>d.seq) AS superseded,
           d.sprint_id,d.task_id,d.not_before,w.pull_request,w.request_id
    FROM github_write_intents w LEFT JOIN review_developer_issues d ON d.repo_id=w.repo_id
      AND d.assignment_id=w.request->'candidate'->>'assignment_id'
      AND d.generation::text=w.request->'candidate'->>'generation'
      AND d.request->>'branch_ref'='refs/heads/' || (w.request->>'branch')
    WHERE w.request->'merge'='false' AND w.result->>'outcome'='pushed';

-- A legacy rejection has no journal cursor. Only its own cited revision
-- proves that an earlier completed push preceded rejection. This is a
-- sufficient upper bound for a push, not a cut for other observations.
CREATE OR REPLACE FUNCTION review_rejection_report_seq(t review_transitions)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT CASE WHEN count(*)=1 THEN min(h.seq) END
    FROM events e JOIN history h ON h.action='claim.stored' AND h.at=e.stored_at
      AND h.subject->>'event_id'=e.event_id AND h.subject->>'event_revision'=e.event_revision::text
      AND coalesce(h.subject->>'repo_id',e.scope_repo)=e.scope_repo
      AND coalesce(h.subject->>'role',e.scope_role)=e.scope_role
      AND h.subject->>'assignment_id'=e.assignment_id AND h.subject->>'generation'=e.generation::text
    WHERE t.history_cut IS NULL AND t.request->>'action'='reject' AND t.response->>'outcome'='recorded'
      AND (e.scope_repo,e.sprint_id,e.task_id)=(t.repo_id,t.sprint_id,t.task_id)
      AND e.scope_role='guardrail' AND e.report_type='guardrail_review' AND e.disposition='current'
      AND e.assignment_id=t.request->>'assignment_id' AND e.generation::text=t.request->>'generation'
      AND e.attributed_sha=t.request->>'head_sha'
      AND e.event_id=t.request->>'report_id' AND e.event_revision::text=t.request->>'report_revision'
$$;

-- A successful direct push was made after issuance while the writer
-- was current. Bound it by the earlier of succession and import. Keep
-- BOTH ends: the upper bound cannot establish a push after a vote.
CREATE OR REPLACE VIEW review_legacy_push_intervals AS
    SELECT b.repo_id,b.sprint_id,b.task_id,b.ref,b.pull_request,b.request_id,b.sha,
           b.issued,b.not_before,least(b.superseded,h.seq) AS through_seq,
           phases.first_write,phases.before_transition
    FROM review_push_bounds b
    JOIN github_write_intents w USING (repo_id,request_id)
    JOIN history h ON h.action='review.remote_head' AND h.subject->>'source'='legacy_push'
      AND h.subject->>'repo_id'=b.repo_id AND h.subject->>'branch_ref'=b.ref AND b.issued<h.seq
    -- The PR had to be bound and writes enabled. Intersect each such
    -- phase with the writer's tenure. Only use bounds shared by ALL
    -- possible phases, never choose between development and correction.
    -- These two positions belong to review_transitions, not history.
    CROSS JOIN LATERAL (
        SELECT min(g.seq) AS first_write,
               CASE WHEN bool_and(g.next_seq IS NOT NULL) THEN max(g.next_seq) END AS before_transition
        FROM (
            SELECT t AS entry,t.seq,t.response,lead(t.seq) OVER timeline AS next_seq,
                   lead(t.recorded_at) OVER timeline AS until_at
            FROM review_transitions t
            WHERE (t.repo_id,t.sprint_id,t.task_id)=(b.repo_id,b.sprint_id,b.task_id)
              AND t.history_cut IS NULL AND t.request->>'pull_request'=b.pull_request::text
              AND t.request->>'action' IN ('open','submit','head_changed','reassign','invalidate',
                                            'timeout','replace','approve','reject')
              AND t.response->>'outcome' IN ('recorded','blocked')
            WINDOW timeline AS (ORDER BY t.seq)
        ) g
        WHERE g.response->>'developer_push_allowed'='true'
          AND (g.until_at IS NULL OR b.not_before<=g.until_at)
          AND (least(b.superseded,h.seq)<=review_rejection_report_seq(g.entry)) IS NOT TRUE
    ) phases
    WHERE w.request->'candidate' @> jsonb_build_object('repo_id',b.repo_id,'sprint_id',b.sprint_id,
              'task_id',b.task_id,'pull_request',b.pull_request,'head_sha',b.sha)
      AND NOT EXISTS (SELECT FROM history actual WHERE actual.action='review.remote_head'
          AND actual.subject->>'repo_id'=b.repo_id AND actual.subject->>'source'='push:' || b.request_id);

-- A PR with no ref can still have a confirmed head. Use the same
-- original binding proof for departure replay and current admission.
CREATE OR REPLACE FUNCTION review_legacy_pr_known(
    repo text,sprint text,task text,pr bigint,writer bigint,earliest timestamptz,first_write bigint
) RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT FROM review_transitions opened
        LEFT JOIN review_developer_issues x ON x.repo_id=opened.repo_id
          AND x.assignment_id=opened.request->>'assignment_id'
          AND x.generation::text=opened.request->>'generation'
        WHERE (opened.repo_id,opened.sprint_id,opened.task_id)=(repo,sprint,task)
          AND opened.request->>'action' IN ('open','submit')
          AND opened.response->>'outcome'='recorded'
          AND opened.request->>'pull_request'=pr::text
          AND (opened.seq<=first_write OR opened.recorded_at<earliest
               OR (opened.request->>'action'='open' AND x.seq<writer)))
$$;

-- A PR-only review may know its ref solely from another writer. Keep
-- that knowledge for branch evidence and replay as well as admission.
-- This is an observation scope, never a developer's write authority.
CREATE OR REPLACE FUNCTION review_pr_ref(repo text,sprint text,task text)
RETURNS text LANGUAGE sql STABLE AS $$
    SELECT coalesce((
        -- The verified GET is journaled even on refusal. The per-task
        -- push receipt need not exist on first departure or on merge.
        -- Only associate reads after this task opened the same PR.
        SELECT h.subject->>'branch_ref' FROM review_transitions opened
        JOIN github_write_intents w ON w.repo_id=opened.repo_id
          AND w.pull_request::text=opened.request->>'pull_request'
        JOIN history h ON h.action='review.remote_head' AND h.subject->>'repo_id'=w.repo_id
          AND h.subject->>'branch_ref'='refs/heads/' || (w.request->>'branch')
          AND h.subject->>'source'=CASE w.request->'merge'
              WHEN 'true' THEN 'merge:' || w.request_id
              WHEN 'false' THEN 'push:' || w.request_id END
        WHERE (opened.repo_id,opened.sprint_id,opened.task_id)=(repo,sprint,task)
          AND opened.request->>'action' IN ('open','submit')
          AND opened.response->>'outcome'='recorded'
          AND coalesce(h.seq>opened.history_cut,review_journal_floor(h.seq,h.at)>=opened.recorded_at)
        ORDER BY h.seq DESC LIMIT 1
    ),(
        -- A shared observation can also reach the task via a previously
        -- watched ref. Only the writer of this PR identifies its ref.
        SELECT h.subject->>'branch_ref' FROM history h
        JOIN github_write_intents w ON w.repo_id=repo
          AND h.subject->>'source'='push:' || w.request_id
          AND h.subject->>'branch_ref'='refs/heads/' || (w.request->>'branch')
          AND w.pull_request::text=h.subject->>'pull_request'
        WHERE h.action='review.push_observed' AND h.subject->>'repo_id'=repo
          AND h.subject->>'sprint_id'=sprint AND h.subject->>'task_id'=task
          AND h.subject->>'pull_request' IS NOT NULL
        ORDER BY h.seq DESC LIMIT 1
    ),(
        SELECT p.ref FROM review_legacy_push_intervals p
        WHERE p.repo_id=repo AND review_legacy_pr_known(
            repo,sprint,task,p.pull_request,p.issued,p.not_before,p.first_write)
        ORDER BY p.issued DESC LIMIT 1
    ))
$$;

-- The legacy API required the exact developer named by open, and
-- the active developer of the submitting task and SHA at submission.
-- No developer active before that open can have survived it. Pick
-- the EARLIEST compatible issuance, even if that SHA returned again.
-- This is only an upper bound for completed writes by a predecessor.
CREATE OR REPLACE FUNCTION review_legacy_submit_floor(
    repo text,sprint text,task text,target text,end_transition bigint
) RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT min(d.seq) FROM review_developer_issues d
    JOIN review_transitions t ON (t.repo_id,t.sprint_id,t.task_id)=(d.repo_id,d.sprint_id,d.task_id)
    WHERE (d.repo_id,d.sprint_id,d.task_id)=(repo,sprint,task) AND d.target_sha=target
      AND t.seq=end_transition AND t.history_cut IS NULL AND t.response->>'outcome'='recorded'
      AND t.request->>'action' IN ('submit','reassign','head_changed') AND t.request->>'head_sha'=target
      AND d.not_before<=t.recorded_at
      AND d.seq>=coalesce((
          SELECT max(x.seq) FROM review_transitions o
          JOIN review_developer_issues x ON (x.repo_id,x.sprint_id,x.task_id)=(o.repo_id,o.sprint_id,o.task_id)
            AND x.assignment_id=o.request->>'assignment_id' AND x.generation::text=o.request->>'generation'
          WHERE o.repo_id=repo AND o.seq<t.seq AND o.request->>'action'='open'
            AND o.response->>'outcome'='recorded'),0)
$$;

-- One observation interval per Guardrail issuance, whether or not a
-- submission followed. Watch earlier refs only until the first binding.
-- The final ref is replayed back to issuance even when identified later.
CREATE OR REPLACE FUNCTION review_interval_changes(
    repo text,sprint text,task text,pinned text,target text,
    issued_seq bigint,issued_cut bigint,issued_time timestamptz,
    end_seq bigint,end_cut bigint,end_time timestamptz,watch_from bigint,
    submission review_transitions,rejection_report bigint,end_transition bigint
) RETURNS TABLE(sha text,source text,observed timestamptz,seq bigint,is_evidence boolean,writer_seq bigint)
LANGUAGE sql STABLE AS $$
    WITH refs AS (
        SELECT a.seq,a.not_before AS issued_at,a.assignment_id,a.generation,a.request->>'branch_ref' AS ref
        FROM review_developer_issues a
        WHERE (a.repo_id,a.sprint_id,a.task_id)=(repo,sprint,task)
          AND a.request->>'branch_ref' IS NOT NULL
    ), binding AS (
        -- A backfill was appended at migration. If the PR was already
        -- open when its first explicit ref was issued, that issuance
        -- closes the old refs. Its transaction may have waited on a lock.
        -- A direct submission has no developer ID in the old format.
        -- Its binding cannot precede either submission or issuance.
        -- Keep the timestamp floor for a ref issued before submission
        -- AND include entries journaled before a delayed first issuance.
        SELECT CASE WHEN b.actor='coordinator-migration' AND p.request->>'action'='submit'
                    THEN f.seq END AS direct_issue,
               CASE WHEN b.actor<>'coordinator-migration' THEN b.seq
                    WHEN f.issued_at>p.recorded_at OR (p.request->>'action'='open'
                         AND (p.request->>'assignment_id',p.request->>'generation')
                            <>(f.assignment_id,f.generation::text)) THEN f.seq END AS h_cut,
               (b.subject->>'evidence_cut')::bigint AS e_cut,
               CASE WHEN b.actor='coordinator-migration' THEN greatest(f.issued_at,p.recorded_at)
                    ELSE b.at END AS bound_at
        FROM history b JOIN refs f ON f.assignment_id=b.subject->>'assignment_id'
           AND f.generation::text=b.subject->>'generation'
        LEFT JOIN LATERAL (
            SELECT request,recorded_at FROM review_transitions
            WHERE (repo_id,sprint_id,task_id)=(repo,sprint,task)
              AND request->>'action' IN ('open','submit') AND response->>'outcome'='recorded'
            ORDER BY seq LIMIT 1
        ) p ON b.actor='coordinator-migration'
        WHERE b.action='review.branch_bound' AND b.subject->>'repo_id'=repo
           AND b.subject->>'sprint_id'=sprint AND b.subject->>'task_id'=task
        ORDER BY b.seq LIMIT 1
    ), watched AS (
        SELECT pinned AS ref
        UNION
        -- An earlier named assignment does not identify an unbound PR.
        -- Watch its confirmed ref as well, through the same interval cuts.
        SELECT review_pr_ref(repo,sprint,task)
        UNION
        SELECT r.ref FROM refs r
        WHERE r.seq>=coalesce((SELECT max(seq) FROM refs WHERE seq<watch_from),0)
          AND coalesce(r.seq<=end_seq,r.issued_at<=end_time,true)
          AND NOT EXISTS (SELECT FROM binding b WHERE coalesce(r.seq>b.h_cut,r.issued_at>b.bound_at)
                          AND (b.direct_issue IS NULL OR r.seq>b.direct_issue))
    )
    SELECT d.*,NULL::bigint FROM watched w LEFT JOIN binding b ON true
    CROSS JOIN LATERAL review_changes(repo,sprint,task,w.ref,target,issued_seq,issued_cut,issued_time) d
    -- For a still-current submission the handoff closes only shared refs.
    -- review_changes scopes developer assignments to this task. A later
    -- change of its target still retires this approval, even after return.
    -- Pre-submission and superseded rounds retain their own upper bounds.
    WHERE ((submission.seq IS NOT NULL AND end_transition IS NULL AND d.source='assignment')
           OR coalesce(d.seq<=CASE WHEN d.is_evidence THEN end_cut ELSE end_seq END,
                       review_observation_seq(repo,d.seq,d.is_evidence)<=end_seq,
                       d.observed<=end_time,true))
      AND (w.ref IS NOT DISTINCT FROM pinned OR d.source='assignment'
           OR review_observation_seq(repo,d.seq,d.is_evidence)<=b.direct_issue
           OR coalesce(d.seq<=CASE WHEN d.is_evidence THEN b.e_cut ELSE b.h_cut END,
                       review_observation_seq(repo,d.seq,d.is_evidence)<=b.h_cut,
                       d.observed<=b.bound_at,true))
    UNION ALL
    -- Match the PR independently of the ref. Before submission an
    -- open on an earlier developer or before the writer's first possible
    -- phase proves the PR was already known. Never backdate a later open.
    -- Same-task correction pushes retain their separate write-phase proof.
    SELECT p.sha,'legacy_push:' || p.request_id,NULL,p.through_seq,false,p.issued
    FROM review_legacy_push_intervals p LEFT JOIN binding b ON true
    WHERE p.repo_id=repo AND p.sha<>target AND submission.history_cut IS NULL
      AND (submission.seq IS NULL OR (p.sprint_id,p.task_id)<>(sprint,task))
      AND (p.pull_request::text=submission.request->>'pull_request' OR p.ref=pinned OR
           (submission.seq IS NULL AND review_legacy_pr_known(
               repo,sprint,task,p.pull_request,p.issued,p.not_before,p.first_write)) OR
           (EXISTS (SELECT FROM watched w WHERE w.ref=p.ref)
            AND (b.bound_at IS NULL OR p.through_seq<=greatest(b.direct_issue,b.h_cut))))
      AND (coalesce(p.issued>issued_seq,p.not_before>issued_time)
           OR p.first_write>=submission.seq
           OR (submission.request->>'action'='submit'
               AND p.issued>review_developer_at(repo,sprint,task,target,issued_time)))
      AND (coalesce(p.through_seq<=end_seq,p.through_seq<=rejection_report,end_time IS NULL)
           OR p.before_transition<=end_transition
           OR (submission.seq IS NULL AND p.through_seq<=
               review_legacy_submit_floor(repo,sprint,task,target,end_transition)))
$$;

CREATE OR REPLACE FUNCTION review_preissue_observation(
    repo text,sprint text,task text,pinned text,target text,
    issued_seq bigint,issued_cut bigint,issued_time timestamptz,
    end_seq bigint,end_cut bigint,end_time timestamptz,end_transition bigint
) RETURNS TABLE(sha text,source text,observed timestamptz,seq bigint,is_evidence boolean)
LANGUAGE sql STABLE AS $$
    SELECT d.sha,d.source,d.observed,d.seq,d.is_evidence
    FROM review_interval_changes(repo,sprint,task,pinned,target,
        issued_seq,issued_cut,issued_time,end_seq,end_cut,end_time,issued_seq,NULL,NULL,end_transition) d
    ORDER BY review_observation_seq(repo,d.seq,d.is_evidence),d.observed,d.seq,d.source LIMIT 1
$$;

-- Submission changes the consequence of a departure, not the watched
-- refs. Start observing at the submission cuts, retaining the ref set
-- from the guard's issuance up to the first binding. Use this for both
-- the active and previously closed intervals.
CREATE OR REPLACE FUNCTION review_submitted_observation(
    start_row review_transitions, pinned text, end_seq bigint, end_cut bigint, end_time timestamptz,
    rejection_report bigint,end_transition bigint
) RETURNS TABLE(sha text,source text,observed timestamptz,seq bigint,is_evidence boolean)
LANGUAGE sql STABLE AS $$
    SELECT d.sha,d.source,d.observed,d.seq,d.is_evidence
    FROM review_interval_changes(
        start_row.repo_id,start_row.sprint_id,start_row.task_id,pinned,start_row.request->>'head_sha',
        review_transition_cut(start_row),start_row.evidence_cut,start_row.recorded_at,
        end_seq,end_cut,end_time,review_issuance_seq(start_row.repo_id,start_row.sprint_id,start_row.task_id,start_row.request),
        start_row,rejection_report,end_transition) d
    ORDER BY review_observation_seq(start_row.repo_id,d.seq,d.is_evidence),d.observed,d.seq,d.source LIMIT 1
$$;

-- Reassignment after invalidation can wait for a ref to be
-- confirmed again. Once a successor has reported, a later departure
-- must also retire that report. Use the journal, not transaction time.
CREATE OR REPLACE FUNCTION review_first_vote(repo text,aid text,gen bigint)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT min(h.seq) FROM history h JOIN events e ON h.at=e.stored_at
      AND h.subject->>'event_id'=e.event_id
      AND h.subject->>'event_revision'=e.event_revision::text
    WHERE h.action='claim.stored' AND coalesce(h.subject->>'repo_id',repo)=repo
      AND coalesce(h.subject->>'role','guardrail')='guardrail'
      AND h.subject->>'assignment_id'=aid AND h.subject->>'generation'=gen::text
      AND (e.scope_repo,e.scope_role,e.assignment_id,e.generation)=(repo,'guardrail',aid,gen)
      AND e.report_type='guardrail_review' AND e.disposition='current'
$$;

-- An invalidated PR may still have no named ref. Use exactly the same
-- interval for a waiting successor and for a reassign recovered later.
-- Filter on the vote *before* selecting the earliest departure.
CREATE OR REPLACE FUNCTION review_successor_departure(
    repo text,sprint text,task text,pinned text,target text,aid text,gen bigint,
    issued_seq bigint,issued_cut bigint,issued_time timestamptz,
    end_seq bigint,end_cut bigint,end_time timestamptz,end_transition bigint
) RETURNS TABLE(sha text,source text,observed timestamptz,seq bigint,is_evidence boolean)
LANGUAGE sql STABLE AS $$
    SELECT c.sha,c.source,c.observed,c.seq,c.is_evidence FROM review_interval_changes(repo,sprint,task,pinned,target,
        issued_seq,issued_cut,issued_time,end_seq,end_cut,end_time,issued_seq,NULL,NULL,end_transition) c
    CROSS JOIN LATERAL (SELECT review_observation_seq(repo,c.seq,c.is_evidence) AS pos) h
    WHERE c.source='assignment' OR coalesce(c.writer_seq,h.pos)>review_first_vote(repo,aid,gen)
    ORDER BY h.pos,c.observed,c.seq,c.source LIMIT 1
$$;

-- Both the active review and a terminal rejection must recover the
-- interval from issuance to review start, including late ref bindings.
CREATE OR REPLACE FUNCTION review_before_start(
    t review_transitions, pinned text, issue history, a assignments
) RETURNS TABLE(sha text,source text,observed timestamptz,seq bigint,is_evidence boolean)
LANGUAGE sql STABLE AS $$
    SELECT * FROM review_preissue_observation(t.repo_id,t.sprint_id,t.task_id,pinned,a.target_sha,
        issue.seq,(issue.subject->>'evidence_cut')::bigint,a.issued_at,t.history_cut,t.evidence_cut,t.recorded_at,t.seq)
    WHERE t.request->>'action'='submit'
    UNION ALL
    SELECT * FROM review_successor_departure(t.repo_id,t.sprint_id,t.task_id,pinned,a.target_sha,
        a.assignment_id,a.generation,issue.seq,(issue.subject->>'evidence_cut')::bigint,
        a.issued_at,t.history_cut,t.evidence_cut,t.recorded_at,t.seq)
    WHERE t.request->>'action' IN ('reassign','head_changed')
$$;

-- A transfer ends authority even for an unsubmitted generation. Recover
-- its prior retirement without relying on the current slot pointer.
CREATE OR REPLACE FUNCTION review_unsubmitted_departures(repo text,sprint text,task text)
RETURNS TABLE(assignment_id text,generation bigint,target_sha text,sha text,source text,
              observed timestamptz,seq bigint,is_evidence boolean)
LANGUAGE sql STABLE AS $$
    WITH slots AS (
        SELECT h.seq,h.subject,(h.subject->>'evidence_cut')::bigint AS e_cut,
               lead(h.seq) OVER w AS next_seq,lead(h.at) OVER w AS next_time,
               lead((h.subject->>'evidence_cut')::bigint) OVER w AS next_cut
        FROM history h WHERE h.action='assignment.issued'
          AND h.subject->>'repo_id'=repo AND h.subject->>'role'='guardrail'
        WINDOW w AS (ORDER BY h.seq)
    ), issued AS (
        SELECT a.*,h.seq,h.e_cut,h.next_seq,h.next_time,h.next_cut,
               coalesce((
                    SELECT t.response->>'phase' FROM review_transitions t
                    WHERE (t.repo_id,t.sprint_id,t.task_id)=(repo,sprint,task)
                      AND t.response->>'outcome'<>'preserved_late'
                      -- An old rejection could only be recorded by the then
                      -- current reviewer. A later issuance that waited for
                      -- this rejection already belongs to Correction, even
                      -- if its transaction started while review was pending.
                      AND coalesce(t.history_cut<h.seq,t.recorded_at<a.issued_at
                          OR (t.request->>'action'='reject' AND t.response->>'outcome'='recorded'
                              AND review_issuance_seq(repo,sprint,task,t.request)<h.seq))
                    ORDER BY t.seq DESC LIMIT 1),'Development') AS prior_phase
        FROM slots h JOIN assignments a
          ON h.subject->>'assignment_id'=a.assignment_id AND h.subject->>'generation'=a.generation::text
        WHERE (a.repo_id,a.sprint_id,a.task_id)=(repo,sprint,task) AND a.role='guardrail'
          AND NOT EXISTS (SELECT FROM review_transitions t WHERE t.repo_id=repo
              AND t.request->>'action' IN ('submit','head_changed','reassign','replace')
              AND t.request->>'assignment_id'=a.assignment_id
              AND t.request->>'generation'=a.generation::text AND t.response->>'outcome'='recorded')
    )
    SELECT g.assignment_id,g.generation,g.target_sha,d.*
    FROM issued g
    LEFT JOIN LATERAL (
        SELECT subject->>'branch_ref' AS ref FROM history WHERE action='review.branch_bound'
          AND subject->>'repo_id'=repo AND subject->>'sprint_id'=sprint AND subject->>'task_id'=task
        ORDER BY seq LIMIT 1
    ) pin ON true
    CROSS JOIN LATERAL (
        SELECT * FROM review_preissue_observation(repo,sprint,task,pin.ref,g.target_sha,
            g.seq,g.e_cut,g.issued_at,g.next_seq,g.next_cut,g.next_time,NULL)
        WHERE g.prior_phase IN ('Development','Correction')
        UNION ALL
        SELECT * FROM review_successor_departure(repo,sprint,task,pin.ref,g.target_sha,
            g.assignment_id,g.generation,g.seq,g.e_cut,g.issued_at,g.next_seq,g.next_cut,g.next_time,NULL)
        -- A new reviewer may already own this slot while the previous
        -- review remains open. The next transition can be either a
        -- combined head change or a separate invalidation. Neither
        -- ordering extends the life of the successor's earlier vote.
        WHERE g.prior_phase IN ('Blocked','Pending','Approved','TimedOut')
    ) d
$$;

-- A retirement restored during upgrade is effective from the original
-- departure. The same rule applies at judgment and at each later claim.
-- Activity in another assignment must not move either cut.
CREATE OR REPLACE FUNCTION review_retired_before(
    repo text, sprint text, task text, aid text, gen bigint, cut bigint, cut_time timestamptz
) RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT FROM history retired
        WHERE retired.action='review.guardrail_retired'
          AND retired.subject->>'repo_id'=repo
          AND retired.subject->>'assignment_id'=aid AND retired.subject->>'generation'=gen::text
          AND CASE WHEN retired.subject ? 'cause_seq' THEN
              coalesce(review_observation_seq(repo,(retired.subject->>'cause_seq')::bigint,
                  (retired.subject->>'cause_evidence')::boolean)<cut,
                  (retired.subject->>'cause_time')::timestamptz<cut_time)
          ELSE coalesce(retired.seq<cut,retired.at<cut_time) END)
        -- A newly identified ref can reveal a departure earlier than
        -- an already recorded retirement. Keep the receipt immutable.
        OR EXISTS (SELECT FROM review_unsubmitted_departures(repo,sprint,task) d
            WHERE d.assignment_id=aid AND d.generation=gen
              AND coalesce(review_observation_seq(repo,d.seq,d.is_evidence)<cut,
                           d.observed<cut_time))
$$;

-- Resolve the original authority at the verdict and the last authority
-- of the task at the requested cut. An issuance on another task does not
-- erase an objection. While the holder may already have moved, reports
-- still belong to a specific generation. Only current revisions count.
CREATE OR REPLACE FUNCTION review_guard_support(
    repo text,sprint text,task text,target text,event_no bigint,inputs jsonb,
    verdict_pos bigint,verdict_time timestamptz,through_seq bigint
) RETURNS TABLE (blocked boolean, supported boolean) LANGUAGE sql STABLE AS $$
    WITH slots AS (
        SELECT h.seq,h.subject->>'assignment_id' AS aid,(h.subject->>'generation')::bigint AS gen,
               (h.subject->>'sprint_id',h.subject->>'task_id')=(sprint,task) AS here
        FROM history h WHERE h.action='assignment.issued' AND h.subject->>'repo_id'=repo
          AND h.subject->>'role'='guardrail' AND (through_seq IS NULL OR h.seq<through_seq)
    ), original AS (
        SELECT * FROM slots WHERE seq<verdict_pos ORDER BY seq DESC LIMIT 1
    ), holder AS (
        SELECT * FROM slots WHERE here ORDER BY seq DESC LIMIT 1
    ), claims AS (
        SELECT e.assignment_id,e.generation,e.event_id,e.event_revision,e.sprint_seq,e.report_type,
               e.report->'body'->>'verdict' AS vote,e.stored_at,h.pos
        FROM events e CROSS JOIN LATERAL (
            SELECT CASE WHEN count(*)=1 THEN min(h.seq) END AS pos
            FROM history h WHERE h.action='claim.stored' AND h.at=e.stored_at
              AND coalesce(h.subject->>'repo_id',repo)=repo
              AND coalesce(h.subject->>'role','guardrail')='guardrail'
              AND h.subject->>'assignment_id'=e.assignment_id
              AND h.subject->>'generation'=e.generation::text
              AND h.subject->>'event_id'=e.event_id
              AND h.subject->>'event_revision'=e.event_revision::text
        ) h
        WHERE (e.scope_repo,e.sprint_id,e.task_id,e.attributed_sha)=(repo,sprint,task,target)
          AND e.scope_role='guardrail' AND e.disposition='current'
          AND (through_seq IS NULL OR h.pos<through_seq OR h.pos IS NULL)
    ), at_verdict AS (
        SELECT DISTINCT ON (c.event_id) c.* FROM claims c JOIN original a
          ON a.here AND (c.assignment_id,c.generation)=(a.aid,a.gen)
        WHERE c.sprint_seq<event_no
        ORDER BY c.event_id,c.event_revision DESC
    ), at_cut AS (
        SELECT DISTINCT ON (c.event_id) c.* FROM claims c JOIN holder a
          ON (c.assignment_id,c.generation)=(a.aid,a.gen)
        ORDER BY c.event_id,c.event_revision DESC
    ), latest AS (
        SELECT * FROM at_cut WHERE report_type='guardrail_review' ORDER BY sprint_seq DESC LIMIT 1
    )
    SELECT
        -- Even a subsequent approval cannot undo an effective objection
        -- without a new judgment. Ignore lower revisions already superseded
        -- on arrival, and objections that were already retired on arrival.
        EXISTS (SELECT FROM (SELECT * FROM at_verdict WHERE report_type='guardrail_review'
                ORDER BY sprint_seq DESC LIMIT 1) c
                WHERE vote IN ('reject','needs_confirmation')
                  AND NOT review_retired_before(repo,sprint,task,c.assignment_id,c.generation,verdict_pos,verdict_time))
        OR EXISTS (SELECT FROM claims c
            WHERE c.sprint_seq>event_no AND c.report_type='guardrail_review'
              AND c.vote IN ('reject','needs_confirmation')
              AND NOT EXISTS (SELECT FROM claims prior
                  WHERE (prior.assignment_id,prior.generation,prior.event_id)=(c.assignment_id,c.generation,c.event_id)
                    AND prior.event_revision>c.event_revision AND prior.sprint_seq<c.sprint_seq)
              AND NOT review_retired_before(repo,sprint,task,c.assignment_id,c.generation,c.pos,c.stored_at)),
        EXISTS (SELECT FROM latest c
            WHERE vote='approve' AND c.sprint_seq<event_no AND inputs ? ('claim:'||c.event_id)
              AND CASE WHEN through_seq IS NULL THEN NOT review_guard_retired(repo,c.assignment_id,c.generation)
                       ELSE c.pos IS NOT NULL AND NOT review_retired_before(repo,sprint,task,c.assignment_id,
                            c.generation,through_seq,(SELECT at FROM history WHERE seq=through_seq)) END)
$$;

-- Recover one PR only from the merge and independent approval used by
-- this judgment. Evidence added later at the same head is not an input.
CREATE OR REPLACE FUNCTION review_input_pr(j judgments)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT CASE WHEN count(*)=count(e.body->>'pull_request')
              AND count(DISTINCT e.body->>'pull_request')=1
              AND bool_or(e.kind='merge' AND e.body->>'merged_sha'=j.merged_sha)
              AND bool_or(e.kind='review' AND e.body->>'state'='approved'
                          AND e.body->>'author'<>e.body->>'reviewer')
           THEN min((e.body->>'pull_request')::bigint) END
    FROM evidence e WHERE e.repo_id=j.repo_id AND e.sha=j.head_sha
      AND e.kind IN ('merge','review') AND j.facts->'inputs' ? ('evidence:'||e.evidence_id)
$$;

-- Bind the first service policy without changing the original verdict
-- or its journal receipt. A standalone migration has no policy to bind.
CREATE TABLE IF NOT EXISTS review_legacy_pr_scope (
    repo_id text NOT NULL,
    judgment_id text NOT NULL,
    pr_checks boolean NOT NULL,
    PRIMARY KEY (repo_id,judgment_id),
    FOREIGN KEY (repo_id,judgment_id) REFERENCES judgments(repo_id,judgment_id)
);
CREATE OR REPLACE TRIGGER review_legacy_pr_scope_append_only
    BEFORE UPDATE OR DELETE ON review_legacy_pr_scope
    FOR EACH ROW EXECUTE FUNCTION forbid_change();

-- Pin external verdicts even if an internal submission on a different
-- PR already exists at migration. Only the observation cases below
-- require a standalone repro worker to wait for service startup.
CREATE OR REPLACE VIEW review_external_pr_scope_to_bind AS
    SELECT j.repo_id,j.judgment_id
    FROM judgments j
    LEFT JOIN LATERAL (
        SELECT (t.request->>'pull_request')::bigint AS pr
        FROM review_transitions t
        WHERE (t.repo_id,t.sprint_id,t.task_id)=(j.repo_id,j.sprint_id,j.task_id)
        ORDER BY t.seq LIMIT 1
    ) first_pr ON true
    WHERE j.outcome='accepted' AND NOT EXISTS (
        SELECT FROM review_legacy_pr_scope p
        WHERE (p.repo_id,p.judgment_id)=(j.repo_id,j.judgment_id))
      AND (first_pr.pr IS NULL OR review_input_pr(j)<>first_pr.pr)
      AND EXISTS (
        SELECT FROM history v
        WHERE v.action='verdict.recorded' AND v.at=j.judged_at
          AND v.subject->>'judgment_id'=j.judgment_id AND v.subject->>'task_id'=j.task_id
          AND coalesce(v.subject->>'repo_id',j.repo_id)=j.repo_id
          AND coalesce(v.subject->>'sprint_id',j.sprint_id)=j.sprint_id
          AND NOT (v.subject ? 'approval_seq'));

CREATE OR REPLACE VIEW review_pending_pr_scope AS
    SELECT j.repo_id,j.sprint_id,j.task_id,j.judgment_id
    FROM judgments j
    WHERE j.outcome='accepted' AND NOT EXISTS (
        SELECT FROM review_legacy_pr_scope p
        WHERE (p.repo_id,p.judgment_id)=(j.repo_id,j.judgment_id))
      AND EXISTS (
        SELECT FROM history v
        CROSS JOIN LATERAL (
            SELECT t.history_cut,(t.request->>'pull_request')::bigint AS pr
            FROM review_transitions t
            WHERE (t.repo_id,t.sprint_id,t.task_id)=(j.repo_id,j.sprint_id,j.task_id)
            ORDER BY t.seq LIMIT 1
        ) first_pr
        WHERE v.action='verdict.recorded' AND v.at=j.judged_at
          AND v.subject->>'judgment_id'=j.judgment_id AND v.subject->>'task_id'=j.task_id
          AND coalesce(v.subject->>'repo_id',j.repo_id)=j.repo_id
          AND coalesce(v.subject->>'sprint_id',j.sprint_id)=j.sprint_id
          AND NOT (v.subject ? 'approval_seq')
          -- A first binding that already saw this verdict cannot change
          -- its restoration scope. Keep the conservative service hold
          -- for legacy bindings without a serialized journal position.
          AND (first_pr.history_cut IS NULL OR first_pr.history_cut<v.seq)
          AND EXISTS (
              SELECT FROM judgments earlier
              WHERE (earlier.repo_id,earlier.sprint_id,earlier.task_id,earlier.head_sha)
                   =(j.repo_id,j.sprint_id,j.task_id,j.head_sha)
                AND earlier.event_seq<j.event_seq AND earlier.outcome='accepted'
                AND review_input_pr(earlier)<>first_pr.pr));

-- A present approval_seq (even JSON null) marks a modern verdict.
-- Absence of external_pr on that receipt does not authorize inference.
-- Only pre-policy receipts can recover a PR from their original inputs.
CREATE OR REPLACE FUNCTION review_external_pr(j judgments,receipt jsonb,pinned boolean)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT coalesce((receipt->>'external_pr')::bigint,
        CASE WHEN pinned AND NOT (receipt ? 'approval_seq') THEN review_input_pr(j) END)
$$;

-- G3 and the later G1 replay use the same approval floor. Keep each
-- actual move away. Returning to the task cannot erase an objection
-- after an earlier handoff, and a first issuance elsewhere is not a move.
-- Never apply a future transfer to an older verdict. The guard's review
-- cursor is distinct from the branch cursor. Older rows use journal order.
-- For external SHA-only verdicts a NULL PR widens the review scope to
-- the repository and head. It must not turn off the renewal boundary.
CREATE OR REPLACE FUNCTION review_renewal_floor(
    repo text,sprint text,task text,target text,pr_no bigint,before_seq bigint
) RETURNS bigint LANGUAGE sql STABLE AS $$
    WITH guards AS (
        SELECT h.seq,(h.subject->>'sprint_id',h.subject->>'task_id')=(sprint,task) AS here,
               (h.subject->>'review_cut')::bigint AS review_cut
        FROM history h WHERE h.action='assignment.issued' AND h.subject->>'repo_id'=repo
          AND h.subject->>'role'='guardrail' AND (before_seq IS NULL OR h.seq<before_seq)
    ), ownership AS (
        SELECT *,lag(here) OVER (ORDER BY seq) AS was_here FROM guards
    ), moved AS (
        SELECT seq,review_cut FROM ownership WHERE was_here AND NOT here
    )
    SELECT max(e.seq) FROM moved m JOIN evidence e ON e.repo_id=repo
        AND e.kind='review' AND e.sha=target
        AND (pr_no IS NULL OR e.body->>'pull_request'=pr_no::text)
        AND e.body->>'state'='changes_requested' AND e.body->>'reviewer'<>e.body->>'author'
    LEFT JOIN LATERAL (
        SELECT CASE WHEN count(*)=1 THEN min(h.seq) END AS pos FROM history h
        WHERE h.action='evidence.ingested' AND h.at=e.stored_at
          AND h.subject->>'kind'='review' AND h.subject->>'sha'=target
          AND coalesce(h.subject->>'repo_id',repo)=repo AND h.subject->>'evidence_id'=e.evidence_id
    ) i ON true
    WHERE coalesce(e.seq>m.review_cut,i.pos>m.seq,true)
      AND (before_seq IS NULL OR i.pos IS NULL OR i.pos<before_seq)
      AND EXISTS (
          SELECT FROM judgments j JOIN history v ON v.action='verdict.recorded'
            AND v.subject->>'judgment_id'=j.judgment_id AND v.at=j.judged_at
            AND v.subject->>'task_id'=task AND coalesce(v.subject->>'repo_id',repo)=repo
            AND coalesce(v.subject->>'sprint_id',sprint)=sprint
          LEFT JOIN review_legacy_pr_scope p
            ON (p.repo_id,p.judgment_id)=(j.repo_id,j.judgment_id)
          WHERE (j.repo_id,j.sprint_id,j.task_id,j.head_sha)=(repo,sprint,task,target)
            AND j.outcome='accepted' AND v.seq<m.seq
            -- Only a definite attribution to a different PR can exclude
            -- the old acceptance. Keep SHA-only and ambiguous rows in scope.
            -- The prior verdict owns its policy, including a saved false.
            -- Unbound legacy rows retain the conservative SHA-wide scope.
            AND (pr_no IS NULL OR coalesce(review_external_pr(j,v.subject,p.pr_checks),pr_no)=pr_no)
            AND (SELECT here FROM guards WHERE seq<v.seq ORDER BY seq DESC LIMIT 1))
$$;

-- A completed handoff freezes observation, so check the judgment's
-- support at that journal position, not against later reviews. NULL
-- through_seq asks the same question at G1 / reviewer release today.
-- In particular a renewal after the reviewer left requires a surviving
-- approval *after* the dispute that the renewed judgment actually used.
CREATE OR REPLACE FUNCTION review_support_at(
    repo text,sprint text,task text,event_no bigint,through_seq bigint,pr_no bigint
) RETURNS boolean LANGUAGE sql STABLE AS $$
    WITH verdict AS (
        SELECT j.head_sha,j.judged_at,j.facts->'inputs' AS inputs,v.seq,
               CASE WHEN pr_no IS NULL THEN review_external_pr(j,v.subject,p.pr_checks)
                    ELSE (v.subject->>'external_pr')::bigint END AS external_pr,
               -- Missing legacy policy or required PR attribution cannot
               -- silently become a SHA-only approval.
               pr_no IS NULL AND NOT (v.subject ? 'approval_seq')
                   AND p.pr_checks IS NOT FALSE AS needs_pr,
               (v.subject->>'review_cut')::bigint AS review_cut
        FROM judgments j JOIN history v ON v.action='verdict.recorded' AND v.at=j.judged_at
          AND v.subject->>'judgment_id'=j.judgment_id AND v.subject->>'task_id'=task
          AND coalesce(v.subject->>'repo_id',repo)=repo AND coalesce(v.subject->>'sprint_id',sprint)=sprint
        LEFT JOIN review_legacy_pr_scope p
          ON (p.repo_id,p.judgment_id)=(j.repo_id,j.judgment_id)
        WHERE (j.repo_id,j.sprint_id,j.task_id,j.event_seq)=(repo,sprint,task,event_no)
          AND j.outcome='accepted'
    ), reviews AS (
        SELECT e.seq,e.evidence_id,e.body->>'reviewer' AS reviewer,e.body->>'state' AS state,
               coalesce(e.seq>v.review_cut,h.pos>v.seq,e.stored_at>=v.judged_at) AS later
        FROM verdict v JOIN evidence e ON e.repo_id=repo AND e.kind='review' AND e.sha=v.head_sha
        CROSS JOIN LATERAL (
            SELECT CASE WHEN count(*)=1 THEN min(i.seq) END AS pos FROM history i
            WHERE i.action='evidence.ingested' AND i.at=e.stored_at
              AND i.subject->>'kind'='review' AND i.subject->>'sha'=e.sha
              AND coalesce(i.subject->>'repo_id',repo)=repo AND i.subject->>'evidence_id'=e.evidence_id
        ) h
        WHERE e.body->>'reviewer'<>e.body->>'author'
          AND e.body->>'state' IN ('approved','changes_requested','dismissed')
          AND (coalesce(v.external_pr,pr_no) IS NULL
               OR e.body->>'pull_request'=coalesce(v.external_pr,pr_no)::text)
          AND (through_seq IS NULL OR h.pos<through_seq OR h.pos IS NULL)
    ), active AS (
        SELECT DISTINCT ON (reviewer) * FROM reviews ORDER BY reviewer,seq DESC
    )
    SELECT EXISTS (
        SELECT FROM verdict v
        CROSS JOIN LATERAL review_guard_support(repo,sprint,task,v.head_sha,event_no,
            v.inputs,v.seq,v.judged_at,through_seq) g
        -- Older judgments may list a returning guard's approval as well
        -- as the external vote. It cannot replace a withdrawn renewal.
        CROSS JOIN LATERAL (
            SELECT review_renewal_floor(repo,sprint,task,v.head_sha,
                        coalesce(v.external_pr,pr_no),v.seq) AS floor_seq
        ) renewal
        WHERE (NOT v.needs_pr OR v.external_pr IS NOT NULL)
          AND NOT g.blocked AND NOT EXISTS (SELECT FROM reviews WHERE state='changes_requested' AND later)
          AND NOT EXISTS (SELECT FROM active WHERE state='changes_requested')
          AND (v.external_pr IS NULL OR pr_no IS NULL OR v.external_pr=pr_no)
          AND ((v.external_pr IS NULL AND renewal.floor_seq IS NULL AND g.supported)
               OR EXISTS (
                   SELECT FROM active a WHERE a.state='approved' AND NOT a.later
                     AND v.inputs ? ('evidence:' || a.evidence_id)
                     AND a.seq>coalesce(renewal.floor_seq,0)))
    )
$$;

-- Apply the same ordering to the live candidate and to historical
-- reads that include the migration receipt. Preserve that receipt.
-- Only a ref read after every contributing developer was superseded
-- can replace an unresolved imported head. Missing proof stays unknown.
CREATE OR REPLACE FUNCTION review_remote_observation(h history)
RETURNS jsonb LANGUAGE sql STABLE AS $$
    SELECT CASE WHEN h.subject->>'source'='legacy_push' AND h.subject->>'head_sha' IS NULL
      THEN coalesce((
        SELECT h.subject || jsonb_build_object('head_sha',e.sha)
        FROM evidence e
        WHERE e.repo_id=h.subject->>'repo_id' AND e.kind='branch_head'
          AND e.body->>'ref'=h.subject->>'branch_ref'
          AND e.seq=(h.subject->>'prior_branch_seq')::bigint
          AND (SELECT bool_and(coalesce(b.superseded<review_observation_seq(e.repo_id,e.seq,true),false))
               FROM review_push_bounds b
               WHERE b.repo_id=e.repo_id AND b.ref=e.body->>'ref'
                 AND (b.issued IS NULL OR b.issued<h.seq))
      ),h.subject)
      ELSE h.subject END
$$;

-- A push could only be made by the active developer. At an old cut,
-- include the pushes whose developer had already relinquished its
-- slot. The import seq orders neither the push nor its receipt. In
-- particular, exclude other work still owning or later reusing the ref.
-- Preserve the difference between zero observations and unresolved ones.
CREATE OR REPLACE FUNCTION review_legacy_push_at_cut(
    repo text, ref text, through_seq bigint, observation_seq bigint
) RETURNS TABLE(origin bigint,sha text) LANGUAGE sql STABLE AS $$
    SELECT h.seq,CASE WHEN count(DISTINCT b.sha)=1 THEN min(b.sha) END
    FROM history h JOIN review_push_bounds b ON b.repo_id=repo AND b.ref=$2
    WHERE h.seq>through_seq AND h.action='review.remote_head'
      AND h.subject->>'repo_id'=repo AND h.subject->>'branch_ref'=$2
      AND h.subject->>'source'='legacy_push'
      AND b.superseded<=through_seq
      AND (observation_seq IS NULL OR b.superseded>=observation_seq)
    GROUP BY h.seq
$$;

-- Identify the observation at a particular journal position. Keep a
-- missing observation distinct from an observed but unresolved head.
-- A migrated binding was inserted later than its actual issuance.
CREATE OR REPLACE FUNCTION review_branch_at_cut(
    repo text,sprint text,task text,h_cut bigint,e_cut bigint,until_time timestamptz
) RETURNS jsonb LANGUAGE sql STABLE AS $$
    WITH explicit_ref AS (
        SELECT b.subject->>'branch_ref' AS ref
        FROM history b WHERE b.action='review.branch_bound'
          AND b.subject->>'repo_id'=repo AND b.subject->>'sprint_id'=sprint AND b.subject->>'task_id'=task
          AND (h_cut IS NULL OR CASE WHEN b.actor='coordinator-migration'
               THEN EXISTS (SELECT FROM review_developer_issues d
                   WHERE (d.repo_id,d.sprint_id,d.task_id)=(repo,sprint,task) AND d.seq<=h_cut
                     AND d.assignment_id=b.subject->>'assignment_id'
                     AND d.generation::text=b.subject->>'generation')
               ELSE b.seq<=h_cut END)
        ORDER BY b.seq LIMIT 1
    ), pin AS (
        SELECT ref FROM explicit_ref
        UNION ALL
        SELECT review_pr_ref(repo,sprint,task)
        WHERE NOT EXISTS (SELECT FROM explicit_ref)
    )
    SELECT jsonb_build_object('sprint_id',sprint,'task_id',task,'branch_ref',pin.ref) ||
        CASE WHEN prior.origin IS NOT NULL AND remote.seq IS NULL
             THEN jsonb_build_object('remote_seq',prior.origin,'head_sha',
                    CASE WHEN e.seq IS NULL OR e.sha=prior.sha THEN prior.sha END)
             WHEN remote.seq IS NOT NULL AND coalesce(e.seq,0)<=coalesce((remote.subject->>'prior_branch_seq')::bigint,0)
             THEN jsonb_build_object('remote_seq',remote.seq,'head_sha',remote.subject->>'head_sha')
             WHEN e.seq IS NOT NULL THEN jsonb_build_object('evidence_seq',e.seq,'head_sha',e.sha)
             ELSE '{}'::jsonb END
    FROM (SELECT ref FROM pin WHERE ref IS NOT NULL) pin LEFT JOIN LATERAL (
        SELECT h.seq,review_remote_observation(h) AS subject FROM history h WHERE h.action='review.remote_head'
          AND h.subject->>'repo_id'=repo AND h.subject->>'branch_ref'=pin.ref
          AND (h_cut IS NULL OR h.seq<=h_cut)
        ORDER BY h.seq DESC LIMIT 1
    ) remote ON true
    LEFT JOIN LATERAL (
        SELECT e.seq,e.sha FROM evidence e WHERE e.repo_id=repo AND e.kind='branch_head' AND e.body->>'ref'=pin.ref
          AND coalesce(e.seq<=e_cut,review_observation_seq(repo,e.seq,true)<=h_cut,
                       e.stored_at<=until_time,true)
        ORDER BY e.seq DESC LIMIT 1
    ) e ON true
    LEFT JOIN LATERAL review_legacy_push_at_cut(repo,pin.ref,h_cut,
        review_observation_seq(repo,e.seq,true)) prior ON h_cut IS NOT NULL AND remote.seq IS NULL
$$;

CREATE OR REPLACE FUNCTION review_branch_matches(observation jsonb,target text)
RETURNS boolean LANGUAGE sql IMMUTABLE AS $$
    SELECT NOT coalesce(observation ? 'head_sha',false)
        OR observation->>'head_sha' IS NOT DISTINCT FROM target
$$;

-- A mismatch at the second move is a pending handoff. Only the
-- first real confirmation on that ref can finish it, while both
-- roles remain away. Freeze the observation at that event, before
-- a different task can reuse the ref. Do not use migration time,
-- transaction start or a later assignment as a confirmation.
CREATE OR REPLACE FUNCTION review_transfer_end(
    repo text,sprint text,task text,target text,obs jsonb,
    moved bigint,e_cut bigint,moved_at timestamptz
) RETURNS TABLE(pos bigint,e_pos bigint,ended timestamptz) LANGUAGE sql STABLE AS $$
    SELECT moved,e_cut,moved_at WHERE review_branch_matches(obs,target)
    UNION ALL
    (SELECT h.seq,coalesce(e.seq,(h.subject->>'prior_branch_seq')::bigint),h.at
     FROM history h LEFT JOIN evidence e ON h.action='evidence.ingested'
       AND e.repo_id=repo AND e.kind='branch_head' AND e.sha=target
       AND e.body->>'ref'=obs->>'branch_ref' AND e.evidence_id=h.subject->>'evidence_id'
       AND review_observation_seq(repo,e.seq,true)=h.seq
     WHERE NOT review_branch_matches(obs,target) AND h.seq>moved
       AND (e.seq IS NOT NULL OR (h.action='review.remote_head'
            AND h.subject->>'repo_id'=repo AND h.subject->>'branch_ref'=obs->>'branch_ref'
            AND h.subject->>'source' NOT IN ('legacy_push','legacy_merge_conflict')
            AND h.subject->>'head_sha'=target))
       AND NOT EXISTS (SELECT FROM history r WHERE r.seq>moved AND r.seq<h.seq
           AND r.action='assignment.issued' AND r.subject->>'repo_id'=repo
           AND r.subject->>'sprint_id'=sprint AND r.subject->>'task_id'=task
           AND r.subject->>'role' IN ('development','guardrail'))
     ORDER BY h.seq LIMIT 1)
$$;

-- End at the first handoff that left neither role on the accepted
-- task. A return and a second transfer must not extend this interval.
-- Evaluate the judgment in force at each transfer. A later judgment
-- changes eligibility, never the end of an already completed handoff.
CREATE OR REPLACE FUNCTION review_handoff_cut(repo text, sprint text, task text, target text)
RETURNS TABLE(h_cut bigint,e_cut bigint,until_time timestamptz) LANGUAGE sql STABLE AS $$
    WITH verdict AS (
        SELECT j.outcome,j.head_sha,j.judged_at,j.event_seq,
               (SELECT max(h.seq) FROM history h WHERE h.action='verdict.recorded'
                  AND h.subject->>'judgment_id'=j.judgment_id AND h.subject->>'task_id'=j.task_id
                  AND coalesce(h.subject->>'repo_id',repo)=repo
                  AND coalesce(h.subject->>'sprint_id',sprint)=sprint
                  AND h.at=j.judged_at) AS verdict_seq
        FROM judgments j
        WHERE (j.repo_id,j.sprint_id,j.task_id)=(repo,sprint,task)
    ), issued AS (
        SELECT seq,at,subject,subject->>'role' AS role,
               (subject->>'sprint_id',subject->>'task_id')=(sprint,task) AS here
        FROM history WHERE action='assignment.issued' AND subject->>'repo_id'=repo
          AND subject->>'role' IN ('development','guardrail')
    ), moves AS (
        SELECT *,lag(here) OVER (PARTITION BY role ORDER BY seq) AS was_here FROM issued
    )
    SELECT finish.pos,finish.e_pos,finish.ended FROM moves t
    CROSS JOIN LATERAL (
        SELECT outcome,head_sha,event_seq FROM verdict
        WHERE coalesce(t.seq>verdict_seq,t.at>=judged_at)
        ORDER BY event_seq DESC LIMIT 1
    ) v
    CROSS JOIN LATERAL review_transfer_end(repo,sprint,task,target,
        CASE WHEN (t.subject->'departing_branch'->>'sprint_id',t.subject->'departing_branch'->>'task_id')=(sprint,task)
             THEN t.subject->'departing_branch'
             ELSE review_branch_at_cut(repo,sprint,task,t.seq,(t.subject->>'evidence_cut')::bigint,t.at) END,
        t.seq,(t.subject->>'evidence_cut')::bigint,t.at) finish
    WHERE v.outcome='accepted' AND v.head_sha=target
      AND review_judgment_current(repo,sprint,task,v.event_seq)
      AND review_support_at(repo,sprint,task,v.event_seq,t.seq,
          (SELECT (r.request->>'pull_request')::bigint FROM review_transitions r
           WHERE (r.repo_id,r.sprint_id,r.task_id)=(repo,sprint,task) ORDER BY r.seq LIMIT 1))
      AND t.was_here AND NOT t.here
      -- A delayed match can close only an uninterrupted acceptance.
      -- The approval transition alone cannot reveal a later failed CI
      -- verdict. Compare journal positions, including after a restart,
      -- without letting a judgment after confirmation reopen a handoff.
      AND NOT EXISTS (
          SELECT FROM verdict later
          WHERE finish.pos>t.seq AND later.event_seq>v.event_seq
            AND coalesce(later.verdict_seq<finish.pos,later.judged_at<=finish.ended)
            AND (later.outcome<>'accepted' OR later.head_sha IS DISTINCT FROM target))
      AND (finish.pos=t.seq OR review_support_at(repo,sprint,task,v.event_seq,finish.pos,
          (SELECT (r.request->>'pull_request')::bigint FROM review_transitions r
           WHERE (r.repo_id,r.sprint_id,r.task_id)=(repo,sprint,task) ORDER BY r.seq LIMIT 1)))
      AND NOT coalesce((SELECT other.here FROM issued other
              WHERE other.role<>t.role AND other.seq<t.seq ORDER BY other.seq DESC LIMIT 1),false)
    ORDER BY t.seq LIMIT 1
$$;

-- A pre-existing mismatch is a hold, not evidence of a change during
-- review. Apply the same comparison to G1, G3 and publication. A newer
-- ref observation supersedes a push only beyond its evidence cursor.
CREATE OR REPLACE FUNCTION review_bound_head_matches(repo text, sprint text, task text, target text)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT review_branch_matches(review_branch_at_cut(repo,sprint,task,
        cutoff.h_cut,cutoff.e_cut,cutoff.until_time),target)
    FROM (SELECT 1) anchor LEFT JOIN LATERAL review_handoff_cut(repo,sprint,task,target) cutoff ON true
$$;

CREATE OR REPLACE FUNCTION restore_review_observations(repo text, sprint text, task text)
RETURNS void LANGUAGE sql AS $$
    INSERT INTO history(actor,action,subject)
    SELECT 'coordinator','review.guardrail_retired',jsonb_build_object(
        'repo_id',repo,'sprint_id',sprint,'task_id',task,'assignment_id',d.assignment_id,
        'generation',d.generation,'target_sha',d.target_sha,'observed_sha',d.sha,'source',d.source,
        'cause_time',d.observed,'cause_seq',d.seq,'cause_evidence',d.is_evidence)
    FROM review_unsubmitted_departures(repo,sprint,task) d
    WHERE NOT review_guard_retired(repo,d.assignment_id,d.generation);

    -- Terminal rejection leaves a CAS pointer but no open review.
    -- An earlier pre-submission departure retires only its issuance.
    -- Preserve the terminal transition and handoff evidence unchanged.
    INSERT INTO history(actor,action,subject)
    SELECT 'coordinator','review.guardrail_retired',jsonb_build_object(
        'repo_id',repo,'sprint_id',sprint,'task_id',task,'assignment_id',a.assignment_id,
        'generation',a.generation,'target_sha',a.target_sha,'observed_sha',d.sha,'source',d.source,
        'cause_time',d.observed,'cause_seq',d.seq,'cause_evidence',d.is_evidence)
    FROM review_transitions s
    JOIN assignments a ON (a.repo_id,a.sprint_id,a.task_id)=(s.repo_id,s.sprint_id,s.task_id)
        AND a.role='guardrail' AND a.assignment_id=s.request->>'assignment_id'
        AND a.generation::text=s.request->>'generation'
    JOIN history h ON h.action='assignment.issued' AND h.subject->>'repo_id'=a.repo_id
        AND h.subject->>'role'=a.role AND h.subject->>'assignment_id'=a.assignment_id
        AND h.subject->>'generation'=a.generation::text
    LEFT JOIN LATERAL (
        SELECT subject->>'branch_ref' AS ref FROM history WHERE action='review.branch_bound'
          AND subject->>'repo_id'=repo AND subject->>'sprint_id'=sprint AND subject->>'task_id'=task
        ORDER BY seq LIMIT 1
    ) pin ON true
    CROSS JOIN LATERAL review_before_start(s,pin.ref,h,a) d
    WHERE (s.repo_id,s.sprint_id,s.task_id)=(repo,sprint,task)
      AND s.request->>'action' IN ('submit','reassign','head_changed')
      AND s.response->>'outcome'='recorded' AND NOT review_guard_retired(repo,a.assignment_id,a.generation)
      AND EXISTS (SELECT FROM review_transitions r
        WHERE (r.repo_id,r.sprint_id,r.task_id)=(repo,sprint,task) AND r.seq>s.seq
          AND r.request->>'action'='reject' AND r.response->>'outcome'='recorded'
          AND r.response->>'phase'='Blocked' AND r.request->>'assignment_id'=a.assignment_id
          AND r.request->>'generation'=a.generation::text);

    -- A submitted review has two intervals. During ordinary preissue
    -- only that generation can be retired. During review the change
    -- also disqualifies the PR. A rejection starts authorized correction.
    WITH latest AS (
        SELECT * FROM review_transitions WHERE (repo_id,sprint_id,task_id)=(repo,sprint,task)
          AND response->>'outcome'<>'preserved_late' ORDER BY seq DESC LIMIT 1
    ), started AS (
        SELECT * FROM review_transitions WHERE (repo_id,sprint_id,task_id)=(repo,sprint,task)
          AND request->>'action' IN ('submit','head_changed','reassign','replace')
          AND response->>'outcome'='recorded' ORDER BY seq DESC LIMIT 1
    )
    INSERT INTO review_transitions(repo_id,sprint_id,task_id,event_id,principal,request,response)
    SELECT repo,sprint,task,'observed-' || gen_random_uuid()::text,'coordinator',
           jsonb_build_object('action','development_changed','head_sha',d.sha,
               'source',d.source,'pull_request',s.request->'pull_request',
               'pre_submission',d.pre_submission,'review_seq',s.seq,'cause_seq',d.seq,
               'reviewer_id',s.request->>'assignment_id','reviewer_generation',s.request->'generation',
               'assignment_id',pin.subject->>'assignment_id','generation',pin.subject->'generation'),
           jsonb_build_object('outcome','recorded','phase',l.response->>'phase',
               'unauthorized_head_change',l.response->'unauthorized_head_change'='true'
                   OR (NOT d.pre_submission AND l.response->>'phase'<>'Correction'),
               'approved_head',null)
    FROM started s CROSS JOIN latest l
    LEFT JOIN LATERAL (
        SELECT h.subject FROM history h WHERE h.action='review.branch_bound'
           AND h.subject->>'repo_id'=repo AND h.subject->>'sprint_id'=sprint AND h.subject->>'task_id'=task
        ORDER BY h.seq LIMIT 1
    ) pin ON true
    LEFT JOIN LATERAL review_handoff_cut(repo,sprint,task,s.request->>'head_sha') cutoff ON true
    CROSS JOIN LATERAL (
        SELECT false AS pre_submission,c.sha,c.source,c.observed,c.seq
        FROM review_submitted_observation(s::review_transitions,pin.subject->>'branch_ref',
            cutoff.h_cut,cutoff.e_cut,cutoff.until_time,NULL,NULL) c
        UNION ALL
        -- A direct first submission created the PR binding. No push
        -- could have passed the old write gate before that binding or
        -- while pending. A confirmed change proves retirement, even
        -- when multiple correction pushes cannot establish the latest
        -- SHA. Do not select a winner by request ID. The separate
        -- remote_head import remains unknown until a new observation.
        SELECT false,CASE WHEN count(DISTINCT w.result->>'head_sha')=1
                          THEN min(w.result->>'head_sha') END,
               CASE WHEN count(*)=1 THEN 'legacy_correction:' || min(w.request_id)
                    ELSE 'legacy_correction:multiple' END,NULL,NULL
        FROM github_write_intents w
        JOIN review_developer_issues a ON a.repo_id=w.repo_id
          AND a.assignment_id=w.request->'candidate'->>'assignment_id'
          AND a.generation::text=w.request->'candidate'->>'generation'
          AND a.request->>'branch_ref'='refs/heads/' || (w.request->>'branch')
        WHERE s.history_cut IS NULL AND l.response->>'phase'='Correction'
          AND (a.repo_id,a.sprint_id,a.task_id)=(repo,sprint,task)
          AND a.target_sha=s.request->>'head_sha' AND a.request->>'branch_ref'=pin.subject->>'branch_ref'
          AND w.pull_request::text=s.request->>'pull_request'
          AND w.request->'candidate' @> jsonb_build_object('repo_id',repo,'sprint_id',sprint,
              'task_id',task,'pull_request',w.pull_request,'head_sha',w.result->>'head_sha')
          AND w.request->'merge'='false' AND w.result->>'outcome'='pushed'
          AND w.result->>'head_sha'<>s.request->>'head_sha'
          -- Establish that the PR or this developer was unavailable
          -- before an uninterrupted push-disabled interval. A later
          -- head_changed, reassign or timeout replacement can change
          -- the candidate without reopening writes. A previous
          -- Correction or an ambiguous pre-submit push breaks the proof.
          AND EXISTS (
              SELECT FROM review_transitions u
              WHERE (u.repo_id,u.sprint_id,u.task_id)=(repo,sprint,task)
                AND u.seq<=s.seq AND u.response->>'outcome'='recorded'
                AND u.request->>'action' IN ('submit','head_changed','reassign','replace')
                AND u.request->'pull_request'=s.request->'pull_request'
                -- A request can start before submission and acquire the
                -- lock after it. Submission needed its own current SHA.
                -- Use the same last possible issuance as review_changes,
                -- only for submit, never for an independent ref reading.
                AND (a.not_before>u.recorded_at OR (u.request->>'action'='submit' AND (
                    a.seq>review_developer_at(repo,sprint,task,u.request->>'head_sha',u.recorded_at)
                    OR NOT EXISTS (
                        SELECT FROM review_transitions earlier
                        WHERE (earlier.repo_id,earlier.sprint_id,earlier.task_id)=(repo,sprint,task)
                          AND earlier.seq<u.seq AND earlier.response->>'outcome'='recorded'))))
                AND NOT EXISTS (
                    SELECT FROM review_transitions t
                    WHERE (t.repo_id,t.sprint_id,t.task_id)=(repo,sprint,task)
                      AND t.seq BETWEEN u.seq AND s.seq
                      AND t.response->>'outcome'='recorded'
                      -- Observation rows carry the phase but no API permission field.
                      AND (t.response->>'phase' IN ('Pending','Approved','Blocked','TimedOut')) IS NOT TRUE)
          )
        HAVING count(*)>0
        UNION ALL
        SELECT false,NULL,'legacy_merge_conflict:' || m.request_id,NULL,NULL FROM legacy_merge_conflicts m
        WHERE (m.repo_id,m.sprint_id,m.task_id)=(repo,sprint,task)
          AND s.history_cut IS NULL AND m.pull_request::text=s.request->>'pull_request'
          AND m.candidate=s.request->>'head_sha' AND l.response->>'phase'='Approved'
        UNION ALL
        SELECT true,p.sha,p.source,p.observed,p.seq FROM assignments a JOIN history h
          ON h.action='assignment.issued' AND h.subject->>'repo_id'=repo AND h.subject->>'role'='guardrail'
          AND h.subject->>'assignment_id'=a.assignment_id AND h.subject->>'generation'=a.generation::text
        CROSS JOIN LATERAL review_before_start(s::review_transitions,pin.subject->>'branch_ref',h,a) p
        WHERE s.request->>'action' IN ('submit','reassign','head_changed') AND (a.repo_id,a.sprint_id,a.task_id)=(repo,sprint,task)
          AND a.assignment_id=s.request->>'assignment_id' AND a.generation::text=s.request->>'generation'
        ORDER BY pre_submission,observed,seq,source LIMIT 1
    ) d
    WHERE l.response->>'phase' IN ('Pending','Approved','TimedOut','Correction')
      AND NOT EXISTS (SELECT FROM review_transitions t
          WHERE (t.repo_id,t.sprint_id,t.task_id)=(repo,sprint,task)
            AND t.seq>s.seq AND t.request->>'action'='development_changed'
            AND (d.pre_submission OR t.request->'pre_submission' IS DISTINCT FROM 'true'::jsonb));

    -- A later submission clears the previous round's departure, not
    -- a PR violation. Inspect each prior interval through its first stop.
    -- A same-head invalidation may have retired only the preissue
    -- departure. A later binding can still prove a distinct departure
    -- during the submitted review, before that invalidation.
    -- Record a newly discovered violation after the immutable receipts,
    -- without retiring the current corrected candidate.
    WITH latest AS (
        SELECT * FROM review_transitions WHERE (repo_id,sprint_id,task_id)=(repo,sprint,task)
          AND response->>'outcome'<>'preserved_late' ORDER BY seq DESC LIMIT 1
    )
    INSERT INTO review_transitions(repo_id,sprint_id,task_id,event_id,principal,request,response)
    SELECT repo,sprint,task,'violation-' || gen_random_uuid()::text,'coordinator',
           jsonb_build_object('action','prior_violation','head_sha',d.sha,'source',d.source,
               'review_seq',s.seq,'pull_request',s.request->'pull_request'),
           jsonb_build_object('outcome','recorded','phase',l.response->>'phase',
               'unauthorized_head_change',true,'approved_head',null)
    FROM latest l CROSS JOIN review_transitions s
    JOIN LATERAL (
        SELECT * FROM review_transitions t
        WHERE (t.repo_id,t.sprint_id,t.task_id)=(repo,sprint,task) AND t.seq>s.seq
          AND (t.request->>'action' IN ('reject','invalidate','replace','head_changed','reassign','submit')
               OR (t.request->>'action'='timeout' AND t.response->>'phase'='Blocked'))
          AND t.response->>'outcome'='recorded' ORDER BY t.seq LIMIT 1
    ) stop ON stop.request->>'action' IN ('reject','replace','timeout','invalidate','head_changed')
    LEFT JOIN LATERAL (
        SELECT h.subject->>'branch_ref' AS ref FROM history h WHERE h.action='review.branch_bound'
          AND h.subject->>'repo_id'=repo AND h.subject->>'sprint_id'=sprint AND h.subject->>'task_id'=task
        ORDER BY h.seq LIMIT 1
    ) pin ON true
    CROSS JOIN LATERAL review_submitted_observation(s,pin.ref,
        review_transition_cut(stop::review_transitions),stop.evidence_cut,stop.recorded_at,
        review_rejection_report_seq(stop::review_transitions),stop.seq) d
    WHERE (s.repo_id,s.sprint_id,s.task_id)=(repo,sprint,task)
      AND s.request->>'action' IN ('submit','head_changed','reassign','replace')
      AND s.response->>'outcome'='recorded'
      -- A recorded rejection required the original guard to still own
      -- the slot. Its successor is an extra upper bound on that interval.
      -- Keep the recorded time test as well: later issuance alone does
      -- not put an earlier, already authorized correction before reject.
      AND NOT EXISTS (
          SELECT FROM history g
          WHERE stop.history_cut IS NULL AND stop.request->>'action'='reject'
            AND g.action='assignment.issued' AND g.subject->>'role'='guardrail'
            AND g.subject->>'repo_id'=repo
            AND g.seq>review_issuance_seq(repo,sprint,task,stop.request)
            AND g.seq<=review_observation_seq(repo,d.seq,d.is_evidence))
      AND (l.response->>'unauthorized_head_change'='false'
        OR (stop.request->>'action'='reject' AND stop.response->>'phase'='Blocked'
            AND NOT EXISTS (SELECT FROM review_transitions v
              WHERE (v.repo_id,v.sprint_id,v.task_id)=(repo,sprint,task)
                AND v.request->>'action'='prior_violation' AND v.request->>'review_seq'=s.seq::text)))
    -- A terminal interval needs its own fence even when a previous
    -- round already disqualified the PR. Keep replay idempotent.
    ORDER BY (stop.response->>'phase'='Blocked' AND stop.request->>'action'='reject') DESC,
             s.seq,d.observed,d.seq LIMIT 1;
$$;

-- Migration calls restore_review_observations after binding legacy PR scope.
-- A schema-only process must not append an irreversible departure while
-- the effective check policy of that task is still unknown.

-- 02-06: additive migration, preserving older queued requests and their IDs.
ALTER TABLE repro_requests ADD COLUMN IF NOT EXISTS run_key text;
ALTER TABLE repro_requests ADD COLUMN IF NOT EXISTS runner_image text;
ALTER TABLE repro_requests ADD COLUMN IF NOT EXISTS result jsonb;

-- 02-08: a registered approval binds one successor assignment to an exact spec revision.
CREATE TABLE IF NOT EXISTS followup_plans (
    repo_id text NOT NULL,
    plan_id text NOT NULL,
    trigger_task text NOT NULL,
    sprint_id text NOT NULL,
    sprint_revision bigint NOT NULL,
    task_id text NOT NULL,
    approved_by text NOT NULL,
    policy_digest text NOT NULL,
    assignment jsonb NOT NULL,
    disposition jsonb NOT NULL DEFAULT '{"state":"waiting"}',
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    assigned_at timestamptz,
    PRIMARY KEY (repo_id, plan_id),
    UNIQUE (repo_id, sprint_id, sprint_revision, task_id)
);
