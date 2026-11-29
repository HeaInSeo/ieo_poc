//! P02: a synthetic publisher, observer and worker drive real coordinator HTTP/DB.
mod common;

use common::*;
use ieo_evidence::clock::{Clock, MockClock};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::{Duration, UNIX_EPOCH};

fn digest(input: &str) -> String {
    hex::encode(Sha256::digest(input))
}

fn event(clock: &MockClock, kind: &str, data: Value) {
    println!(
        "{}",
        json!({"clock":clock.kind(), "t_ms":clock.now().duration_since(UNIX_EPOCH).unwrap().as_millis(),
              "event":kind,"data":data})
    );
}

fn source(revision: &str, requirement: &str, note: &str) -> Value {
    json!({"page":"p02-fixture", "requirement_id":"P02-REQ-A", "revision":revision,
           "content_digest":digest(&format!("{requirement}\n{note}")),
           "requirement_digest":digest(requirement), "required_check":requirement})
}

fn publish(env: &Env, clock: &MockClock, revision: u64, source: &Value) -> Value {
    let mut candidate = spec("repo-a", revision, 3);
    candidate["sources"] = json!([{
        "kind":"provided_document", "ref":"p02-fixture", "revision":source["revision"],
        "digest":source["content_digest"], "observed_at":null
    }]);
    candidate["tasks"][0]["verification"] = json!(format!(
        "Run baseline and {}",
        source["required_check"].as_str().unwrap()
    ));
    candidate["tasks"][1]["prerequisites"] = json!([]);
    candidate["digest"] = json!(ieo_spec::spec_digest(&candidate));
    event(
        clock,
        "published",
        json!({"revision":revision,"digest":candidate["digest"],"source":source}),
    );
    let (status, reply) = env.post_k(
        "alice",
        "/v0/sprints?mode=executable",
        &format!("p02-publish-{revision}"),
        &candidate,
    );
    assert_eq!(status, 201, "{reply}");
    let (status, received) = env.get("alice", &format!("/v0/sprints/POC-01/revisions/{revision}"));
    assert_eq!(status, 200);
    assert_eq!(received["digest"], candidate["digest"]);
    event(
        clock,
        "received",
        json!({"revision":revision,"digest":received["digest"],"response":received}),
    );
    candidate
}

fn approve(env: &Env, clock: &MockClock, candidate: &Value) {
    let revision = candidate["revision"].as_u64().unwrap();
    let (status, result) = env.post(
        "bob",
        &format!("/v0/sprints/POC-01/revisions/{revision}/semantic-review"),
        &json!({"decision":"passed","reason":"P02 isolated review","digest":candidate["digest"]}),
    );
    assert_eq!(status, 201, "{result}");
    event(
        clock,
        "approved",
        json!({"revision":revision,"digest":candidate["digest"],"reviewer":"bob"}),
    );
}

fn assign_version(env: &Env, revision: u64, id: &str, sha: &str, previous: Value) -> (u16, Value) {
    env.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
            "repo_id":"repo-a","role":"development","assignment_id":id,"generation":0,
            "sprint_id":"POC-01","sprint_revision":revision,"task_id":"01-01",
            "target_sha":sha,"expected_current":previous,
        }),
    )
}

fn apply(incoming: &Value, clock: &MockClock, approved: &Value) -> Option<Value> {
    if incoming["revision"] != approved["revision"]
        || incoming["digest"] != approved["digest"]
        || ieo_spec::spec_digest(incoming) != approved["digest"].as_str()?
    {
        return None;
    }
    event(
        clock,
        "applied",
        json!({"revision":incoming["revision"],"digest":incoming["digest"]}),
    );
    Some(incoming.clone())
}

fn observe_source(previous: &Value, observation: Option<&Value>) -> &'static str {
    let Some(observation) = observation else {
        return "unknown";
    };
    if [
        "page",
        "requirement_id",
        "revision",
        "content_digest",
        "requirement_digest",
    ]
    .iter()
    .any(|key| observation[*key].as_str().is_none())
        || observation["page"] != previous["page"]
        || observation["requirement_id"] != previous["requirement_id"]
    {
        return "unknown";
    }
    if observation["requirement_digest"] != previous["requirement_digest"] {
        "affected"
    } else {
        "unchanged"
    }
}

#[test]
fn p02_missed_delivery_and_source_change() {
    let Some(env) = start() else { return };
    let clock = MockClock::at_unix_ms(0);
    let original = source("r1", "contract-v1", "initial");
    let v1 = publish(&env, &clock, 5, &original);
    approve(&env, &clock, &v1);
    assert_eq!(assign_version(&env, 5, "P02-A", SHA1, Value::Null).0, 201);
    assert_eq!(
        assign(&env, "guardrail", "P02-U", 0, "01-02", SHA3, Value::Null).0,
        201
    );
    let mut applied = apply(&v1, &clock, &v1).expect("initial application");
    clock.advance(Duration::from_secs(1));

    let updated = source("r2", "contract-v2", "initial");
    let unrelated = source("r2-note", "contract-v1", "wording only");
    let sent_at = clock.now();
    event(
        &clock,
        "source_published",
        json!({"affected":updated,"unrelated_control":unrelated}),
    );
    let v2 = publish(&env, &clock, 6, &updated);
    event(
        &clock,
        "delivery_dropped",
        json!({"revision":6,"digest":v2["digest"]}),
    );
    assert_eq!(applied["digest"], v1["digest"]);
    let current = json!({"assignment_id":"P02-A","generation":0});
    let (status, pending) = assign_version(&env, 6, "P02-B", SHA2, current.clone());
    assert_eq!(
        (status, code(&pending).as_str()),
        (422, "SEMANTIC_REVIEW_NOT_PASSED")
    );

    clock.advance(Duration::from_secs(4));
    let partial = json!({"page":updated["page"],"revision":updated["revision"]});
    assert_eq!(observe_source(&original, None), "unknown");
    assert_eq!(observe_source(&original, Some(&partial)), "unknown");
    assert_eq!(observe_source(&original, Some(&unrelated)), "unchanged");
    assert_eq!(observe_source(&original, Some(&updated)), "affected");
    assert!(clock.now().duration_since(sent_at).unwrap() <= Duration::from_secs(5));
    event(
        &clock,
        "reconciled",
        json!({"read_failed":"unknown","partial":"unknown",
        "note_change":"unchanged","source_change":"affected","source":updated,
        "published_revision":v2["revision"],"published_digest":v2["digest"],
        "applied_revision":applied["revision"],"applied_digest":applied["digest"]}),
    );

    clock.advance(Duration::from_secs(1));
    event(
        &clock,
        "hold",
        json!({"affected":"01-01","unaffected":"01-02","applied":applied["digest"]}),
    );
    let (status, reply) = env.post(
        "gr-a",
        "/v0/agent/reports",
        &report("guardrail", "p02-unrelated", "P02-U", 0, "01-02", SHA3),
    );
    assert_eq!(
        (status, reply["counts_for_current_judgment"].as_bool()),
        (202, Some(true)),
        "{reply}"
    );
    event(&clock, "unaffected_progress", reply);
    assert_eq!(applied["revision"], 5);
    approve(&env, &clock, &v2);
    assert!(apply(&v1, &clock, &v2).is_none());
    let (status, assigned) = assign_version(&env, 6, "P02-B", SHA2, current);
    assert_eq!(status, 201, "{assigned}");
    assert_eq!(applied["revision"], 5);
    event(
        &clock,
        "delivery_reconciled",
        json!({"revision":6,"digest":v2["digest"],"assignment":assigned}),
    );
    applied = apply(&v2, &clock, &v2).expect("approved v2 applied");
    event(
        &clock,
        "resumed",
        json!({"revision":6,"digest":applied["digest"]}),
    );

    let (status, late) = env.post(
        "dev-a",
        "/v0/agent/reports",
        &report("development", "p02-late-v1", "P02-A", 0, "01-01", SHA1),
    );
    assert_eq!(
        (
            status,
            late["disposition"].as_str(),
            late["counts_for_current_judgment"].as_bool()
        ),
        (202, Some("preserved_late"), Some(false)),
        "{late}"
    );
    event(&clock, "late_v1_excluded", late);
    let (_, verdict) = judge(&env, "p02-late-judgment", "01-01");
    assert_eq!(verdict["outcome"], "not_accepted", "{verdict}");
    event(&clock, "late_v1_judgment", verdict);

    assert_eq!(
        applied["tasks"][0]["verification"],
        "Run baseline and contract-v2"
    );
    let (status, actual) = env.get("alice", "/v0/sprints/POC-01/revisions/6");
    assert_eq!(status, 200);
    assert_eq!(actual["digest"], applied["digest"]);
    full_evidence(&env, SHA2, "p02-current");
    assert_eq!(evidence(&env, "p02-review", "review",
        json!({"sha":SHA2,"reviewer":"p02-reviewer","author":"p02-author","state":"approved","source_ref":"p02/fixture-review"})).0, 201);
    let (status, result) = judge(&env, "p02-current-judgment", "01-01");
    assert_eq!(
        (
            status,
            result["outcome"].as_str(),
            result["head_sha"].as_str()
        ),
        (201, Some("accepted"), Some(SHA2)),
        "{result}"
    );
    event(&clock, "current_v2_judgment", result);
}

/// Exercise the coordinator directly while delivery remains deliberately suppressed.
/// This is the frozen acceptance check, independent of the fixture's simulated worker.
#[test]
fn p02_coordinator_blocks_completion_without_document_application() {
    let Some(env) = start() else { return };
    let clock = MockClock::at_unix_ms(0);
    let s1 = publish(&env, &clock, 5, &source("r1", "contract-v1", "initial"));
    approve(&env, &clock, &s1);
    assert_eq!(assign_version(&env, 5, "P02-A", SHA1, Value::Null).0, 201);
    apply(&s1, &clock, &s1).expect("v1 applied");
    let updated = source("r2", "contract-v2", "initial");
    clock.advance(Duration::from_secs(1));
    let s2 = publish(&env, &clock, 6, &updated);
    event(
        &clock,
        "delivery_dropped",
        json!({"revision":6,"digest":s2["digest"]}),
    );
    clock.advance(Duration::from_secs(5));
    assert_eq!(
        evidence(
            &env,
            "p02-source-change",
            "document_change",
            json!({
                "sprint_id":"POC-01","task_id":"01-01","revision":6,"digest":s2["digest"],
                "source_ref":"p02-fixture","previous_source_digest":s1["sources"][0]["digest"],
                "source_digest":s2["sources"][0]["digest"],"required_check":"contract-v2"
            })
        )
        .0,
        201
    );
    approve(&env, &clock, &s2);
    let (status, _) = assign_version(
        &env,
        6,
        "P02-B",
        SHA2,
        json!({"assignment_id":"P02-A","generation":0}),
    );
    assert_eq!(status, 201);
    // No delivery or worker application occurs. Commit-scoped evidence from
    // other trusted sources can still arrive, so it is not an application receipt.
    full_evidence(&env, SHA2, "p02-premature");
    assert_eq!(evidence(&env, "p02-premature-review", "review",
        json!({"sha":SHA2,"reviewer":"p02-reviewer","author":"p02-author","state":"approved","source_ref":"p02/fixture-review"})).0, 201);
    let (status, result) = judge(&env, "p02-no-application", "01-01");
    event(
        &clock,
        "judgment_without_application",
        json!({"status":status,
        "published":{"revision":6,"digest":s2["digest"]},
        "applied":{"revision":5,"digest":s1["digest"]},"result":result}),
    );
    assert_eq!(
        result["outcome"], "not_accepted",
        "P02: v2 completed without v2 application"
    );
    let mut db = env.db();
    let n: i64 = db.query_one(
        "SELECT count(*) FROM events WHERE report_type='coordinator_verdict' AND report->>'operational_state'='완료'",
        &[],
    ).expect("completion events").get(0);
    assert_eq!(n, 0);
    // Reserve a delivery as a fixture to probe the authenticated checkpoint boundary
    // before any valid supervisor proof. The separate chain test uses real delivery.
    db.execute(
        "INSERT INTO role_deliveries (delivery_id, repo_id, role, request_id, body,
             assignment_id, generation, attempt_id, session_id, logical_name,
             coordinator_record, target_sha, requested_by)
         VALUES ('P02-BOUND','repo-a','development','p02-bound','{}','P02-B',0,
                 'p02-probe','s1','p02',$1,$2,'fixture')",
        &[&json!({"application_document":s2}), &SHA2],
    )
    .expect("reserved delivery fixture");
    let mut corrupted = s2.clone();
    corrupted["title"] = json!("changed despite the same declared digest");
    let cp = checkpoint(
        1,
        0,
        s2["digest"].as_str().unwrap(),
        json!({
            "assignment_id":"P02-B","sprint_revision":6,"target_sha":SHA2,"phase":"takeover",
            "delivery_id":"P02-BOUND","attempt_id":"p02-probe","applied_document":corrupted
        }),
    );
    let (status, refusal) = env.post(
        "sup-dev-a",
        "/v0/repos/repo-a/roles/development/checkpoints",
        &json!({"seq":1,"checkpoint_json":cp}),
    );
    assert_eq!(
        (status, code(&refusal).as_str()),
        (409, "DOCUMENT_NOT_APPLIED"),
        "{refusal}"
    );
    let takeovers: i64 = db
        .query_one("SELECT count(*) FROM role_takeovers", &[])
        .unwrap()
        .get(0);
    assert_eq!(takeovers, 0);
    event(&clock, "altered_document_refused", refusal);
    let (status, assigned) = env.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
            "repo_id":"repo-a","role":"development","assignment_id":"P02-U",
            "generation":0,"sprint_id":"POC-01","sprint_revision":6,"task_id":"01-02",
            "target_sha":SHA3,"expected_current":{"assignment_id":"P02-B","generation":0}
        }),
    );
    assert_eq!(status, 201, "{assigned}");
    for (id, kind, fields) in [
        (
            "u-ci",
            "ci_run",
            json!({"sha":SHA3,"conclusion":"success","source_ref":"p02-u-ci"}),
        ),
        (
            "u-review",
            "review",
            json!({"sha":SHA3,"reviewer":"r","author":"a","state":"approved","source_ref":"p02-u-pr"}),
        ),
        (
            "u-merge",
            "merge",
            json!({"head_sha":SHA3,"merged_sha":MERGE,"source_ref":"p02-u-pr"}),
        ),
        (
            "u-main",
            "main_ci",
            json!({"sha":MERGE,"conclusion":"success","source_ref":"p02-u-main"}),
        ),
        (
            "u-output",
            "output",
            json!({"sha":SHA3,"task_id":"01-02","artifact_id":"01-02-output","ref":"p02-u-output"}),
        ),
        (
            "u-followups",
            "followups",
            json!({"sha":MERGE,"task_id":"01-02","accepted":true,"ref":"p02-u-ledger"}),
        ),
    ] {
        assert_eq!(evidence(&env, id, kind, fields).0, 201);
    }
    let (status, unrelated) = judge(&env, "p02-unaffected-no-report", "01-02");
    assert_eq!(
        (status, unrelated["outcome"].as_str()),
        (201, Some("accepted")),
        "{unrelated}"
    );
    assert!(unrelated["facts"].get("document_applied").is_none());
    let reports: i64 = db.query_one(
        "SELECT count(*) FROM events WHERE report_type IN ('development_progress','guardrail_review')", &[],
    ).expect("agent reports").get(0);
    assert_eq!(reports, 0);
    event(
        &clock,
        "unrelated_completed_without_agent_reports",
        unrelated,
    );
}
