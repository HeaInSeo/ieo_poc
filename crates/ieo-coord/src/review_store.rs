use crate::api::{
    R, is_sha, lock, need_client_scope, ok, only_keys, parse_body, problem, str_field,
};
use crate::auth::{Caller, Kind};
use crate::review_lifecycle::{
    ReviewActivity, ReviewError, ReviewLifecycle, ReviewPhase, ReviewTimeout, ReviewVerdict,
};
use postgres::Transaction;
use serde_json::{Value, json};

fn apply(state: &mut ReviewLifecycle, event: &Value, can_replace: bool) -> Result<(), ReviewError> {
    let sha = event["head_sha"].as_str().unwrap_or_default();
    let round = state.review_round();
    match event["action"].as_str() {
        // Internal observation under both role locks. No client action
        // can set or clear the per-round fence.
        Some("prior_violation") => {
            state.restore_prior_violation();
            Ok(())
        }
        Some("development_changed") if event["pre_submission"] == true => {
            state.retire_preissued();
            Ok(())
        }
        Some("development_changed") if state.note_development_head(event["head_sha"].as_str()) => {
            Ok(())
        }
        Some("open") if state.phase() == ReviewPhase::Development => Ok(()),
        Some("submit") => state.submit(sha, round + 1),
        Some("head_changed") => state.observe_head_change(sha, round + 1),
        Some("invalidate") => state.invalidate_head(sha),
        Some("reassign") => state.reassign_invalidated(sha, round + 1),
        Some("timeout") => state.expire(sha, can_replace),
        Some("replace") => state.replace_expired(sha, round + 1),
        Some("approve") => state.resolve(sha, round, ReviewVerdict::Approve),
        Some("reject") => state.resolve(sha, round, ReviewVerdict::Reject),
        _ => Err(ReviewError::WrongPhase),
    }
}

pub(crate) fn load(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Option<ReviewLifecycle>, crate::api::Resp> {
    let rows = tx.query(
        "SELECT request, response, history_cut IS NULL AND evidence_cut IS NULL FROM review_transitions
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 ORDER BY seq",
        &[&repo, &sprint, &task],
    )?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut state = ReviewLifecycle::default();
    for row in rows {
        let request: Value = row.get(0);
        let response: Value = row.get(1);
        if response["outcome"] == "preserved_late" {
            continue;
        }
        // A head change can invalidate the previous approval even at the limit.
        // A stale verdict is deliberately replayed as a no-op.
        let replay = if row.get::<_, bool>(2)
            && request["action"] == "reassign"
            && response["outcome"] == "recorded"
        {
            state.restore_reassignment(request["head_sha"].as_str().unwrap_or_default())
        } else {
            apply(
                &mut state,
                &request,
                response["replacement_candidate"] == true,
            )
        };
        let valid = match response["outcome"].as_str() {
            Some("recorded") => replay.is_ok(),
            Some("blocked") => matches!(
                replay,
                Err(ReviewError::ReviewLimit | ReviewError::InvalidGeneration)
            ),
            _ => false,
        };
        if !valid
            || response["phase"] != format!("{:?}", state.phase())
            || response["approved_head"] != json!(state.approved_head())
            || response["unauthorized_head_change"] != state.unauthorized_head_change()
        {
            return Err(problem(
                500,
                "REVIEW_LEDGER_INCONSISTENT",
                "stored transition could not be replayed",
            ));
        }
    }
    Ok(Some(state))
}

// A task has one PR. The first explicit ref bound to that PR remains
// its observation scope across assignment generations. Never derive write
// permission from the pin: the current developer still needs an explicit ref.
pub(crate) fn bound_branch(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Option<String>, crate::api::Resp> {
    Ok(tx
        .query_opt(
            "SELECT subject->>'branch_ref' FROM history WHERE action='review.branch_bound'
          AND subject->>'repo_id'=$1 AND subject->>'sprint_id'=$2 AND subject->>'task_id'=$3
          ORDER BY seq LIMIT 1",
            &[&repo, &sprint, &task],
        )?
        .map(|r| r.get(0)))
}

fn bind_branch(
    tx: &mut Transaction,
    issuer: &str,
    repo: &str,
    sprint: &str,
    task: &str,
    pr: i64,
) -> Result<(), crate::api::Resp> {
    if bound_branch(tx, repo, sprint, task)?.is_none()
        && let Some(dev) = crate::api::development_head(tx, repo, sprint, task)?
        && let Some(branch) = dev.get::<_, Option<&str>>(4)
    {
        let cut: i64 = tx
            .query_one(
                "SELECT coalesce(max(seq),0) FROM evidence WHERE repo_id=$1 AND kind='branch_head'",
                &[&repo],
            )?
            .get(0);
        crate::api::history(
            tx,
            issuer,
            "review.branch_bound",
            &json!({
                "repo_id":repo,"sprint_id":sprint,"task_id":task,"pull_request":pr,
                "branch_ref":branch,"evidence_cut":cut,"assignment_id":dev.get::<_,&str>(1),"generation":dev.get::<_,i64>(2)
            }),
        )?;
        // The collector may have observed a departure and a return
        // before this task first identified the PR branch.
        tx.query_one(
            "SELECT restore_review_observations($1,$2,$3)",
            &[&repo, &sprint, &task],
        )?;
    }
    Ok(())
}

/// Journal the first observed departure in the transaction recording
/// issuance, branch evidence, a confirmed push or merge observation. Both role
/// locks are held. A return to the old SHA cannot undo the observation.
pub(crate) fn observe_development(
    tx: &mut Transaction,
    issuer: &str,
    assignment: &Value,
    head: Option<&str>,
    source: &str,
    observed_ref: Option<&str>,
) -> Result<(), crate::api::Resp> {
    let repo = str_field(assignment, "repo_id", 256)?;
    let sprint = str_field(assignment, "sprint_id", 256)?;
    let task = str_field(assignment, "task_id", 32)?;
    if source == "assignment"
        && let Some(pr) = pull_request(tx, repo, sprint, task)?
    {
        bind_branch(tx, issuer, repo, sprint, task, pr)?;
    }
    // Load after binding: replay may just have appended a departure.
    let review = load(tx, repo, sprint, task)?;
    // An invalidated review may already have an unsubmitted successor.
    // Keep its generation separate from the prior review's departure.
    // A ref-only recheck can recover until this successor has reported.
    let waiting = review.as_ref().is_some_and(ReviewLifecycle::invalidated);
    let ordinary = review
        .as_ref()
        .is_none_or(ReviewLifecycle::developer_push_allowed);
    // During a pending review, a newly issued successor can already
    // report. Fence that unsubmitted generation on its own timeline,
    // whether the next request is invalidate or head_changed. The
    // submitted owner is handled by the review state below.
    let pending = review.as_ref().is_some_and(|r| {
        matches!(
            r.phase(),
            ReviewPhase::Pending | ReviewPhase::Approved | ReviewPhase::TimedOut
        )
    });
    if (ordinary || waiting || pending)
        && let Some(guard) = tx.query_opt(
            "SELECT a.assignment_id,a.generation,a.target_sha
             FROM assignment_heads h JOIN assignments a USING(repo_id,role,assignment_id,generation)
             WHERE h.repo_id=$1 AND h.role='guardrail' AND a.sprint_id=$2 AND a.task_id=$3
               AND a.target_sha IS DISTINCT FROM $4
               AND NOT review_guard_retired(h.repo_id,h.assignment_id,h.generation)
               AND ($6 OR NOT EXISTS (
                   SELECT FROM review_transitions t WHERE t.repo_id=h.repo_id
                     AND t.request->>'assignment_id'=h.assignment_id
                     AND t.request->>'generation'=h.generation::text
                     AND t.request->>'action' IN ('submit','head_changed','reassign','replace')
                     AND t.response->>'outcome'='recorded'))
               AND ($5 OR review_first_vote(h.repo_id,h.assignment_id,h.generation) IS NOT NULL)",
            &[
                &repo,
                &sprint,
                &task,
                &head,
                &(ordinary || source == "assignment"),
                &!pending,
            ],
        )?
    {
        // Preserve the exact generation, without spending a review or
        // deleting the CAS pointer needed to issue its successor.
        crate::api::history(
            tx,
            issuer,
            "review.guardrail_retired",
            &json!({
                "repo_id":repo,"sprint_id":sprint,"task_id":task,"source":source,
                "assignment_id":guard.get::<_,&str>(0),"generation":guard.get::<_,i64>(1),
                "target_sha":guard.get::<_,&str>(2),"observed_sha":head
            }),
        )?;
    }
    // Another task can confirm a push on this ref before this task
    // submits its first PR. Anchor it at sequence zero, so a new
    // reviewer also has to reconcile the observed SHA before submit.
    if review.is_none() && !source.starts_with("push:") {
        return Ok(());
    }
    let mut state = review.unwrap_or_default();
    // A preissued reviewer is fenced above by its own target. There
    // is no submitted candidate yet against which to compare a ref.
    // Keep the observation without suppressing newer reports on the
    // same SHA. Replay still understands previously journaled departures.
    let first = state.phase() != ReviewPhase::Development && state.note_development_head(head);
    // The first departure permanently fences the old review. Subsequent
    // push observations update which candidate is eligible, without
    // replaying the departure or changing the violation flag.
    // Even a refused push that saw the unchanged, rejected candidate
    // supplies positive remote evidence. It is not itself a departure.
    if !first && !source.starts_with("push:") {
        return Ok(());
    }
    let mut request = json!({
        "action":"development_changed", "head_sha":head, "source":source,
        "pull_request":pull_request(tx,repo,sprint,task)?,
        "assignment_id":assignment["assignment_id"], "generation":assignment["generation"]
    });
    // The branch evidence that arrived before a failed merge cannot
    // prove a later return. Pin the observed ref and the high-water
    // mark under the same evidence lock. Ingest appends its row next.
    if let Some(branch) = observed_ref {
        let seq: i64 = tx
            .query_one(
                "SELECT coalesce(max(seq),0) FROM evidence WHERE repo_id=$1
                 AND kind='branch_head' AND body->>'ref'=$2",
                &[&repo, &branch],
            )?
            .get(0);
        request["branch_ref"] = json!(branch);
        request["prior_branch_seq"] = json!(seq);
        request["before_binding"] = json!(bound_branch(tx, repo, sprint, task)?.is_none());
    }
    if !first {
        // Use the existing history key also when no departure has yet
        // occurred. In that case the latest PR transition is the anchor.
        let anchor: i64 = tx.query_one(
            "SELECT coalesce(max(seq),0) FROM review_transitions WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3",
            &[&repo,&sprint,&task])?.get(0);
        request["departure_seq"] = json!(anchor);
        request["repo_id"] = json!(repo);
        request["sprint_id"] = json!(sprint);
        request["task_id"] = json!(task);
        // One observation per effective change, even on repeated recovery.
        let prior = push_observation(tx, repo, sprint, task, anchor)?;
        if prior.is_none_or(|v| {
            v["source"] != request["source"]
                || v["head_sha"] != request["head_sha"]
                || v["prior_branch_seq"] != request["prior_branch_seq"]
                || v["branch_ref"] != request["branch_ref"]
        }) {
            crate::api::history(tx, issuer, "review.push_observed", &request)?;
        }
        return Ok(());
    }
    let response = json!({"outcome":"recorded", "phase":format!("{:?}",state.phase()),
        "unauthorized_head_change":state.unauthorized_head_change(), "approved_head":null});
    tx.execute(
        "INSERT INTO review_transitions (repo_id,sprint_id,task_id,event_id,principal,request,response)
         VALUES ($1,$2,$3,'observed-' || gen_random_uuid()::text,$4,$5,$6)",
        &[&repo,&sprint,&task,&issuer,&request,&response],
    )?;
    Ok(())
}

// Before a PR is bound, follow the last explicit ref at reviewer
// issuance plus any named while that reviewer held the slot. A missing
// ref is not a release. A fresh reviewer on a different explicit ref
// must not inherit observations of unrelated, older branches.
fn unbound_refs(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Vec<String>, crate::api::Resp> {
    Ok(tx
        .query(
            "WITH issued AS (
            SELECT h.seq,a.role,a.request->>'branch_ref' AS branch
            FROM history h JOIN assignments a
              ON h.subject->>'assignment_id'=a.assignment_id
              AND h.subject->>'generation'=a.generation::text
            WHERE h.action='assignment.issued' AND a.repo_id=$1 AND a.sprint_id=$2 AND a.task_id=$3
         ), refs AS (
            SELECT seq,branch FROM issued WHERE role='development' AND branch IS NOT NULL
         )
         SELECT branch FROM refs WHERE seq>=coalesce((
            SELECT max(seq) FROM refs WHERE seq<coalesce((
                SELECT max(seq) FROM issued WHERE role='guardrail'
            ),9223372036854775807)
         ),0) ORDER BY seq DESC",
            &[&repo, &sprint, &task],
        )?
        .iter()
        .map(|r| r.get(0))
        .collect())
}

fn pr_ref(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Option<String>, crate::api::Resp> {
    Ok(tx
        .query_one("SELECT review_pr_ref($1,$2,$3)", &[&repo, &sprint, &task])?
        .get(0))
}

// A branch can be named by more than one task, or omitted by a later
// generation. Until the first PR binding, keep watching the refs of the
// preissued reviewer. A PR number is an independent match even if another
// task supplies a different ref. Only a completed handoff detaches a task.
fn related_reviews(
    tx: &mut Transaction,
    repo: &str,
    branch: &str,
    pr: Option<i64>,
) -> Result<Vec<Value>, crate::api::Resp> {
    let rows = tx.query(
        "SELECT DISTINCT a.sprint_id,a.task_id FROM assignments a
         WHERE a.repo_id=$1 AND a.role='development'
           AND (a.request->>'branch_ref'=$2 OR a.request->>'branch_ref' IS NULL OR EXISTS (
                SELECT FROM review_transitions t WHERE t.repo_id=a.repo_id
                AND t.sprint_id=a.sprint_id AND t.task_id=a.task_id
                AND t.request->>'pull_request'=$3::bigint::text))
           AND (EXISTS (SELECT FROM review_transitions t WHERE t.repo_id=a.repo_id
                AND t.sprint_id=a.sprint_id AND t.task_id=a.task_id)
             OR EXISTS (SELECT FROM assignment_heads h JOIN assignments g
                 USING(repo_id,role,assignment_id,generation)
                 WHERE h.repo_id=a.repo_id AND h.role='guardrail'
                   AND g.sprint_id=a.sprint_id AND g.task_id=a.task_id))
         ORDER BY a.sprint_id,a.task_id",
        &[&repo, &branch, &pr],
    )?;
    let mut related = vec![];
    for row in rows {
        let (sprint, task): (&str, &str) = (row.get(0), row.get(1));
        let same_pr = pr.is_some() && pull_request(tx, repo, sprint, task)? == pr;
        if !same_pr {
            let matched = match bound_branch(tx, repo, sprint, task)? {
                Some(bound) => bound == branch,
                None => {
                    let refs = unbound_refs(tx, repo, sprint, task)?;
                    refs.iter().any(|r| r == branch)
                        || pr_ref(tx, repo, sprint, task)?.as_deref() == Some(branch)
                }
            };
            if !matched {
                continue;
            }
        }
        if let Some(dev) = crate::api::development_head(tx, repo, sprint, task)?
            && !handed_off_acceptance(tx, repo, sprint, task, dev.get(0))?
        {
            related.push(json!({"repo_id":repo,"sprint_id":sprint,"task_id":task,
                "assignment_id":dev.get::<_,&str>(1),"generation":dev.get::<_,i64>(2)}));
        }
    }
    Ok(related)
}

pub(crate) fn observe_branch(
    tx: &mut Transaction,
    issuer: &str,
    repo: &str,
    evidence: &Value,
) -> Result<(), crate::api::Resp> {
    let branch = str_field(evidence, "ref", 256)?;
    let sha = str_field(evidence, "sha", 64)?;
    let id = str_field(evidence, "evidence_id", 256)?;
    for assignment in related_reviews(tx, repo, branch, None)? {
        observe_development(
            tx,
            issuer,
            &assignment,
            Some(sha),
            &format!("branch_head:{id}"),
            Some(branch),
        )?;
    }
    Ok(())
}

// Called under the same role and evidence locks both when reserving a
// write and immediately before GitHub I/O. A second task cannot grant
// itself an exception by opening the same PR or reusing the topic ref.
pub(crate) fn other_review_blocks_write(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    pr: i64,
    branch: &str,
) -> Result<bool, crate::api::Resp> {
    for related in related_reviews(tx, repo, &format!("refs/heads/{branch}"), Some(pr))? {
        let s = str_field(&related, "sprint_id", 256)?;
        let t = str_field(&related, "task_id", 32)?;
        if (s, t) != (sprint, task)
            && load(tx, repo, s, t)?.is_some_and(|state| !state.developer_push_allowed())
        {
            return Ok(true);
        }
    }
    Ok(false)
}

// Direct writes and reconciliation have the same observation scope as
// branch evidence. Keep the original intent's ref, including on refusal.
pub(crate) fn observe_remote(
    tx: &mut Transaction,
    issuer: &str,
    intent: &Value,
    head: Option<&str>,
    source: &str,
) -> Result<(), crate::api::Resp> {
    let candidate = &intent["candidate"];
    let repo = str_field(candidate, "repo_id", 256)?;
    let branch = format!("refs/heads/{}", str_field(intent, "branch", 256)?);
    // Record the actual ref read even when the next task has no PR
    // or reviewer yet. Assignment changes cannot overwrite this fact.
    let cut: i64 = tx
        .query_one(
            "SELECT coalesce(max(seq),0) FROM evidence
        WHERE repo_id=$1 AND kind='branch_head' AND body->>'ref'=$2",
            &[&repo, &branch],
        )?
        .get(0);
    let observed = json!({"repo_id":repo,"branch_ref":branch,"head_sha":head,
        "prior_branch_seq":cut,"source":source});
    // Snapshot discovery before appending the shared read. A refused
    // push or merge can be the first evidence identifying an open PR's
    // ref, even when no per-task push receipt will be recorded.
    let pr = candidate["pull_request"].as_i64();
    let related = related_reviews(tx, repo, &branch, pr)?;
    let mut discovered = Vec::new();
    for assignment in &related {
        let sprint = str_field(assignment, "sprint_id", 256)?;
        let task = str_field(assignment, "task_id", 32)?;
        if pr.is_some()
            && pull_request(tx, repo, sprint, task)? == pr
            && bound_branch(tx, repo, sprint, task)?.is_none()
            && pr_ref(tx, repo, sprint, task)?.as_deref() != Some(&branch)
        {
            discovered.push((sprint, task));
        }
    }
    // The identical value may straddle a Guardrail issuance or review
    // start on a task whose ref is not yet known. Preserve the read,
    // while the scoped departure and write remain idempotent.
    crate::api::history(tx, issuer, "review.remote_head", &observed)?;
    observe_development(tx, issuer, candidate, head, source, Some(&branch))?;
    for other in &related {
        if other["sprint_id"] != candidate["sprint_id"] || other["task_id"] != candidate["task_id"]
        {
            observe_development(tx, issuer, other, head, source, Some(&branch))?;
        }
    }
    // Include earlier departures before any pending report can be used.
    for (sprint, task) in discovered {
        tx.query_one(
            "SELECT restore_review_observations($1,$2,$3)",
            &[&repo, &sprint, &task],
        )?;
    }
    Ok(())
}

fn handed_off_acceptance(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    sha: &str,
) -> Result<bool, crate::api::Resp> {
    Ok(tx.query_one(
        "SELECT EXISTS (SELECT FROM review_handoff_cut($1,$2,$3,$4))
          AND coalesce((SELECT response->>'approved_head'=$4 FROM review_transitions
              WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 AND response->>'outcome'<>'preserved_late'
              ORDER BY seq DESC LIMIT 1),false)",
        &[&repo,&sprint,&task,&sha])?.get(0))
}

fn push_observation(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    since: i64,
) -> Result<Option<Value>, crate::api::Resp> {
    Ok(tx
        .query_opt(
            "SELECT subject FROM history WHERE action='review.push_observed'
        AND subject->>'repo_id'=$1 AND subject->>'sprint_id'=$2 AND subject->>'task_id'=$3
        AND (subject->>'departure_seq')::bigint >= $4 ORDER BY seq DESC LIMIT 1",
            &[&repo, &sprint, &task, &since],
        )?
        .map(|r| r.get(0)))
}

/// Invalidation is a release, not a new observation. Re-read the bound
/// branch at both issuance and review start. The two can be separated by
/// another ingest or a restart. Both role locks and the evidence lock are held.
fn check_observed_candidate(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    head: &str,
) -> Result<(), crate::api::Resp> {
    let Some(dev) = crate::api::development_head(tx, repo, sprint, task)? else {
        return Ok(());
    };
    let branch = dev.get::<_, Option<&str>>(4);
    // A local development issuance may retire the review, but cannot
    // overwrite a remote observation. Compare the latest external transition
    // with any push read anchored at or after it, then with the ref log.
    let remote = tx.query_opt(
        "SELECT request,seq FROM review_transitions WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3
         AND response->>'outcome'='recorded' AND request->>'action'='development_changed'
         AND request ? 'prior_branch_seq' ORDER BY seq DESC LIMIT 1", &[&repo,&sprint,&task])?;
    let since = remote.as_ref().map_or(0, |r| r.get(1));
    let departure =
        push_observation(tx, repo, sprint, task, since)?.or_else(|| remote.map(|r| r.get(0)));
    let binding = bound_branch(tx, repo, sprint, task)?;
    // A current binding or explicit developer ref is authoritative.
    // For an unlabelled PR, a confirmed writer identifies the actual
    // branch before any fallback to a pre-open assignment. This does
    // not narrow the set watched for departures during a guard's term.
    let inferred = if binding.is_none() && branch.is_none() {
        match pr_ref(tx, repo, sprint, task)? {
            Some(reference) => Some(reference),
            None => unbound_refs(tx, repo, sprint, task)?.into_iter().next(),
        }
    } else {
        None
    };
    let pinned = departure.as_ref().and_then(|d| d["branch_ref"].as_str());
    let Some(reference) = binding
        .as_deref()
        .or(branch)
        .or(inferred.as_deref())
        .or(pinned)
    else {
        return Ok(());
    };
    let same_scope = pinned.is_none_or(|p| p == reference);
    // Opening an unlabelled PR advances the transition number but
    // does not bind a ref. Compare the actual journal positions.
    let before_binding = if let Some(known) = departure
        .as_ref()
        .and_then(|d| d["before_binding"].as_bool())
    {
        known
    } else if binding.is_some() && !same_scope {
        departure.as_ref().is_some_and(|d| {
            d["source"]
                .as_str()
                .is_some_and(|s| s.starts_with("branch_head:"))
        }) || tx
            .query_one(
                "SELECT coalesce((SELECT p.seq<b.seq FROM history p CROSS JOIN LATERAL (
                SELECT seq FROM history WHERE action='review.branch_bound'
                  AND subject->>'repo_id'=$1 AND subject->>'sprint_id'=$2
                  AND subject->>'task_id'=$3 ORDER BY seq LIMIT 1
             ) b WHERE p.action='review.push_observed' AND p.subject->>'repo_id'=$1
               AND p.subject->>'sprint_id'=$2 AND p.subject->>'task_id'=$3
               AND (p.subject->>'departure_seq')::bigint >= $4 ORDER BY p.seq DESC LIMIT 1),false)",
                &[&repo, &sprint, &task, &since],
            )?
            .get::<_, bool>(0)
    } else {
        false
    };
    let conflicting_ref = branch.is_some_and(|b| b != reference)
        || (binding.is_some() && !same_scope && !before_binding);
    let shared = tx
        .query_opt(
            "SELECT review_remote_observation(h) FROM history h WHERE action='review.remote_head'
        AND subject->>'repo_id'=$1 AND subject->>'branch_ref'=$2 ORDER BY seq DESC LIMIT 1",
            &[&repo, &reference],
        )?
        .map(|r| r.get::<_, Value>(0));
    let departure = shared
        .as_ref()
        .or_else(|| departure.as_ref().filter(|_| same_scope));
    let observed = tx.query_opt(
        "SELECT seq,sha FROM evidence WHERE repo_id=$1 AND kind='branch_head'
         AND body->>'ref'=$2 ORDER BY seq DESC LIMIT 1",
        &[&repo, &reference],
    )?;
    let current = if let Some(d) = departure
        && let Some(prior) = d["prior_branch_seq"].as_i64()
        && observed
            .as_ref()
            .is_none_or(|r| r.get::<_, i64>(0) <= prior)
    {
        d["head_sha"].as_str() == Some(head)
    } else {
        observed.is_none_or(|r| r.get::<_, &str>(1) == head)
    };
    if !current || conflicting_ref {
        return Err(crate::api::one(
            409,
            "REVIEW_HEAD_MISMATCH",
            "target_sha",
            "the candidate does not match the bound branch",
            "confirm the candidate on the bound branch before starting a new review",
        ));
    }
    Ok(())
}

pub(crate) fn record(tx: &mut Transaction, who: &Caller, body: &[u8]) -> R {
    record_inner(tx, who, parse_body(body)?, false)
}

/// Diagnostic claims only. A takeover and first action have to belong to the
/// same attempt. Neither changes the deadline or grants approval. A refused
/// delivery never started a new attempt. Reconnect resumes the takeover's
/// actual session, which can differ from the delivery's fallback session.
/// Unresolved sends still fence expiry. Actual takeovers are ordered by the
/// supervisor's checkpoint sequence. The last admitted send may not have
/// a takeover yet: do not credit it with an earlier attempt's work. For
/// pre-admission records, retain request order only for that missing claim.
fn review_activity(
    tx: &mut Transaction,
    repo: &str,
    assignment: &str,
    generation: i64,
    head: &str,
) -> Result<ReviewActivity, crate::api::Resp> {
    let observed = tx.query_opt(
        "WITH attempts AS (
         SELECT t.seq AS takeover_seq, a.attempt_id IS NOT NULL AS acted,
                row_number() OVER (ORDER BY h.seq DESC NULLS LAST, d.seq DESC) AS admission_rank
         FROM role_deliveries d
         LEFT JOIN history h ON h.action='guardrail.budget_admitted'
           AND h.subject->>'delivery_id'=d.delivery_id
         LEFT JOIN role_takeovers t ON t.delivery_id=d.delivery_id
           AND t.repo_id=d.repo_id AND t.role=d.role
           AND t.assignment_id=d.assignment_id AND t.generation=d.generation
         LEFT JOIN role_first_actions a ON a.repo_id=t.repo_id AND a.role=t.role
           AND a.assignment_id=t.assignment_id AND a.generation=t.generation
           AND a.session_id=t.session_id AND a.attempt_id=d.attempt_id AND a.current_assignment
         WHERE d.repo_id=$1 AND d.role='guardrail' AND d.assignment_id=$2
           AND d.generation=$3 AND d.target_sha=$4
           AND coalesce((SELECT outcome FROM role_delivery_results r WHERE r.delivery_id=d.delivery_id
                         ORDER BY n DESC LIMIT 1), 'unknown') IN ('accepted', 'unknown')
         )
         SELECT takeover_seq IS NOT NULL, acted FROM attempts
         ORDER BY (admission_rank=1 AND takeover_seq IS NULL) DESC,
                  takeover_seq DESC NULLS LAST LIMIT 1",
        &[&repo, &assignment, &generation, &head],
    )?;
    Ok(match observed {
        Some(row) if row.get::<_, bool>(1) => ReviewActivity::InProgress,
        Some(row) if row.get::<_, bool>(0) => ReviewActivity::Claimed,
        _ => ReviewActivity::Unclaimed,
    })
}

/// A late report names a delivery and an attempt in its immutable evidence.
/// Preserve the reference only if the coordinator and supervisor already knew
/// that exact run. This is attribution of a claim, never an approval.
fn late_attempt(
    tx: &mut Transaction,
    repo: &str,
    event: &str,
    revision: i64,
) -> Result<Value, crate::api::Resp> {
    let row = tx.query_opt(
        "SELECT d.delivery_id, d.attempt_id, d.request_id, t.session_id
         FROM events e
         JOIN role_deliveries d ON d.repo_id=e.scope_repo AND d.role=e.scope_role
           AND d.assignment_id=e.assignment_id AND d.generation=e.generation
           AND d.target_sha=e.attributed_sha
         JOIN role_takeovers t ON t.delivery_id=d.delivery_id AND t.repo_id=d.repo_id
           AND t.role=d.role AND t.assignment_id=d.assignment_id AND t.generation=d.generation
         WHERE e.scope_repo=$1 AND e.scope_role='guardrail' AND e.event_id=$2 AND e.event_revision=$3
           -- The takeover already requires a delivery. Compare its append
           -- with the claim's append under the same role lock. now() on
           -- either row predates lock acquisition. Missing or ambiguous
           -- journal identity is not proof of an earlier takeover.
           AND (SELECT min(h.seq) FROM history h WHERE h.action='checkpoint.report'
                 AND h.at=t.received_at AND h.subject->>'repo_id'=t.repo_id
                 AND h.subject->>'role'=t.role AND h.subject->>'seq'=t.seq::text
                 AND h.subject->>'checkpoint_sha256'=t.checkpoint_sha256
                 AND h.subject->>'phase'='takeover' HAVING count(*)=1)
             < (SELECT min(h.seq) FROM history h WHERE h.action='claim.stored'
                 AND h.at=e.stored_at AND coalesce(h.subject->>'repo_id',e.scope_repo)=e.scope_repo
                 AND coalesce(h.subject->>'role',e.scope_role)=e.scope_role
                 AND h.subject->>'assignment_id'=e.assignment_id
                 AND h.subject->>'generation'=e.generation::text
                 AND h.subject->>'event_id'=e.event_id
                 AND h.subject->>'event_revision'=e.event_revision::text HAVING count(*)=1)
           AND (SELECT outcome FROM role_delivery_results WHERE delivery_id=d.delivery_id
                  ORDER BY n DESC LIMIT 1)='accepted'
           AND ARRAY(SELECT ref FROM jsonb_array_elements_text(e.report->'evidence') ref
                     WHERE starts_with(ref,'ieo-delivery:'))=ARRAY['ieo-delivery:'||d.delivery_id]
           AND ARRAY(SELECT ref FROM jsonb_array_elements_text(e.report->'evidence') ref
                     WHERE starts_with(ref,'ieo-attempt:'))=ARRAY['ieo-attempt:'||d.attempt_id]",
        &[&repo, &event, &revision],
    )?;
    Ok(match row {
        Some(r) => json!({"status":"matched_claim","delivery_id":r.get::<_,&str>(0),
             "attempt_id":r.get::<_,&str>(1),"request_id":r.get::<_,&str>(2),"session_id":r.get::<_,&str>(3)}),
        None => json!({"status":"unknown"}),
    })
}

/// Within one authority, first resolve revisions of each event. Only then
/// compare independent events by durable append order. An old revision that
/// arrived late cannot supersede its own correction.
fn latest_claim(
    tx: &mut Transaction,
    repo: &str,
    assignment: &str,
    generation: i64,
    head: &str,
    event: Option<&str>,
) -> Result<Option<postgres::Row>, crate::api::Resp> {
    Ok(tx.query_opt(
        "SELECT attributed_sha, report->'body'->>'verdict', event_id, event_revision, sprint_seq
         FROM (
           SELECT DISTINCT ON (event_id) event_id, event_revision, attributed_sha,
                  report_type, report, disposition, sprint_seq
           FROM events WHERE scope_repo=$1 AND scope_role='guardrail'
             AND assignment_id=$2 AND generation=$3 AND attributed_sha=$4
             AND ($5::text IS NULL OR event_id=$5)
             AND ($5::text IS NOT NULL OR disposition='current')
           ORDER BY event_id, event_revision DESC
         ) latest
         WHERE report_type='guardrail_review'
         ORDER BY sprint_seq DESC LIMIT 1",
        &[&repo, &assignment, &generation, &head, &event],
    )?)
}

fn guard_retired(
    tx: &mut Transaction,
    repo: &str,
    id: &str,
    generation: i64,
) -> Result<bool, crate::api::Resp> {
    Ok(tx
        .query_one(
            "SELECT review_guard_retired($1,$2,$3)",
            &[&repo, &id, &generation],
        )?
        .get(0))
}

/// Store every report of a preissued successor in the same revision
/// order. A task-level departure fences the *submitted* generation, not
/// a later one. This does not authorize judgment or reproduction: those
/// still wait for the new submission to clear the round fence.
pub(crate) fn claim_retired(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    id: &str,
    generation: i64,
) -> Result<bool, crate::api::Resp> {
    if guard_retired(tx, repo, id, generation)? {
        return Ok(true);
    }
    Ok(tx
        .query_one(
            "SELECT review_head_departed($1,$2,$3)",
            &[&repo, &sprint, &task],
        )?
        .get::<_, bool>(0)
        && active_assignment(tx, repo, sprint, task)?
            .is_some_and(|(a, g)| a == id && g == generation))
}

/// Judgment and merge must use the same current Guardrail claim. Historical
/// claims may still substantiate a late transition but never grant authority.
pub(crate) fn current_claim(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Option<postgres::Row>, crate::api::Resp> {
    let Some(row) = tx.query_opt(
        "SELECT a.assignment_id, a.generation, a.target_sha
         FROM assignment_heads h JOIN assignments a USING(repo_id,role,assignment_id,generation)
         WHERE h.repo_id=$1 AND h.role='guardrail' AND a.sprint_id=$2 AND a.task_id=$3
           AND NOT review_head_departed(a.repo_id,a.sprint_id,a.task_id)",
        &[&repo, &sprint, &task],
    )?
    else {
        return Ok(None);
    };
    latest_claim(tx, repo, row.get(0), row.get(1), row.get(2), None)
}

// Both the timeout and the later reservation hold the repository's role
// scope locks. Another task can spend this PR's allowance between them.
fn replacement_used(tx: &mut Transaction, repo: &str, pr: i64) -> Result<bool, crate::api::Resp> {
    Ok(tx
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM review_transitions WHERE repo_id=$1
           AND request->>'pull_request'=$2::bigint::text AND request->>'action'='replace')",
            &[&repo, &pr],
        )?
        .get(0))
}

fn record_inner(tx: &mut Transaction, who: &Caller, request: Value, issuing_assignment: bool) -> R {
    need_client_scope(who, "coordinator:assign", false)?;
    if who.kind != Kind::Service {
        return Err(problem(
            403,
            "SCOPE_DENIED",
            "review transitions require a service principal",
        ));
    }
    only_keys(
        &request,
        &[
            "event_id",
            "repo_id",
            "sprint_id",
            "task_id",
            "head_sha",
            "pull_request",
            "assignment_id",
            "generation",
            "action",
            "report_id",
            "report_revision",
        ],
    )?;
    let repo = str_field(&request, "repo_id", 256)?;
    if !who.in_repo(repo) {
        return Err(problem(
            403,
            "REPO_SCOPE_DENIED",
            "repo not in credential scope",
        ));
    }
    let sprint = str_field(&request, "sprint_id", 256)?;
    let task = str_field(&request, "task_id", 32)?;
    let event_id = str_field(&request, "event_id", 128)?;
    let head = str_field(&request, "head_sha", 64)?;
    let pull_request = request["pull_request"]
        .as_i64()
        .filter(|n| *n > 0)
        .ok_or_else(|| {
            problem(
                400,
                "SCHEMA_VIOLATION",
                "a positive pull_request number is required",
            )
        })?;
    let assignment = str_field(&request, "assignment_id", 128)?;
    let action = str_field(&request, "action", 24)?;
    let generation = request["generation"].as_i64().filter(|n| *n >= 0);
    let Some(generation) = generation.filter(|_| is_sha(head)) else {
        return Err(problem(
            400,
            "SCHEMA_VIOLATION",
            "expected a valid head SHA and generation",
        ));
    };
    if !matches!(
        action,
        "open"
            | "submit"
            | "head_changed"
            | "invalidate"
            | "reassign"
            | "timeout"
            | "replace"
            | "approve"
            | "reject"
    ) {
        return Err(problem(400, "SCHEMA_VIOLATION", "unknown review action"));
    }
    if action == "replace" && !issuing_assignment {
        return Err(problem(
            409,
            "REVIEW_REPLACEMENT_REQUIRES_ASSIGNMENT",
            "issue the replacement through the assignment endpoint",
        ));
    }
    lock(tx, &format!("scope:{repo}:development"))?;
    lock(tx, &format!("scope:{repo}:guardrail"))?;
    if action == "timeout" {
        // Keep the activity sample and the pending check on the same set of
        // Guardrail requests/results, including a concurrently resolved no-call.
        // Take the record_request/record_result lock before the assignment row.
        lock(tx, &format!("delivery:{repo}:guardrail"))?;
    }
    if matches!(action, "timeout" | "invalidate") {
        // Use the same row-before-evidence order as the final delivery fence.
        tx.query_opt(
            "SELECT 1 FROM assignment_heads WHERE repo_id=$1 AND role='guardrail' FOR UPDATE",
            &[&repo],
        )?;
    }
    lock(tx, &format!("delivery-evidence:{repo}"))?;
    if let Some(row) = tx.query_opt(
        "SELECT request, response, principal FROM review_transitions
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 AND event_id=$4",
        &[&repo, &sprint, &task, &event_id],
    )? {
        if row.get::<_, Value>(0) == request && row.get::<_, &str>(2) == who.name {
            return ok(200, row.get(1));
        }
        return Err(problem(
            409,
            "EVENT_CONTENT_CONFLICT",
            "review event already recorded",
        ));
    }
    if let Some(row) = tx.query_opt(
        "SELECT (request->>'pull_request')::bigint FROM review_transitions
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 ORDER BY seq LIMIT 1",
        &[&repo, &sprint, &task],
    )? && row.get::<_, Option<i64>>(0) != Some(pull_request)
    {
        return Err(problem(
            409,
            "REVIEW_PR_MISMATCH",
            "the task is already bound to another pull request",
        ));
    }
    if matches!(action, "submit" | "head_changed" | "reassign")
        && crate::github_write::has_unresolved(tx, repo, pull_request)?
    {
        return Err(problem(
            409,
            "GITHUB_WRITE_UNRESOLVED",
            "reconcile the prior GitHub write",
        ));
    }
    if action == "open" && pull_request_recorded(tx, repo, sprint, task)? {
        return Err(problem(
            409,
            "REVIEW_ALREADY_OPEN",
            "the pull request is already bound",
        ));
    }
    let Some(row) = tx.query_opt(
        "SELECT EXISTS (SELECT 1 FROM assignment_heads h
          WHERE h.repo_id=a.repo_id AND h.role=a.role AND h.assignment_id=a.assignment_id
            AND h.generation=a.generation)
         FROM assignments a WHERE a.repo_id=$1 AND a.role=CASE WHEN $7='open' THEN 'development' ELSE 'guardrail' END AND a.sprint_id=$2
          AND a.task_id=$3 AND a.assignment_id=$4 AND a.generation=$5
          AND (a.target_sha=$6 OR $7='invalidate')",
        &[
            &repo,
            &sprint,
            &task,
            &assignment,
            &generation,
            &head,
            &action,
        ],
    )?
    else {
        return Err(problem(
            409,
            "REVIEW_ASSIGNMENT_MISMATCH",
            "review assignment does not match candidate",
        ));
    };
    let current: bool = row.get(0);
    let verdict = matches!(action, "approve" | "reject");
    let mut report_ref = None;
    if verdict {
        let report = str_field(&request, "report_id", 128)?;
        let revision = request["report_revision"]
            .as_i64()
            .filter(|r| *r > 0)
            .ok_or_else(|| {
                problem(
                    400,
                    "SCHEMA_VIOLATION",
                    "a positive report_revision is required",
                )
            })?;
        report_ref = Some((report, revision));
        let matched = latest_claim(tx, repo, assignment, generation, head, Some(report))?
            .is_some_and(|row| row.get::<_, &str>(1) == action && row.get::<_, i64>(3) == revision);
        if !matched {
            return Err(problem(
                409,
                "REVIEW_REPORT_MISMATCH",
                "review verdict needs a matching claimed report",
            ));
        }
    } else {
        if !current && action != "invalidate" {
            return Err(problem(
                409,
                "REVIEW_ASSIGNMENT_MISMATCH",
                "review assignment is stale",
            ));
        }
        let development_matches: bool = tx
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM assignment_heads h JOIN assignments a
             ON a.assignment_id=h.assignment_id AND a.generation=h.generation
             WHERE h.repo_id=$1 AND h.role='development' AND a.sprint_id=$2
               AND a.task_id=$3 AND a.target_sha=$4)",
                &[&repo, &sprint, &task, &head],
            )?
            .get(0);
        // A release may follow development's move to a different task.
        // Match the original task's last assignment, not the new owner's
        // SHA. Invalidation also needs the active review identity below.
        let historical_release = matches!(action, "timeout" | "invalidate")
            && crate::api::development_head(tx, repo, sprint, task)?
                .is_some_and(|row| row.get::<_, &str>(0) == head);
        if !development_matches && !historical_release {
            return Err(problem(
                409,
                "REVIEW_HEAD_MISMATCH",
                "candidate is not the current development head",
            ));
        }
    }
    let mut state = load(tx, repo, sprint, task)?.unwrap_or_default();
    if matches!(action, "submit" | "head_changed" | "reassign" | "replace") {
        check_observed_candidate(tx, repo, sprint, task, head)?;
        if guard_retired(tx, repo, assignment, generation)? {
            return Err(problem(
                409,
                "REVIEW_HEAD_MISMATCH",
                "the observed departure requires a fresh Guardrail assignment",
            ));
        }
    }
    let prior_phase = state.phase();
    if matches!(action, "head_changed" | "reassign")
        && active_assignment(tx, repo, sprint, task)?
            .is_some_and(|(id, prior)| id == assignment && prior == generation)
    {
        return Err(problem(
            409,
            "REVIEW_ASSIGNMENT_MISMATCH",
            "a changed candidate requires a fresh review assignment",
        ));
    }
    if action == "invalidate"
        && !active_assignment(tx, repo, sprint, task)?
            .is_some_and(|(id, prior)| id == assignment && prior == generation)
    {
        return Err(problem(
            409,
            "REVIEW_ASSIGNMENT_MISMATCH",
            "invalidation must reference the active review",
        ));
    }
    let current = current
        && (!verdict
            || (!state.head_departed()
                && !claim_retired(tx, repo, sprint, task, assignment, generation)?
                && active_assignment(tx, repo, sprint, task)?.is_some_and(
                    |(id, prior_generation)| id == assignment && prior_generation == generation,
                )
                && crate::api::development_head(tx, repo, sprint, task)?
                    .is_some_and(|row| row.get::<_, &str>(0) == head)));
    // Event-local validation also applies to preserved late reports. A
    // transition that changes authority must additionally be the winner
    // across event IDs, exactly as for judgment and merge.
    if current
        && let Some((id, revision)) = report_ref
        && !current_claim(tx, repo, sprint, task)?
            .is_some_and(|r| r.get::<_, &str>(2) == id && r.get::<_, i64>(3) == revision)
    {
        return Err(problem(
            409,
            "REVIEW_REPORT_MISMATCH",
            "review verdict has been superseded",
        ));
    }
    let mut replacement_candidate = false;
    let mut timeout_activity = None;
    if action == "timeout" {
        if !active_assignment(tx, repo, sprint, task)?
            .is_some_and(|(id, prior)| id == assignment && prior == generation)
        {
            return Err(problem(
                409,
                "REVIEW_ASSIGNMENT_MISMATCH",
                "timeout must reference the active review",
            ));
        }
        let time = tx.query_one(
            "SELECT coalesce(extract(epoch FROM clock_timestamp() - max(recorded_at))::double precision, 0)
             FROM review_transitions WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3
               AND response->>'outcome'='recorded'
               AND request->>'action' IN ('submit','head_changed','reassign','replace')",
            &[&repo, &sprint, &task],
        )?;
        let activity = review_activity(tx, repo, assignment, generation, head)?;
        timeout_activity = Some(activity);
        let elapsed = time.get::<_, f64>(0).max(0.0) as u64;
        match state.timeout(
            elapsed,
            1800,
            3600,
            activity,
            replacement_used(tx, repo, pull_request)?,
        ) {
            Some(ReviewTimeout::ReplacementCandidate(_)) => replacement_candidate = true,
            Some(ReviewTimeout::Blocked(_)) => {}
            pending => {
                let mut early = problem(
                    409,
                    "REVIEW_TIMEOUT_NOT_DUE",
                    "the pending review has not reached the timeout",
                );
                if let Some(status) = pending {
                    early.body["review_activity"] = json!(format!("{activity:?}"));
                    early.body["warning"] = json!(matches!(status, ReviewTimeout::Warning(_)));
                }
                return Err(early);
            }
        }
        if !crate::api::pending_deliveries(tx, repo)?.is_empty() {
            return Err(problem(
                409,
                "REVIEW_RECONCILIATION_REQUIRED",
                "resolve outstanding deliveries before fencing the review",
            ));
        }
        let revoked = tx.execute(
            "DELETE FROM assignment_heads WHERE repo_id=$1 AND role='guardrail'
               AND assignment_id=$2 AND generation=$3",
            &[&repo, &assignment, &generation],
        )?;
        if revoked != 1 {
            return Err(problem(
                409,
                "REVIEW_ASSIGNMENT_MISMATCH",
                "active review authority changed",
            ));
        }
    }
    let result = if verdict && !current {
        if state.phase() == ReviewPhase::Development {
            return Err(problem(
                409,
                "REVIEW_TRANSITION_DENIED",
                "review has no recorded submission",
            ));
        }
        Err(ReviewError::StaleGeneration)
    } else {
        apply(&mut state, &request, replacement_candidate)
    };
    if let Err(error) = result
        && !(action == "head_changed"
            && state.unauthorized_head_change()
            && matches!(
                error,
                ReviewError::ReviewLimit | ReviewError::InvalidGeneration
            ))
        && !(verdict
            && matches!(
                error,
                ReviewError::StaleGeneration | ReviewError::WrongCandidate
            ))
    {
        return Err(problem(
            409,
            "REVIEW_TRANSITION_DENIED",
            &format!("{error:?}"),
        ));
    }
    let mut response = json!({
        "outcome": match result {
            Ok(()) => "recorded",
            Err(ReviewError::StaleGeneration | ReviewError::WrongCandidate) if verdict => "preserved_late",
            Err(_) => "blocked",
        },
        "replacement_candidate": replacement_candidate,
        "pull_request": pull_request,
        "phase": format!("{:?}", state.phase()),
        "developer_push_allowed": state.developer_push_allowed(),
        "approved_head": state.approved_head(),
        "unauthorized_head_change": state.unauthorized_head_change(),
    });
    if action == "invalidate" {
        // The caller holds the Guardrail scope lock shared by reports and
        // reproduction starts. A reviewer already issued for the new head,
        // or another task's current assignment, keeps its authority.
        let removed = tx.query_opt(
            "DELETE FROM assignment_heads h USING assignments a
             WHERE h.repo_id=$1 AND h.role='guardrail' AND a.assignment_id=h.assignment_id
               AND a.generation=h.generation AND a.sprint_id=$2 AND a.task_id=$3
               AND (a.target_sha<>$4 OR (h.assignment_id=$5 AND h.generation=$6))
               RETURNING h.assignment_id,h.generation",
            &[&repo, &sprint, &task, &head, &assignment, &generation],
        )?;
        if let Some(old) = removed {
            response["revoked_assignment"] =
                json!({"assignment_id":old.get::<_,&str>(0),"generation":old.get::<_,i64>(1)});
        }
    }
    if let Some(activity) = timeout_activity {
        response["review_activity"] = json!(format!("{activity:?}"));
    }
    // The independent review cap may bind before the sprint assignment
    // ceiling. Do not wait for a fifth issuance (or a G5 request) to notify.
    let exhausted = state.exhausted_review_limit();
    if state.phase() == ReviewPhase::Blocked
        && prior_phase != ReviewPhase::Blocked
        && response["outcome"] != "preserved_late"
        && (action == "timeout" || exhausted.is_some())
    {
        // A blocked head_changed describes an unused proposal. Keep the
        // submitted request and its changed SHA for replay, but issue the
        // stop for the reviewer who actually spent the last round.
        let mut stopped = request.clone();
        if action == "head_changed" {
            let (owner, last) = active_assignment(tx, repo, sprint, task)?.ok_or_else(|| {
                problem(
                    409,
                    "REVIEW_ASSIGNMENT_MISMATCH",
                    "missing actual review owner",
                )
            })?;
            stopped["assignment_id"] = json!(owner);
            stopped["generation"] = json!(last);
        }
        let decision = crate::api::review_stop_decision(tx, &stopped, exhausted)?;
        response["decision_event_id"] = decision["event_id"].clone();
        response["next_owner"] = decision["next_owner"].clone();
        response["resume_condition"] = decision["resume_condition"].clone();
    }
    if response["outcome"] == "preserved_late"
        && let Some((report, revision)) = report_ref
    {
        response["attempt_reference"] = late_attempt(tx, repo, report, revision)?;
    }
    if matches!(
        action,
        "open" | "submit" | "head_changed" | "reassign" | "replace"
    ) {
        bind_branch(tx, &who.name, repo, sprint, task, pull_request)?;
    }
    tx.execute(
        "INSERT INTO review_transitions (repo_id,sprint_id,task_id,event_id,principal,request,response,history_cut,evidence_cut)
         VALUES ($1,$2,$3,$4,$5,$6,$7,(SELECT coalesce(max(seq),0) FROM history),
                 (SELECT coalesce(max(seq),0) FROM evidence WHERE repo_id=$1 AND kind='branch_head'))",
        &[&repo, &sprint, &task, &event_id, &who.name, &request, &response],
    )?;
    // A successor can already have reported and then lost its head
    // while the previous review was still pending. The new transition
    // identifies which generation survived. Replay under both locks
    // before it can be reassigned, just as for a restart or late binding.
    if action == "invalidate" && response["outcome"] == "recorded" {
        tx.query_one(
            "SELECT restore_review_observations($1,$2,$3)",
            &[&repo, &sprint, &task],
        )?;
    }
    ok(201, response)
}

/// A deleted authority pointer must not force the supervisor to abandon its
/// checkpoint. Accept only the immediate successor of the last fenced identity
/// in this task. The caller has already checked both scope locks and a null CAS.
/// Candidate, budget and remaining review checks are still mandatory.
pub(crate) fn follows_revocation(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    id: &str,
    prev: i64,
) -> Result<bool, crate::api::Resp> {
    let row = tx.query_opt(
        "WITH slot AS (
             SELECT subject FROM history WHERE action='assignment.issued'
               AND subject->>'repo_id'=$1 AND subject->>'role'='guardrail'
             ORDER BY seq DESC LIMIT 1
         )
         SELECT CASE WHEN request->>'action'='timeout' THEN request
                     ELSE coalesce(response->'revoked_assignment',restored.subject) END
         FROM review_transitions t
         LEFT JOIN history restored ON restored.action='review.revocation_restored'
             AND restored.subject->>'seq'=t.seq::text
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 AND response->>'outcome'='recorded'
           AND (request->>'action'='timeout' OR response ? 'revoked_assignment' OR restored.seq IS NOT NULL)
           AND EXISTS (SELECT FROM slot WHERE subject->>'assignment_id'=$4
                 AND (subject->>'generation')::bigint=$5)
         ORDER BY t.seq DESC LIMIT 1",
        &[&repo, &sprint, &task, &id, &prev],
    )?;
    let Some(row) = row else { return Ok(false) };
    let prior: Value = row.get(0);
    if prior["assignment_id"] != id || prior["generation"] != prev {
        return Ok(false);
    }
    Ok(load(tx, repo, sprint, task)?
        .is_some_and(|s| matches!(s.phase(), ReviewPhase::TimedOut | ReviewPhase::Blocked)))
}

/// Reuse only the exact closed checkpoint pinned when this identity
/// first took over the slot. No checkpoint may have advanced since then.
pub(crate) fn pinned_handoff(
    tx: &mut Transaction,
    repo: &str,
    id: &str,
    cp: &Value,
) -> Result<bool, crate::api::Resp> {
    if cp["phase"] != "after_run" || cp["tamper_recorded"] != false {
        return Ok(false);
    }
    Ok(tx.query_one("SELECT EXISTS (SELECT 1 FROM history WHERE action='guardrail.handoff' AND subject=$1)",
        &[&json!({"repo_id":repo,"assignment_id":id,"seq":cp["seq"],"checkpoint_sha256":cp["checkpoint_sha256"]})])?.get(0))
}

/// Releasing an approving reviewer early would erase the live claim
/// required by merge and prevent subsequent changes to that verdict.
fn completed_review(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    policy: &str,
) -> Result<bool, crate::api::Resp> {
    let Some(claim) = current_claim(tx, repo, sprint, task)? else {
        return Ok(false);
    };
    let head: &str = claim.get(0);
    if claim.get::<_, &str>(1) != "approve" || blocks_judgment(tx, repo, sprint, task, head)? {
        return Ok(false);
    }
    let event = format!("claim:{}", claim.get::<_, &str>(2));
    let Some(verdict) = tx.query_opt(
        "SELECT outcome='accepted' AND policy_digest=$4 AND head_sha=$5 AND facts->'inputs' ? $6
                  AND event_seq>$7,event_seq
           FROM judgments WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3
          ORDER BY event_seq DESC LIMIT 1",
        &[
            &repo,
            &sprint,
            &task,
            &policy,
            &head,
            &event,
            &claim.get::<_, i64>("sprint_seq"),
        ],
    )?
    else {
        return Ok(false);
    };
    // Keep the approving owner available for a fresh judgment while
    // G1 treats the old one as withdrawn, even after a dismissal.
    if verdict.get::<_, Option<bool>>(0) != Some(true) {
        return Ok(false);
    }
    crate::api::acceptance_still_supported(tx, repo, sprint, task, head, verdict.get(1))
}

// A generation without a final receipt may still have run. Check the
// entire interval since the pinned session, including every correction
// and replacement. An id is never reused across tasks.
fn unclaimed_interval(
    tx: &mut Transaction,
    repo: &str,
    id: &str,
    first: i64,
    last: i64,
) -> Result<bool, crate::api::Resp> {
    if first < 0 || first > last {
        return Ok(false);
    }
    Ok(tx.query_one(
        "SELECT (SELECT count(*) FROM assignments WHERE repo_id=$1 AND role='guardrail'
           AND assignment_id=$2 AND generation BETWEEN $3 AND $4)=$4-$3+1
          AND NOT EXISTS (SELECT FROM role_takeovers WHERE repo_id=$1 AND role='guardrail'
                AND assignment_id=$2 AND generation BETWEEN $3 AND $4)
          AND NOT EXISTS (SELECT FROM role_deliveries d WHERE repo_id=$1 AND role='guardrail'
                AND assignment_id=$2 AND generation BETWEEN $3 AND $4
                AND coalesce((SELECT outcome FROM role_delivery_results WHERE delivery_id=d.delivery_id
                    ORDER BY n DESC LIMIT 1),'unknown') IN ('unknown','accepted'))",
        &[&repo,&id,&first,&last])?.get(0))
}

// Legacy expiry released the CAS pointer. A replacement could thus
// begin at generation zero of another ID. Only an adjacent issuance
// for the very same timed-out review can carry that session forward.
fn legacy_replacement_parent(
    tx: &mut Transaction,
    repo: &str,
    id: &str,
) -> Result<Option<(String, i64)>, crate::api::Resp> {
    Ok(tx.query_opt(
        "WITH slots AS (
            SELECT h.subject,lag(h.subject) OVER (ORDER BY h.seq) AS prev
            FROM history h WHERE h.action='assignment.issued'
              AND h.subject->>'repo_id'=$1 AND h.subject->>'role'='guardrail'
        )
        SELECT a.assignment_id,a.generation FROM slots s
        JOIN assignments a ON a.repo_id=$1 AND a.role='guardrail'
            AND a.assignment_id=s.prev->>'assignment_id' AND a.generation::text=s.prev->>'generation'
        JOIN assignments b ON b.repo_id=$1 AND b.role='guardrail' AND b.assignment_id=$2 AND b.generation=0
            AND (b.sprint_id,b.task_id,b.target_sha)=(a.sprint_id,a.task_id,a.target_sha)
        JOIN review_transitions r ON (r.repo_id,r.sprint_id,r.task_id)=(b.repo_id,b.sprint_id,b.task_id)
            AND r.request->>'action'='replace' AND r.response->>'outcome'='recorded'
            AND r.request->>'assignment_id'=b.assignment_id AND r.request->>'generation'='0'
            AND r.request->>'head_sha'=b.target_sha AND r.history_cut IS NULL
        JOIN LATERAL (
            SELECT request,response FROM review_transitions t
            WHERE (t.repo_id,t.sprint_id,t.task_id)=(r.repo_id,r.sprint_id,r.task_id)
              AND t.seq<r.seq AND t.response->>'outcome'='recorded'
              AND t.request->>'action' NOT IN ('development_changed','prior_violation')
            ORDER BY t.seq DESC LIMIT 1
        ) expired ON expired.request->>'action'='timeout'
          AND expired.request->>'assignment_id'=a.assignment_id
          AND expired.request->>'generation'=a.generation::text
          AND expired.request->>'head_sha'=a.target_sha
          AND expired.request->>'pull_request'=r.request->>'pull_request'
          AND expired.response->>'replacement_candidate'='true'
        WHERE s.subject->>'assignment_id'=$2 AND s.subject->>'generation'='0'",
        &[&repo,&id])?.map(|r|(r.get(0),r.get(1))))
}

// The last actual session may precede one or more unclaimed corrections.
// Check a timeout link for every actual replacement, including one
// before a later ordinary correction. Exhausting the fourth round
// does not require spending a replacement. The caller verifies the
// terminal decision and revocation, and the last closed session.
fn unclaimed_tail(
    tx: &mut Transaction,
    repo: &str,
    id: &str,
    generation: i64,
    cp: &Value,
) -> Result<bool, crate::api::Resp> {
    let mut legacy_parent = false;
    let first = if cp["assignment_id"] == id {
        let Some(prior) = cp["generation"]
            .as_i64()
            .filter(|n| *n >= 0 && *n < generation)
        else {
            return Ok(false);
        };
        prior + 1
    } else if let Some((parent, last)) = legacy_replacement_parent(tx, repo, id)? {
        let first = if cp["assignment_id"] == parent {
            let Some(n) = cp["generation"].as_i64().filter(|n| *n >= 0 && *n <= last) else {
                return Ok(false);
            };
            n + 1
        } else if pinned_handoff(tx, repo, &parent, cp)? {
            0
        } else {
            return Ok(false);
        };
        if first <= last && !unclaimed_interval(tx, repo, &parent, first, last)? {
            return Ok(false);
        }
        legacy_parent = true;
        0
    } else if pinned_handoff(tx, repo, id, cp)? {
        0
    } else {
        return Ok(false);
    };
    if !unclaimed_interval(tx, repo, id, first, generation)? {
        return Ok(false);
    }
    // The terminal authority must have entered review. Other
    // unclaimed generations may have been retired before submission.
    Ok(tx
        .query_one(
            "WITH starts AS (
           SELECT seq, request AS r FROM review_transitions
           WHERE repo_id=$1 AND request->>'assignment_id'=$2
             AND (request->>'generation')::bigint BETWEEN $3 AND $4
             AND response->>'outcome'='recorded'
             AND request->>'action' IN ('submit','head_changed','reassign','replace')
         )
         SELECT EXISTS (SELECT FROM starts WHERE (r->>'generation')::bigint=$4)
          AND NOT EXISTS (
            SELECT FROM starts s WHERE s.r->>'action'='replace'
            AND NOT ($5 AND s.r->>'generation'='0') AND NOT EXISTS (
              SELECT FROM review_transitions old
              WHERE old.repo_id=$1 AND old.seq<s.seq AND old.request->>'assignment_id'=$2
                AND old.request->>'action'='timeout'
                AND (old.request->>'generation')::bigint=(s.r->>'generation')::bigint-1
                AND old.request->>'pull_request'=s.r->>'pull_request'
                AND old.request->>'head_sha'=s.r->>'head_sha'
                AND old.response->>'outcome'='recorded'
                AND old.response->>'replacement_candidate'='true'))",
            &[&repo, &id, &first, &generation, &legacy_parent],
        )?
        .get(0))
}

// A terminal timeout or invalidation removes the owner. A vacant slot
// alone proves nothing. Tie the last issuance, stop and revocation to the
// exact identity that wrote the checkpoint. Never restore its pointer.
fn stopped_after_revocation(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    cp: &Value,
) -> Result<bool, crate::api::Resp> {
    let Some(last) = tx.query_opt(
        "SELECT subject FROM history WHERE action='assignment.issued'
         AND subject->>'repo_id'=$1 AND subject->>'role'='guardrail' ORDER BY seq DESC LIMIT 1",
        &[&repo],
    )?
    else {
        return Ok(false);
    };
    let issued: Value = last.get(0);
    let other = str_field(&issued, "sprint_id", 256)?;
    let prior_task = str_field(&issued, "task_id", 32)?;
    let id = str_field(&issued, "assignment_id", 128)?;
    let Some(generation) = issued["generation"].as_i64() else {
        return Ok(false);
    };
    if (other, prior_task) == (sprint, task)
        || !follows_revocation(tx, repo, other, prior_task, id, generation)?
    {
        return Ok(false);
    }
    let Some(state) = load(tx, repo, other, prior_task)? else {
        return Ok(false);
    };
    if state.phase() != ReviewPhase::Blocked
        || (state.exhausted_review_limit().is_none() && !state.timeout_blocks_replacement())
    {
        return Ok(false);
    }
    // Invalidating a proposal after another head change can clear the
    // pointer. The revocation names the proposal, but the decision names
    // the reviewer. Verify the proposal interval before using the actual
    // reviewer's checkpoint, just as for a retained pointer.
    if state.invalidated()
        && state.exhausted_review_limit().is_some()
        && let Some((actual, n)) =
            stopped_before_proposal(tx, repo, other, prior_task, id, generation)?
    {
        return Ok((cp["assignment_id"] == actual && cp["generation"] == n)
            || unclaimed_tail(tx, repo, &actual, n, cp)?);
    }
    if (cp["assignment_id"] != id || cp["generation"] != generation)
        && !unclaimed_tail(tx, repo, id, generation, cp)?
    {
        return Ok(false);
    }
    Ok(tx
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM review_transitions
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 AND response->>'phase'='Blocked'
           AND review_has_stop(seq,response) AND response->>'outcome'='recorded'
           AND request->>'action' IN ('timeout','invalidate')
           AND request->>'assignment_id'=$4 AND (request->>'generation')::bigint=$5)",
            &[&repo, &other, &prior_task, &id, &generation],
        )?
        .get(0))
}

// At the old cap, head_changed named the proposal and invalidate
// named the active reviewer. Both can leave an unused CAS successor.
// An upgrade may fall on either side of the stop. Resolve the direct
// decision or its restored link, then verify the actual session and
// the unused proposal independently. Neither starts another review.
fn stopped_before_proposal(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    id: &str,
    generation: i64,
) -> Result<Option<(String, i64)>, crate::api::Resp> {
    let Some(stop) = tx.query_opt(
        "SELECT e.assignment_id,e.generation
         FROM review_transitions t LEFT JOIN history link
           ON t.history_cut IS NULL AND link.action='review.stop_restored'
           AND link.subject->>'transition_seq'=t.seq::text AND link.subject->>'repo_id'=t.repo_id
         JOIN events e ON e.scope_repo=t.repo_id AND e.sprint_id=t.sprint_id AND e.task_id=t.task_id
           AND e.scope_role='coordinator'
           AND e.report->'evidence' ? ('review-transition:'||t.event_id)
           AND CASE WHEN t.history_cut IS NULL THEN
               e.event_id=link.subject->>'decision_event_id'
               AND e.assignment_id=link.subject->>'assignment_id'
               AND e.generation::text=link.subject->>'generation'
             ELSE e.event_id=t.response->>'decision_event_id'
           END
         WHERE (t.repo_id,t.sprint_id,t.task_id)=($1,$2,$3)
           AND t.response->>'phase'='Blocked'
           AND ((t.request->>'action'='head_changed' AND t.response->>'outcome'='blocked'
                 AND t.request->>'assignment_id'=$4 AND (t.request->>'generation')::bigint=$5)
             OR (t.request->>'action'='invalidate' AND t.response->>'outcome'='recorded'
                 AND t.request->>'assignment_id'=e.assignment_id
                 AND (t.request->>'generation')::bigint=e.generation
                 AND EXISTS (
                    SELECT FROM history actual JOIN history proposal ON proposal.seq>actual.seq
                    WHERE actual.action='assignment.issued' AND proposal.action='assignment.issued'
                      AND actual.subject->>'repo_id'=$1 AND actual.subject->>'role'='guardrail'
                      AND actual.subject->>'assignment_id'=e.assignment_id
                      AND actual.subject->>'generation'=e.generation::text
                      AND proposal.subject->>'repo_id'=$1 AND proposal.subject->>'role'='guardrail'
                      AND proposal.subject->>'sprint_id'=$2 AND proposal.subject->>'task_id'=$3
                      AND proposal.subject->>'assignment_id'=$4
                      AND proposal.subject->>'generation'=$5::bigint::text
                      AND (t.history_cut IS NULL OR proposal.seq<=t.history_cut))))
           AND NOT EXISTS (SELECT FROM review_transitions later
               WHERE (later.repo_id,later.sprint_id,later.task_id)=($1,$2,$3) AND later.seq>t.seq
                 AND later.response->>'outcome'='recorded'
                 AND later.request->>'action'<>'prior_violation'
                 -- Further invalidations can change the prospective
                 -- SHA without starting a review or changing the stop.
                 AND (later.request->>'action'='invalidate'
                      AND later.response->>'phase'='Blocked'
                      AND later.request->'pull_request'=t.request->'pull_request'
                      AND later.request->>'assignment_id'=e.assignment_id
                      AND later.request->>'generation'=e.generation::text
                      AND NOT review_has_stop(later.seq,later.response)) IS NOT TRUE)
         ORDER BY t.seq DESC LIMIT 1",
        &[&repo, &sprint, &task, &id, &generation],
    )?
    else {
        return Ok(None);
    };
    let last: (String, i64) = (stop.get(0), stop.get(1));
    let first = if last.0 == id { last.1 + 1 } else { 0 };
    Ok(unclaimed_interval(tx, repo, id, first, generation)?.then_some(last))
}

/// A fresh assignment must not act as an early or extra replacement. Both
/// scope locks are held. Only an actual new development head may supersede
/// a pending or approved review. After a timeout block it also needs explicit invalidation.
pub(crate) fn check_assignment(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    head: &str,
    candidate: &Value,
    policy: &str,
) -> Result<Option<Value>, crate::api::Resp> {
    let assignment = str_field(candidate, "assignment_id", 128)?;
    let review = load(tx, repo, sprint, task)?;
    // A competing task can spend the same PR's allowance even while this
    // task waits without an owner. Check before considering a task switch.
    if review
        .as_ref()
        .is_some_and(|s| s.phase() == ReviewPhase::TimedOut)
        && let Some(pr) = pull_request(tx, repo, sprint, task)?
        && replacement_used(tx, repo, pr)?
    {
        return Err(crate::api::one(
            409,
            "REVIEW_REPLACEMENT_EXHAUSTED",
            "generation",
            "the replacement for this pull request was already issued",
            "resolve the review stop before requesting another assignment",
        ));
    }
    // Match the final delivery fence: authority row, evidence, checkpoint.
    // Never wait for the row while holding the checkpoint lock.
    let owner = tx.query_opt(
        "SELECT a.sprint_id,a.task_id,h.assignment_id,h.generation FROM assignment_heads h
         JOIN assignments a USING(assignment_id,generation)
         WHERE h.repo_id=$1 AND h.role='guardrail' FOR UPDATE OF h",
        &[&repo],
    )?;
    lock(tx, &format!("delivery-evidence:{repo}"))?;
    // A plain assignment can intentionally name a different target for
    // supervisor comparison. Once the PR is bound, include observations
    // made before open, even without a subsequent departure.
    if review.is_some() {
        check_observed_candidate(tx, repo, sprint, task, head)?;
    }
    let mut completed_owner = false;
    let mut proposed_stop = None;
    if let Some(owner) = &owner {
        let other = (owner.get::<_, &str>(0), owner.get::<_, &str>(1));
        if other != (sprint, task)
            && let Some(prior) = load(tx, repo, other.0, other.1)?
        {
            if prior.phase() == ReviewPhase::Approved {
                completed_owner = completed_review(tx, repo, other.0, other.1, policy)?;
            } else if prior.phase() == ReviewPhase::Blocked
                && prior.exhausted_review_limit().is_some()
                && !prior.invalidated()
                && !prior.timeout_blocks_replacement()
            {
                // The fourth rejection is terminal, not acceptance. G1
                // already checked the next task's prerequisites. Permit
                // only the actual stopped owner to yield its closed slot.
                completed_owner = tx
                    .query_one(
                        "SELECT coalesce((SELECT request->>'action'='reject'
                      AND request->>'assignment_id'=$4 AND (request->>'generation')::bigint=$5
                      AND response->>'phase'='Blocked' AND review_has_stop(seq,response)
                      FROM review_transitions WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3
                        AND response->>'outcome'='recorded' AND request->>'action'<>'prior_violation'
                        ORDER BY seq DESC LIMIT 1),false)",
                        &[
                            &repo,
                            &other.0,
                            &other.1,
                            &owner.get::<_, &str>(2),
                            &owner.get::<_, i64>(3),
                        ],
                    )?
                    .get(0);
            } else if prior.phase() == ReviewPhase::Blocked
                && prior.exhausted_review_limit().is_some()
                && prior.invalidated()
            {
                proposed_stop = stopped_before_proposal(
                    tx,
                    repo,
                    other.0,
                    other.1,
                    owner.get(2),
                    owner.get(3),
                )?;
                completed_owner = proposed_stop.is_some();
            }
            if prior.phase() == ReviewPhase::Pending
                || (prior.phase() == ReviewPhase::Approved && !completed_owner)
            {
                return Err(crate::api::one(
                    409,
                    "OWNERSHIP_CONFLICT",
                    "task_id",
                    "another task still owns an unfinished review",
                    "finish or explicitly fence the review before switching tasks",
                ));
            }
        }
    }
    // Do not reset sequence numbers, move a session, or erase history.
    // Bind exactly the finished checkpoint to the new task's issuance.
    lock(tx, &format!("checkpoint:{repo}:guardrail"))?;
    let mut handoff = None;
    let checkpoint = crate::api::latest_row(tx, repo, "guardrail")?;
    // No takeover checkpoint can anchor a shorter interval. On an
    // identity switch check the entire preceding issuance history.
    // This includes the actual reviewer behind an unused cap proposal
    // and the original owner behind a replacement with a different ID.
    if checkpoint.is_none() {
        let previous = tx.query(
            "SELECT subject->>'assignment_id',max((subject->>'generation')::bigint)
             FROM history WHERE action='assignment.issued' AND subject->>'repo_id'=$1
               AND subject->>'role'='guardrail'
             GROUP BY subject->>'assignment_id' ORDER BY max(seq) DESC",
            &[&repo],
        )?;
        if previous
            .first()
            .is_some_and(|last| last.get::<_, &str>(0) != assignment)
        {
            for prior in previous {
                if !unclaimed_interval(tx, repo, prior.get(0), 0, prior.get(1))? {
                    return Err(crate::api::one(
                        409,
                        "OWNERSHIP_CONFLICT",
                        "assignment_id",
                        "the previous reviewer has an outstanding delivery",
                        "reconcile every delivery before handing off the reviewer",
                    ));
                }
            }
        }
    }
    if let Some(cp) = checkpoint
        && cp["assignment_id"] != assignment
    {
        let closed = candidate["generation"]==0
            && cp["phase"]=="after_run" && cp["tamper_recorded"]==false
            && (match &owner {
                Some(h) => {
                    let (id,n)=proposed_stop.as_ref().map(|(id,n)|(id.as_str(),*n))
                        .unwrap_or_else(||(h.get::<_,&str>(2),h.get::<_,i64>(3)));
                    // A completed review can have one or more issued
                    // corrections after the last actual takeover. Check
                    // the entire tail even when the final verdict passed.
                    // A legacy proposal supersedes the pointer, not the
                    // actual session. Its closing checkpoint can arrive
                    // afterwards. The accepted takeover is checked below.
                    completed_owner && (((cp["current_assignment"]==true || proposed_stop.is_some())
                        && cp["assignment_id"]==id && cp["generation"]==n)
                        || unclaimed_tail(tx,repo,id,n,&cp)?)
                },
                None => stopped_after_revocation(tx,repo,sprint,task,&cp)?,
            })
            && tx.query_one("SELECT EXISTS (
              SELECT 1 FROM role_takeovers t
              JOIN role_checkpoints c USING(repo_id,role,assignment_id,generation,session_id)
              JOIN role_deliveries d USING(repo_id,role,assignment_id,generation,delivery_id)
              WHERE t.repo_id=$1 AND t.role='guardrail' AND c.seq=$2 AND t.seq+1=c.seq
                AND c.checkpoint->>'delivery_id'=t.delivery_id
                AND c.checkpoint->>'attempt_id'=d.attempt_id
                AND (SELECT outcome FROM role_delivery_results WHERE delivery_id=t.delivery_id ORDER BY n DESC LIMIT 1)='accepted'
                AND NOT EXISTS (
                  SELECT 1 FROM role_deliveries pending
                  LEFT JOIN LATERAL (SELECT outcome FROM role_delivery_results
                    WHERE delivery_id=pending.delivery_id ORDER BY n DESC LIMIT 1) result ON true
                  WHERE (pending.repo_id,pending.role,pending.assignment_id,pending.generation)
                      = (t.repo_id,t.role,t.assignment_id,t.generation)
                    AND (coalesce(result.outcome,'unknown')='unknown'
                      OR (result.outcome='accepted' AND NOT EXISTS
                          (SELECT 1 FROM role_takeovers WHERE delivery_id=pending.delivery_id)))))",
              &[&repo,&cp["seq"].as_i64()])?.get::<_,bool>(0);
        // The CAS already identifies the immediate predecessor. Before
        // submit, retirement keeps its pointer. Timeout removes it.
        // Neither path permits skipping a possible takeover.
        let generation = candidate["generation"].as_i64().unwrap_or_default();
        if closed {
            handoff = Some(
                json!({"repo_id":repo,"assignment_id":assignment,"seq":cp["seq"],"checkpoint_sha256":cp["checkpoint_sha256"]}),
            );
        } else if generation <= 0
            || !pinned_handoff(tx, repo, assignment, &cp)?
            || !unclaimed_interval(tx, repo, assignment, 0, generation - 1)?
            || !match &owner {
                Some(h) => {
                    h.get::<_, &str>(2) == assignment
                        && h.get::<_, i64>(3) == generation - 1
                        && guard_retired(tx, repo, assignment, generation - 1)?
                }
                None => follows_revocation(tx, repo, sprint, task, assignment, generation - 1)?,
            }
        {
            return Err(crate::api::one(
                409,
                "OWNERSHIP_CONFLICT",
                "assignment_id",
                "the Guardrail checkpoint belongs to another assignment",
                "finish the prior task or continue the authorized generation of the same assignment",
            ));
        }
    }
    let Some(mut state) = review else {
        return Ok(handoff);
    };
    let phase = state.phase();
    if !matches!(
        phase,
        ReviewPhase::Blocked | ReviewPhase::Pending | ReviewPhase::Approved
    ) {
        return Ok(handoff);
    }
    let row = tx.query_one(
        "SELECT request->>'action'='invalidate' AND request->>'head_sha'=$4,
          EXISTS (SELECT 1 FROM assignment_heads h JOIN assignments a
             USING(assignment_id,generation)
             WHERE h.repo_id=$1 AND h.role='development' AND a.sprint_id=$2
               AND a.task_id=$3 AND a.target_sha=$4),
          EXISTS (SELECT 1 FROM assignment_heads h JOIN assignments a
             USING(assignment_id,generation)
             WHERE h.repo_id=$1 AND h.role='guardrail' AND a.sprint_id=$2
               AND a.task_id=$3 AND a.target_sha=$4
               AND NOT review_guard_retired(h.repo_id,h.assignment_id,h.generation))
         FROM review_transitions WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3
           AND response->>'outcome'<>'preserved_late' AND request->>'action'<>'prior_violation'
           ORDER BY seq DESC LIMIT 1",
        &[&repo, &sprint, &task, &head],
    )?;
    let (invalidated, current_dev, already_issued): (bool, bool, bool) =
        (row.get(0), row.get(1), row.get(2));
    // Dry-run eligibility only. The explicit transition still owns the review.
    if current_dev
        && !already_issued
        && match phase {
            ReviewPhase::Pending | ReviewPhase::Approved => state
                .observe_head_change(head, state.review_round() + 1)
                .is_ok(),
            ReviewPhase::Blocked if invalidated => state
                .reassign_invalidated(head, state.review_round() + 1)
                .is_ok(),
            _ => false,
        }
    {
        return Ok(handoff);
    }
    Err(crate::api::one(
        409,
        "OWNERSHIP_CONFLICT",
        "target_sha",
        "the current review cannot grant new Guardrail authority for this candidate",
        "check the review deadline, decision request and invalidation of the previous head",
    ))
}

/// A replacement becomes current and spends its allowance in the same transaction.
/// The caller already holds the development and Guardrail scope locks.
pub(crate) fn reserve_replacement(
    tx: &mut Transaction,
    who: &Caller,
    assignment: &Value,
) -> Result<(), crate::api::Resp> {
    let repo = str_field(assignment, "repo_id", 256)?;
    let sprint = str_field(assignment, "sprint_id", 256)?;
    let task = str_field(assignment, "task_id", 32)?;
    let Some(state) = load(tx, repo, sprint, task)? else {
        return Ok(());
    };
    if state.phase() != ReviewPhase::TimedOut {
        return Ok(());
    }
    let row = tx.query_one(
        "SELECT request->'pull_request', seq FROM review_transitions
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 AND request->>'action'='timeout'
         ORDER BY seq DESC LIMIT 1",
        &[&repo, &sprint, &task],
    )?;
    let pr: Value = row.get(0);
    let seq: i64 = row.get(1);
    record_inner(
        tx,
        who,
        json!({
            "event_id": format!("replacement-for-timeout-{seq}"),
            "repo_id": repo, "sprint_id": sprint, "task_id": task,
            "head_sha": assignment["target_sha"], "pull_request": pr,
            "assignment_id": assignment["assignment_id"], "generation": assignment["generation"],
            "action": "replace"
        }),
        true,
    )
    .map_err(|err| {
        // This nested transition is part of POST assignments. Keep
        // the public rejection shape even on a failed reservation.
        if err.status != 409 || err.body["rejections"].is_array() {
            return err;
        }
        match err.body["code"].as_str() {
            Some("REVIEW_HEAD_MISMATCH" | "REVIEW_TRANSITION_DENIED") => crate::api::one(
                409,
                "REVIEW_HEAD_MISMATCH",
                "target_sha",
                "the expired candidate no longer matches the current review",
                "confirm the candidate and resolve the head change before reassignment",
            ),
            Some("EVENT_CONTENT_CONFLICT") => crate::api::one(
                409,
                "EVENT_CONTENT_CONFLICT",
                "generation",
                "the replacement event already names another transition",
                "reconcile the original transition before requesting a new generation",
            ),
            _ => crate::api::one(
                409,
                "OWNERSHIP_CONFLICT",
                "generation",
                "the replacement cannot acquire the expired review",
                "check the review and assignment before requesting a new generation",
            ),
        }
    })?;
    Ok(())
}

fn active_assignment(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Option<(String, i64)>, crate::api::Resp> {
    Ok(tx.query_opt(
        "SELECT request->>'assignment_id', (request->>'generation')::bigint FROM review_transitions
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3
           AND request->>'action' IN ('submit','head_changed','reassign','replace')
           AND response->>'outcome'='recorded' ORDER BY seq DESC LIMIT 1",
        &[&repo, &sprint, &task],
    )?.map(|r| (r.get(0), r.get(1))))
}

fn pull_request_recorded(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<bool, crate::api::Resp> {
    Ok(pull_request(tx, repo, sprint, task)?.is_some())
}

pub(crate) fn pull_request(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
) -> Result<Option<i64>, crate::api::Resp> {
    tx.query_opt(
        "SELECT (request->>'pull_request')::bigint FROM review_transitions
         WHERE repo_id=$1 AND sprint_id=$2 AND task_id=$3 ORDER BY seq LIMIT 1",
        &[&repo, &sprint, &task],
    )?
    .map(|row| row.try_get::<_, i64>(0).map_err(Into::into))
    .transpose()
}

// A transferred reviewer cannot vote or authorize a merge. For a new
// judgment only, the normal independent external review rules can
// supply a fresh approval after a post-transfer change request.
pub(crate) fn blocks_rejudgment(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    sha: &str,
    policy: &str,
) -> Result<bool, crate::api::Resp> {
    check_approval(tx, repo, sprint, task, sha, Some(policy))
}

pub(crate) fn blocks_judgment(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    sha: &str,
) -> Result<bool, crate::api::Resp> {
    check_approval(tx, repo, sprint, task, sha, None)
}

fn check_approval(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    sha: &str,
    judgment_policy: Option<&str>,
) -> Result<bool, crate::api::Resp> {
    let Some(state) = load(tx, repo, sprint, task)? else {
        return Ok(false);
    };
    let Some((id, generation)) = active_assignment(tx, repo, sprint, task)? else {
        return Ok(true);
    };
    let current: bool = tx
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM assignment_heads WHERE repo_id=$1
          AND role='guardrail' AND assignment_id=$2 AND generation=$3)",
            &[&repo, &id, &generation],
        )?
        .get(0);
    if state.approved_head() != Some(sha) || !bound_head_matches(tx, repo, sprint, task, sha)? {
        return Ok(true);
    }
    if current {
        return Ok(false);
    }
    let Some(policy) = judgment_policy else {
        return Ok(true);
    };
    let Some(pr) = pull_request(tx, repo, sprint, task)? else {
        return Ok(true);
    };
    // Find the original transfer, not a later movement of the same slot.
    // Do not let a dismissal alone or an approval predating the last
    // objection replace the old judgment. G3 checks all active objections,
    // the latest independent reviews, checks and merge evidence separately.
    let renewed = tx
        .query_one(
            "WITH transfer AS (
            SELECT seq FROM history WHERE action='assignment.issued'
              AND subject->>'repo_id'=$1 AND subject->>'role'='guardrail'
              AND subject->'replaced'->>0=$5
              AND subject->'replaced'->>1=$6::bigint::text
              AND (subject->>'sprint_id',subject->>'task_id')<>($2,$3)
        ), reviews AS (
            SELECT seq,stored_at,evidence_id,body->>'reviewer' AS reviewer,body->>'state' AS state
              FROM evidence WHERE repo_id=$1 AND kind='review' AND sha=$4
                AND body->>'pull_request'=$7::bigint::text AND body->>'reviewer'<>body->>'author'
                AND body->>'state' IN ('approved','changes_requested','dismissed')
        ), objection AS (
            SELECT * FROM reviews WHERE state='changes_requested' ORDER BY seq DESC LIMIT 1
        )
        SELECT EXISTS (
            SELECT FROM transfer t JOIN history h ON h.seq>t.seq
            JOIN objection o ON h.action='evidence.ingested' AND h.at=o.stored_at
              AND h.subject->>'kind'='review' AND h.subject->>'sha'=$4
              AND coalesce(h.subject->>'repo_id',$1)=$1 AND h.subject->>'evidence_id'=o.evidence_id
            WHERE EXISTS (SELECT FROM judgments j JOIN history v ON v.action='verdict.recorded'
                AND v.at=j.judged_at AND v.subject->>'judgment_id'=j.judgment_id
                AND v.subject->>'task_id'=j.task_id AND v.seq<t.seq
                WHERE (j.repo_id,j.sprint_id,j.task_id)=($1,$2,$3) AND j.head_sha=$4
                  AND j.policy_digest=$8 AND j.outcome='accepted'
                  AND review_judgment_current(j.repo_id,j.sprint_id,j.task_id,j.event_seq))
              AND NOT EXISTS (SELECT FROM assignment_heads ah JOIN assignments a
                USING(repo_id,role,assignment_id,generation)
                WHERE (ah.repo_id,a.sprint_id,a.task_id)=($1,$2,$3) AND ah.role='guardrail')
              AND EXISTS (SELECT FROM reviews r WHERE r.state='approved' AND r.seq>o.seq
                AND NOT EXISTS (SELECT FROM reviews x WHERE x.reviewer=r.reviewer AND x.seq>r.seq))
        )",
            &[&repo, &sprint, &task, &sha, &id, &generation, &pr, &policy],
        )?
        .get::<_, bool>(0);
    Ok(!renewed)
}

// A branch may first be identified *after* approval. Earlier evidence
// can suspend that approval without proving a violation during review.
pub(crate) fn bound_head_matches(
    tx: &mut Transaction,
    repo: &str,
    sprint: &str,
    task: &str,
    sha: &str,
) -> Result<bool, crate::api::Resp> {
    Ok(tx
        .query_one(
            "SELECT review_bound_head_matches($1,$2,$3,$4)",
            &[&repo, &sprint, &task, &sha],
        )?
        .get(0))
}

pub(crate) fn check_delivery(
    tx: &mut Transaction,
    repo: &str,
    role: &str,
    target: &Value,
) -> Result<(), crate::api::Resp> {
    let sprint = str_field(target, "sprint_id", 256)?;
    let task = str_field(target, "task_id", 32)?;
    let retired = || {
        crate::api::one(
            409,
            "STALE_ASSIGNMENT",
            "generation",
            "a retired review generation cannot receive work",
            "issue a new review generation before delivery",
        )
    };
    // Use the report fence at both admission and the last pre-send check.
    // It includes departures restored against the submitted review's
    // sequence as well as retirements before a PR was opened.
    if role == "guardrail"
        && claim_retired(
            tx,
            repo,
            sprint,
            task,
            str_field(target, "assignment_id", 128)?,
            target["generation"].as_i64().ok_or_else(retired)?,
        )?
    {
        return Err(retired());
    }
    if let Some(state) = load(tx, repo, sprint, task)? {
        let allowed = if role == "development" {
            state.developer_push_allowed()
        } else {
            let id = str_field(target, "assignment_id", 128)?;
            let active = active_assignment(tx, repo, sprint, task)?.is_some_and(
                |(candidate, generation)| candidate == id && target["generation"] == generation,
            );
            // The submitted owner is fenced by the review transition,
            // not a separate retirement receipt. A successor awaiting
            // submission does not inherit the former owner's retirement.
            if active && state.head_departed() {
                return Err(retired());
            }
            active
                && state.review_delivery_allowed(
                    str_field(target, "target_sha", 64)?,
                    state.review_round(),
                )
        };
        if !allowed {
            return Err(crate::api::one(
                409,
                "STALE_ASSIGNMENT",
                "generation",
                "the current review phase does not authorize this delivery",
                "check the review phase and target generation before delivery",
            ));
        }
    }
    Ok(())
}
