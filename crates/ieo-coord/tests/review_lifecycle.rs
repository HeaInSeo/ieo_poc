mod common;
use common::*;
use serde_json::json;

#[test]
fn p07_only_current_unwithdrawn_independent_approval_allows_judgment() {
    let Some(e) = start() else { return };
    ready_sprint(&e, 3);
    let record = |id: &str, sha, reviewer, state| {
        let (status, result) = evidence(
            &e,
            id,
            "review",
            json!({
                "sha":sha,"reviewer":reviewer,"author":"dev","state":state,
                "source_ref":format!("fixture/p07/{id}")
            }),
        );
        assert_eq!(status, 201, "{result}");
    };
    let verify = |id: &str, sha, expected| {
        let (status, result) = judge(&e, id, "01-01");
        assert_eq!(status, 201, "{result}");
        assert_eq!(result["head_sha"], sha, "{result}");
        assert_eq!(result["outcome"], expected, "{result}");
        println!(
            "P07 case={id} head={sha} verdict={expected} event={}",
            result["event_id"]
        );
    };
    assert_eq!(
        assign(&e, "development", "P07-D", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    full_evidence(&e, SHA1, "p07-before");
    record("p07-old-review", SHA1, "independent", "approved");
    verify("p07-original-approved", SHA1, "accepted");

    assert_eq!(
        assign(
            &e,
            "development",
            "P07-D",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"P07-D","generation":0})
        )
        .0,
        201
    );
    full_evidence(&e, SHA2, "p07-correction");
    verify("p07-old-approval", SHA2, "not_accepted");
    record("p07-self-review", SHA2, "dev", "approved");
    verify("p07-self-approval", SHA2, "not_accepted");
    record("p07-current-review", SHA2, "independent", "approved");
    verify("p07-current-approval", SHA2, "accepted");
    record("p07-dismiss", SHA2, "independent", "dismissed");
    verify("p07-withdrawn-approval", SHA2, "not_accepted");
    record("p07-correction-review", SHA2, "second-reviewer", "approved");
    verify("p07-correction-approved", SHA2, "accepted");
}

#[test]
fn review_transitions_use_current_assignments_and_preserve_late_reports() {
    let Some(e) = start() else { return };
    ready_sprint(&e, 3);
    assert_eq!(
        assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    let path = "/v0/coordinator/review-transitions";
    let first = json!({"event_id":"submit-01","repo_id":"repo-a","sprint_id":"POC-01",
        "task_id":"01-01","pull_request":7,"head_sha":SHA1,"assignment_id":"G1","generation":0,"action":"submit"});
    assert_eq!(e.post("dev-a", path, &first).0, 403);
    let (status, result) = e.post("assigner", path, &first);
    assert_eq!(status, 201, "{result}");
    assert_eq!(result["developer_push_allowed"], false);
    let mut wrong_pr = first.clone();
    wrong_pr["event_id"] = json!("other-pr");
    wrong_pr["pull_request"] = json!(8);
    let (status, denied) = e.post("assigner", path, &wrong_pr);
    assert_eq!(status, 409);
    assert_eq!(denied["code"], "REVIEW_PR_MISMATCH");

    assert_eq!(e.post("assigner", path, &first), (200, result));

    assert_eq!(
        assign(
            &e,
            "development",
            "D1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G2",
            0,
            "01-01",
            SHA2,
            json!({"assignment_id":"G1","generation":0})
        )
        .0,
        201
    );
    let mut invalidation = first.clone();
    invalidation["event_id"] = json!("invalidate-02");
    invalidation["head_sha"] = json!(SHA2);
    invalidation["action"] = json!("invalidate");
    let (status, invalidated) = e.post("assigner", path, &invalidation);
    assert_eq!(status, 201, "{invalidated}");
    assert_eq!(invalidated["phase"], "Blocked");
    assert_eq!(invalidated["unauthorized_head_change"], true);

    let changed = json!({"event_id":"head-02","repo_id":"repo-a","sprint_id":"POC-01",
        "task_id":"01-01","pull_request":7,"head_sha":SHA2,"assignment_id":"G2","generation":0,"action":"reassign"});
    let (status, result) = e.post("assigner", path, &changed);
    assert_eq!(status, 201, "{result}");
    assert_eq!(result["phase"], "Pending");
    assert_eq!(result["unauthorized_head_change"], true);

    let old = report("guardrail", "old-report", "G1", 0, "01-01", SHA1);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &old).0, 202);
    let mut late = first.clone();
    late["event_id"] = json!("late-verdict");
    late["action"] = json!("approve");
    late["report_id"] = json!("old-report");
    late["report_revision"] = json!(1);
    let (status, result) = e.post("assigner", path, &late);
    assert_eq!(status, 201, "{result}");
    assert_eq!(result["outcome"], "preserved_late");
    assert_eq!(result["phase"], "Pending");
}

#[test]
fn pending_review_blocks_judgment_until_the_current_guardrail_report_is_recorded() {
    let Some(e) = start() else { return };
    ready_sprint(&e, 3);
    assert_eq!(
        assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    let path = "/v0/coordinator/review-transitions";
    let mut transition = json!({"event_id":"submit-01","repo_id":"repo-a","sprint_id":"POC-01",
        "task_id":"01-01","pull_request":7,"head_sha":SHA1,"assignment_id":"G1","generation":0,"action":"submit"});
    assert_eq!(e.post("assigner", path, &transition).0, 201);
    full_evidence(&e, SHA1, "review-lifecycle");
    assert_eq!(judge(&e, "pending", "01-01").1["outcome"], "not_accepted");

    transition["event_id"] = json!("approve-01");
    transition["action"] = json!("approve");
    transition["report_id"] = json!("current-report");
    transition["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", path, &transition).0, 409);
    let claim = report("guardrail", "current-report", "G1", 0, "01-01", SHA1);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let (status, result) = e.post("assigner", path, &transition);
    assert_eq!(status, 201, "{result}");
    assert_eq!(result["approved_head"], SHA1);
    assert_eq!(
        judge(&e, "without-pr-evidence", "01-01").1["outcome"],
        "not_accepted"
    );
    for number in [8, 7] {
        assert_eq!(evidence(&e, &format!("pr-{number}-ci"), "ci_run",
            json!({"sha":SHA1,"source_ref":"actions/pr-check","conclusion":"success","pull_request":number})).0, 201);
        assert_eq!(evidence(&e, &format!("pr-{number}-merge"), "merge",
            json!({"head_sha":SHA1,"merged_sha":MERGE,"source_ref":"pull/merge","pull_request":number})).0, 201);
        let expected = if number == 7 {
            "accepted"
        } else {
            "not_accepted"
        };
        assert_eq!(
            judge(&e, &format!("judge-pr-{number}"), "01-01").1["outcome"],
            expected
        );
    }
}

// Only move the isolated review clock, never the takeover, activity or issuance clocks.
fn age_pending_review(e: &Env, seconds: i64) {
    let mut db = e.db();
    let mut tx = db.transaction().unwrap();
    tx.batch_execute(
        "ALTER TABLE review_transitions DISABLE TRIGGER review_transitions_append_only",
    )
    .unwrap();
    assert_eq!(tx.execute(
        "UPDATE review_transitions SET recorded_at=clock_timestamp()-$1::bigint*interval '1 second'
         WHERE seq=(SELECT max(seq) FROM review_transitions WHERE request->>'action' IN ('submit','replace'))",
        &[&seconds],
    ).unwrap(),1);
    tx.batch_execute(
        "ALTER TABLE review_transitions ENABLE TRIGGER review_transitions_append_only",
    )
    .unwrap();
    tx.commit().unwrap();
}

fn seed_review_activity(e: &Env, second: Option<&str>) -> serde_json::Value {
    let path = "/v0/coordinator/review-transitions";
    let spec = ready_sprint(e, 3);
    assert_eq!(
        assign(e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    assert_eq!(
        assign(e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    let mut event = json!({"event_id":"activity-submit","repo_id":"repo-a","sprint_id":"POC-01",
        "task_id":"01-01","pull_request":7,"head_sha":SHA1,"assignment_id":"G1","generation":0,"action":"submit"});
    assert_eq!(e.post("assigner", path, &event).0, 201);
    event["event_id"] = json!("expire-g1");
    event["action"] = json!("timeout");
    // Inject admission, then use the actual authenticated supervisor endpoints.
    // Only the first attempt has acted in the concurrent result fixture.
    for seq in [1, 3] {
        let attempt = format!("attempt-G1-{seq}");
        let delivery = format!("D-t-repo-a-guardrail-G1-0-{seq}");
        let raw = checkpoint(
            seq,
            0,
            spec["digest"].as_str().unwrap(),
            json!({
                "role":"guardrail","phase":"takeover","assignment_id":"G1","session_id":"review-session",
                "attempt_id":attempt,"delivery_id":delivery
            }),
        );
        // Use distinct request, delivery and attempt IDs even on the shared session.
        assert_eq!(e.db().execute(
            "INSERT INTO role_deliveries (delivery_id,repo_id,role,request_id,body,assignment_id,
                 generation,attempt_id,session_id,logical_name,coordinator_record,target_sha,requested_by)
             SELECT $1,repo_id,role,$2,'{}',assignment_id,generation,$3,$4,
                    'review','{}',target_sha,'fixture' FROM assignments
             WHERE assignment_id='G1' AND generation=0",
            &[&delivery,&format!("request-G1-{seq}"),&attempt,&if seq==1 {"review-session"} else {"fallback-session"}],
        ).unwrap(),1);
        e.db()
            .execute(
                "INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome,op)
            VALUES ($1,1,'[]','accepted',$2)",
                &[&delivery, &if seq == 1 { "start" } else { "reconnect" }],
            )
            .unwrap();
        if seq == 3 && second == Some("Unclaimed") {
            break;
        }
        let (status, body) = e.post(
            "sup-gr-a",
            "/v0/repos/repo-a/roles/guardrail/checkpoints",
            &json!({"seq":seq,"checkpoint_json":raw}),
        );
        assert_eq!(status, 201, "{body}");
        if seq == 3 && second == Some("Claimed") {
            break;
        }
        let first = json!({"assignment_id":"G1","generation":0,"attempt_id":attempt,
            "session_id":"review-session","event_offset":seq,"kind":"tool_use","observed_at":"2026-12-14T00:00:01Z"});
        let (status, body) = e.post(
            "sup-gr-a",
            "/v0/repos/repo-a/roles/guardrail/first-actions",
            &first,
        );
        assert_eq!(status, 201, "{body}");
        if second.is_none() {
            break;
        }
        if seq == 1 {
            let closed = checkpoint(
                2,
                0,
                spec["digest"].as_str().unwrap(),
                json!({
                    "role":"guardrail","assignment_id":"G1","session_id":"review-session",
                    "delivery_id":delivery, "attempt_id":attempt
                }),
            );
            let (status, body) = e.post(
                "sup-gr-a",
                "/v0/repos/repo-a/roles/guardrail/checkpoints",
                &json!({"seq":2,"checkpoint_json":closed}),
            );
            assert_eq!(status, 201, "{body}");
        }
    }
    event
}

#[test]
fn p07_review_timeout_uses_current_takeover_and_first_action_across_restart() {
    let path = "/v0/coordinator/review-transitions";
    for expected in ["Claimed", "InProgress", "Unclaimed"] {
        let Some(mut e) = start() else { return };
        let mut event = seed_review_activity(&e, Some(expected));
        // Leave slack for slow runners. Exact seconds are tested in review_lifecycle::tests.
        for (age, warning) in [(1700, false), (1800, true), (3500, true)] {
            age_pending_review(&e, age);
            if age == 3500 {
                e.reopen_server(None);
            }
            let (status, pending) = e.post("assigner", path, &event);
            assert_eq!(status, 409, "{pending}");
            assert_eq!(pending["code"], "REVIEW_TIMEOUT_NOT_DUE");
            assert_eq!(pending["review_activity"], expected, "{pending}");
            assert_eq!(pending["warning"], warning);
            assert_eq!(
                e.db()
                    .query_one("SELECT count(*) FROM review_transitions", &[])
                    .unwrap()
                    .get::<_, i64>(0),
                1
            );
        }
        age_pending_review(&e, 3600);
        let (status, expired) = e.post("assigner", path, &event);
        assert_eq!(status, 201, "{expired}");
        assert_eq!(expired["review_activity"], expected);
        assert_eq!(expired["phase"], "TimedOut");
        assert_eq!(expired["replacement_candidate"], true);
        assert!(expired["approved_head"].is_null());
        e.reopen_server(None);
        assert_eq!(e.post("assigner", path, &event), (200, expired));
        assert_eq!(
            assign(&e, "guardrail", "G2", 0, "01-01", SHA1, json!(null)).0,
            409
        );
        assert_eq!(
            assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
            201
        );
        let mut next = event.clone();
        next["event_id"] = json!("expire-g2");
        next["generation"] = json!(1);
        let (status, pending) = e.post("assigner", path, &next);
        assert_eq!(status, 409, "{pending}");
        assert_eq!(pending["review_activity"], "Unclaimed");
        assert_eq!(pending["warning"], false);
        // The same assignment and session were used for two distinct attempts.
        // A reference in the report is a claim, never proof of a current approval.
        let mut late_results = Vec::new();
        for (name, refs, seq) in [
            ("first", vec![1, 1], Some(1)),
            ("second", vec![3, 3], (expected != "Unclaimed").then_some(3)),
            ("mixed", vec![1, 3], None),
            ("missing", vec![], None),
            ("duplicate", vec![1, 1, 1], None),
            ("unknown", vec![7, 7], None),
        ] {
            let id = format!("review-g1-{name}");
            let mut old = report("guardrail", &id, "G1", 0, "01-01", SHA1);
            old["evidence"] = json!(
                refs.iter()
                    .enumerate()
                    .map(|(i, n)| {
                        if i == 1 {
                            format!("ieo-attempt:attempt-G1-{n}")
                        } else {
                            format!("ieo-delivery:D-t-repo-a-guardrail-G1-0-{n}")
                        }
                    })
                    .collect::<Vec<_>>()
            );
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &old).0, 202);
            event["event_id"] = json!(format!("late-g1-{name}"));
            event["action"] = json!("approve");
            event["report_id"] = json!(id);
            event["report_revision"] = json!(1);
            let (status, late) = e.post("assigner", path, &event);
            assert_eq!(status, 201, "{late}");
            assert_eq!(late["outcome"], "preserved_late");
            assert!(late["approved_head"].is_null());
            let wanted = if let Some(seq) = seq {
                let d = format!("D-t-repo-a-guardrail-G1-0-{seq}");
                json!({"status":"matched_claim","delivery_id":d,"attempt_id":format!("attempt-G1-{seq}"),"request_id":format!("request-G1-{seq}"),"session_id":"review-session"})
            } else {
                json!({"status":"unknown"})
            };
            late_results.push((event.clone(), late, wanted));
        }
        e.reopen_server(None);
        for (old, late, wanted) in &late_results {
            assert_eq!(e.post("assigner", path, old), (200, late.clone()));
            assert_eq!(late["attempt_reference"], *wanted, "{old}");
        }
        println!("P07 late activity={expected} cases=6 replay=stable");
        if expected == "InProgress" {
            // A valid replacement can still finish normally.
            full_evidence(&e, SHA1, "p07-current");
            assert_eq!(judge(&e, "before-g2", "01-01").1["outcome"], "not_accepted");
            let current = report("guardrail", "review-g2", "G1", 1, "01-01", SHA1);
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &current).0, 202);
            next["action"] = json!("approve");
            next["event_id"] = json!("approve-g2");
            next["report_id"] = json!("review-g2");
            next["report_revision"] = json!(1);
            let (status, approved) = e.post("assigner", path, &next);
            assert_eq!(status, 201, "{approved}");
            assert_eq!(approved["approved_head"], SHA1);
            assert_eq!(
                judge(&e, "without-pr-ci", "01-01").1["outcome"],
                "not_accepted"
            );
            assert_eq!(evidence(&e, "pr-ci", "ci_run",
                json!({"sha":SHA1,"source_ref":"actions/pr-check","conclusion":"success","pull_request":7})).0, 201);
            assert_eq!(evidence(&e, "pr-merge", "merge",
                json!({"head_sha":SHA1,"merged_sha":MERGE,"source_ref":"pull/merge","pull_request":7})).0, 201);
            assert_eq!(judge(&e, "after-g2", "01-01").1["outcome"], "accepted");
        } else {
            age_pending_review(&e, 3600);
            e.reopen_server(None);
            let (status, stopped) = e.post("assigner", path, &next);
            assert_eq!(status, 201, "{stopped}");
            assert_eq!(stopped["phase"], "Blocked");
            assert_eq!(stopped["replacement_candidate"], false);
            assert!(stopped["approved_head"].is_null());
            e.reopen_server(None);
            assert_eq!(e.post("assigner", path, &next), (200, stopped.clone()));
            next["event_id"] = json!("repeated-expiry");
            assert_eq!(e.post("assigner", path, &next).0, 409);
            let decision = stopped["decision_event_id"]
                .as_str()
                .expect("decision event");
            let row = e
                .db()
                .query_one(
                    "SELECT e.report, e.attributed_sha, o.destination FROM events e
              JOIN outbox o USING(sprint_id,sprint_seq)
              WHERE e.scope_role='coordinator' AND e.report_type='decision_request'",
                    &[],
                )
                .unwrap();
            let doc: serde_json::Value = row.get(0);
            assert_eq!(doc["event_id"], decision);
            assert_eq!(row.get::<_, &str>(1), SHA1);
            assert_eq!(row.get::<_, &str>(2), "client");
            assert_eq!(doc["next_owner"], "user");
            assert_eq!(doc["decision"]["required"], true);
            assert_eq!(doc["resume_condition"], stopped["resume_condition"]);
            assert!(
                doc["resume_condition"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty())
            );
            assert!(
                doc["evidence"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("review-transition:expire-g2"))
            );
            assert!(ieo_report::validate_report(&doc).is_empty());
            println!("P07 timeout decision={decision} outbox=1 replay=stable");
        }
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
        println!(
            "P07 activity={expected} warning=false/true/true restart=true expiry=TimedOut late=preserved_late replacements=1 second={}",
            if expected == "InProgress" {
                "accepted_after_current_evidence"
            } else {
                "blocked"
            }
        );
    }
}

// The deadline query takes max(recorded_at) over all previously opened reviews.
fn age_all_reviews(e: &Env) {
    e.db()
        .batch_execute(
            "ALTER TABLE review_transitions DISABLE TRIGGER review_transitions_append_only;
         UPDATE review_transitions SET recorded_at=clock_timestamp() - interval '61 minutes';
         ALTER TABLE review_transitions ENABLE TRIGGER review_transitions_append_only;",
        )
        .unwrap()
}

#[test]
fn p07_g5_after_replacement_timeout_requires_a_new_candidate() {
    check_timeout_and_ceiling(&[SHA1]);
}

#[test]
fn p07_g5_after_replacement_timeout_also_respects_the_four_review_limit() {
    check_timeout_and_ceiling(&[SHA1, SHA2, SHA3]);
}

// The last original reviewer and the sole replacement both expire without a
// takeover. G5 will supersede the timeout notice in the client's verified view.
fn check_timeout_and_ceiling(heads: &[&str]) {
    let Some(mut e) = start() else { return };
    let ceiling = heads.len() as u64;
    ready_sprint(&e, ceiling);
    let mut event = json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
        "pull_request":7,"assignment_id":"G1"});
    for (i, sha) in heads.iter().enumerate() {
        for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
            let previous = if i == 0 {
                json!(null)
            } else {
                json!({"assignment_id":id,"generation":i-1})
            };
            let issued = assign(&e, role, id, i as u64, "01-01", sha, previous);
            assert_eq!(issued.0, 201, "{issued:?}");
        }
        event["event_id"] = json!(format!("head-{i}"));
        event["head_sha"] = json!(sha);
        event["generation"] = json!(i);
        event["action"] = json!(if i == 0 { "submit" } else { "head_changed" });
        let submit = e.post("assigner", REVIEW, &event);
        assert_eq!(submit.0, 201, "{submit:?}");
    }
    let head = *heads.last().unwrap();
    event["action"] = json!("timeout");
    event["event_id"] = json!("expire-first");
    age_all_reviews(&e);
    let first = e.post("assigner", REVIEW, &event);
    assert_eq!(first.0, 201, "{first:?}");
    assert_eq!(first.1["replacement_candidate"], true);
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-01", head, json!(null)).0,
        201
    );
    event["assignment_id"] = json!("G2");
    event["generation"] = json!(0);
    event["event_id"] = json!("expire-replacement");
    age_all_reviews(&e);
    let (status, timeout) = e.post("assigner", REVIEW, &event);
    assert_eq!(status, 201, "{timeout}");
    assert_eq!(timeout["phase"], "Blocked");
    assert_eq!(timeout["replacement_candidate"], false);
    e.reopen_server(None);
    let excess = |e: &Env| assign(e, "guardrail", "G3", 0, "01-01", head, json!(null));
    let (status, decision) = excess(&e);
    assert_eq!(status, 202, "{decision}");
    assert_eq!(decision["outcome"], "limit_reached");
    assert_eq!(decision["attempts_issued"], ceiling + 1);
    assert_eq!(decision["ceiling"], ceiling);
    let id = decision["decision_event_id"].as_str().unwrap();
    assert_ne!(timeout["decision_event_id"], id);
    let before = e.counts();
    e.reopen_server(None);
    let (status, replay) = excess(&e);
    assert_eq!((status, code(&replay)), (409, "LIMIT_REACHED".into()));
    assert_eq!(e.counts(), before);
    let (status, state) = e.get("alice", "/v0/sprints/POC-01/state");
    assert_eq!(status, 200);
    let notice = state["verified"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["task_id"] == "01-01")
        .unwrap();
    assert_eq!(notice["event_id"], id);
    let queued: serde_json::Value = e
        .db()
        .query_one(
            "SELECT ev.report FROM events ev JOIN outbox o USING(sprint_id,sprint_seq)
         WHERE ev.event_id=$1 AND ev.scope_role='coordinator' AND ev.evidence_level='verified'
           AND ev.report_type='decision_request' AND o.destination='client'",
            &[&id],
        )
        .unwrap()
        .get(0);
    assert_eq!(&queued, notice);
    assert!(ieo_report::validate_report(notice).is_empty());

    let revision = spec("repo-a", 6, ceiling + 1);
    let registered = e.post_k(
        "alice",
        "/v0/sprints?mode=executable",
        "reg-key-r6",
        &revision,
    );
    assert_eq!(registered.0, 201, "{registered:?}");
    let reviewed = e.post(
        "bob",
        "/v0/sprints/POC-01/revisions/6/semantic-review",
        &json!({"decision":"passed","reason":"fixture","digest":revision["digest"]}),
    );
    assert_eq!(reviewed.0, 201, "{reviewed:?}");
    let issue = |sha: &str| {
        e.post(
            "assigner",
            "/v0/coordinator/assignments",
            &json!({
        "repo_id":"repo-a","role":"guardrail","assignment_id":"G3","generation":0,
        "sprint_id":"POC-01","sprint_revision":6,"task_id":"01-01",
        "target_sha":sha,"expected_current":null}),
        )
    };
    let before = e.counts();
    let (status, blocked) = issue(head);
    assert_eq!(
        (status, code(&blocked)),
        (409, "OWNERSHIP_CONFLICT".into()),
        "{blocked}"
    );
    assert_eq!(e.counts(), before);
    let row = e
        .db()
        .query_one(
            "SELECT issued, (SELECT count(*) FROM assignment_heads WHERE role='guardrail'),
            (SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'),
            (SELECT count(*) FROM events WHERE event_id=$1),
            (SELECT count(*) FROM assignments WHERE assignment_id='G3')
         FROM task_attempts WHERE role='guardrail'",
            &[&id],
        )
        .unwrap();
    assert_eq!(
        (0..5).map(|i| row.get::<_, i64>(i)).collect::<Vec<_>>(),
        [ceiling as i64 + 1, 0, 1, 1, 0]
    );
    println!(
        "P07 R8 ceiling={ceiling} expired=2 active=0 replacements=1 G5=202 replay=409 event={id} outbox=1 raised_same={status} options={} resume={}",
        notice["decision"]["options"], notice["resume_condition"]
    );

    // An increased ceiling alone is insufficient even for a different SHA.
    let next = "4444444444444444444444444444444444444444";
    let dev = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
        "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":ceiling,
        "sprint_id":"POC-01","sprint_revision":6,"task_id":"01-01","target_sha":next,
        "expected_current":{"assignment_id":"D1","generation":ceiling-1}}),
    );
    assert_eq!(dev.0, 201, "{dev:?}");
    assert_eq!(issue(next).0, 409);
    event["action"] = json!("invalidate");
    event["head_sha"] = json!(next);
    event["event_id"] = json!("changed");
    let invalidated = e.post("assigner", REVIEW, &event);
    assert_eq!(invalidated.0, 201, "{invalidated:?}");
    assert_eq!(issue(head).0, 409);
    let new = issue(next);
    assert_eq!(new.0, if ceiling == 1 { 201 } else { 409 }, "{new:?}");
    println!(
        "P07 R8 new_before_invalidation=409 old_after_invalidation=409 new_after_invalidation={}",
        new.0
    );

    assert_eq!(notice["decision"]["question"], notice["body"]["question"]);
    assert_eq!(notice["decision"]["default_action"], "정지 유지");
    let options = notice["body"]["options"].as_array().unwrap();
    assert_eq!(options.len(), 2);
    for (i, opt) in options.iter().enumerate() {
        let text = format!(
            "{}: {}",
            opt["label"].as_str().unwrap(),
            opt["impact"].as_str().unwrap()
        );
        assert_eq!(notice["decision"]["options"][i], text);
        assert!(
            !text.contains("상한 변경 후 재개") && !text.contains("유지된다"),
            "{text}"
        );
    }
    let stop = options[0]["impact"].as_str().unwrap();
    assert!(
        stop.contains("회수") && stop.contains("동일 후보"),
        "{stop}"
    );
    for msg in [&options[1]["impact"], &notice["resume_condition"]] {
        let s = msg.as_str().unwrap();
        for term in ["상한", "동일 후보", "개발 head", "무효화", "예산"] {
            assert!(s.contains(term), "{s}");
        }
        if ceiling == 3 {
            assert!(s.contains("검토 정책") && s.contains("별도 승인"), "{s}");
        }
    }
}

#[test]
fn timeout_fences_the_old_assignment_and_replacement_is_spent_once() {
    let Some(mut e) = start() else { return };
    ready_sprint(&e, 3);
    assert_eq!(
        assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    let path = "/v0/coordinator/review-transitions";
    let mut event = json!({"event_id":"submit","repo_id":"repo-a","sprint_id":"POC-01",
        "task_id":"01-01","pull_request":7,"head_sha":SHA1,"assignment_id":"G1","generation":0,"action":"submit"});
    assert_eq!(e.post("assigner", path, &event).0, 201);
    event["event_id"] = json!("timeout-1");
    event["action"] = json!("timeout");
    assert_eq!(e.post("assigner", path, &event).0, 409);

    age_all_reviews(&e);
    let (status, timed_out) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{timed_out}");
    assert_eq!(timed_out["replacement_candidate"], true);
    assert_eq!(e.post("assigner", path, &event), (200, timed_out));
    assert_eq!(
        e.db()
            .query_one(
                "SELECT count(*) FROM assignment_heads WHERE role='guardrail'",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
        0
    );

    let (status, wrong) = assign(&e, "guardrail", "WRONG", 0, "01-01", SHA2, json!(null));
    assert_eq!(status, 409, "{wrong}");
    let active = e
        .db()
        .query_one(
            "SELECT count(*) FROM assignment_heads WHERE role='guardrail'",
            &[],
        )
        .unwrap()
        .get::<_, i64>(0);
    assert_eq!(active, 0);
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    // A direct issuance must not bypass the active replacement before expiry.
    for candidate in [SHA1, SHA2] {
        let (status, denied) = assign(
            &e,
            "guardrail",
            "G3",
            0,
            "01-01",
            candidate,
            json!({"assignment_id":"G2","generation":0}),
        );
        assert_eq!(status, 409, "{denied}");
        assert_eq!(code(&denied), "OWNERSHIP_CONFLICT");
    }
    event["event_id"] = json!("replacement");
    event["assignment_id"] = json!("G2");
    event["action"] = json!("replace");
    let (status, replaced) = e.post("assigner", path, &event);
    assert_eq!(status, 409, "{replaced}");
    assert_eq!(replaced["code"], "REVIEW_REPLACEMENT_REQUIRES_ASSIGNMENT");
    age_all_reviews(&e);
    event["event_id"] = json!("timeout-2");
    event["action"] = json!("timeout");
    let (status, blocked) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{blocked}");
    assert_eq!(blocked["phase"], "Blocked");
    assert_eq!(blocked["replacement_candidate"], false);
    println!(
        "P07 decision after second timeout = {}",
        blocked["decision_event_id"]
    );
    e.reopen_server(None);
    for head in [SHA1, SHA2] {
        let (status, refusal) = assign(&e, "guardrail", "G3", 0, "01-01", head, json!(null));
        assert_eq!(status, 409, "{refusal}");
        assert_eq!(code(&refusal), "OWNERSHIP_CONFLICT");
    }
    let req = json!({"request_id":"repro-g3","repo_id":"repo-a","assignment_id":"G3",
        "generation":0,"target_sha":SHA1,"bundle_digest":"a".repeat(64),
        "command":["cargo","test"],"expected":"test fails on the bug"});
    let (status, rejected) = e.post("gr-a", "/v0/agent/repro-requests", &req);
    assert_eq!(status, 409);
    assert_eq!(code(&rejected), "STALE_ASSIGNMENT");
    let unissued = report("guardrail", "unissued", "G3", 0, "01-01", SHA1);
    assert_eq!(
        code(&e.post("gr-a", "/v0/agent/reports", &unissued).1),
        "STALE_ASSIGNMENT"
    );
    let row = e
        .db()
        .query_one(
            "SELECT issued,
             (SELECT count(*) FROM assignment_heads WHERE role='guardrail'),
             (SELECT count(*) FROM assignments WHERE role='guardrail'),
             (SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'),
             (SELECT count(*) FROM repro_requests)
             FROM task_attempts WHERE role='guardrail'",
            &[],
        )
        .unwrap();
    assert_eq!(
        (0..5).map(|i| row.get::<_, i64>(i)).collect::<Vec<_>>(),
        [2, 0, 2, 1, 0]
    );
    println!("P07 after second timeout issued=2 active=0 replacements=1 G3=409");

    assert_eq!(
        assign(
            &e,
            "development",
            "D1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(
        assign(&e, "guardrail", "G3", 0, "01-01", SHA2, json!(null)).0,
        409
    );
    event["event_id"] = json!("new-head");
    event["head_sha"] = json!(SHA2);
    event["action"] = json!("invalidate");
    assert_eq!(e.post("assigner", path, &event).0, 201);
    // B was invalidated, then C arrived before any new reviewer took over.
    assert_eq!(
        assign(
            &e,
            "development",
            "D1",
            2,
            "01-01",
            SHA3,
            json!({"assignment_id":"D1","generation":1})
        )
        .0,
        201
    );
    assert_eq!(
        assign(&e, "guardrail", "G3", 0, "01-01", SHA3, json!(null)).0,
        409
    );
    event["head_sha"] = json!(SHA3);
    event["event_id"] = json!("third-head");
    let (status, invalidated) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{invalidated}");
    assert_eq!(invalidated["unauthorized_head_change"], true);
    e.reopen_server(None);
    assert_eq!(e.post("assigner", path, &event), (200, invalidated));
    for previous in [SHA1, SHA2] {
        assert_eq!(
            assign(&e, "guardrail", "G3", 0, "01-01", previous, json!(null)).0,
            409
        );
    }
    assert_eq!(
        assign(&e, "guardrail", "G3", 0, "01-01", SHA3, json!(null)).0,
        201
    );
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G4",
            0,
            "01-01",
            SHA1,
            json!({"assignment_id":"G3","generation":0})
        )
        .0,
        409
    );
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G4",
            0,
            "01-01",
            SHA3,
            json!({"assignment_id":"G3","generation":0})
        )
        .0,
        409
    );
    event["event_id"] = json!("new-review");
    event["assignment_id"] = json!("G3");
    event["action"] = json!("reassign");
    let (status, new_review) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{new_review}");
    assert_eq!(new_review["phase"], "Pending");
    assert_eq!(new_review["unauthorized_head_change"], true);
    println!("P07 consecutive heads A,B refused C assigned unauthorized=true");
    age_all_reviews(&e);
    event["event_id"] = json!("new-head-timeout");
    event["action"] = json!("timeout");
    let (status, timed_out) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{timed_out}");
    assert_eq!(timed_out["replacement_candidate"], false);
    assert_eq!(timed_out["phase"], "Blocked");
}

#[test]
fn timed_out_review_can_invalidate_and_reassign_a_new_head() {
    let Some(e) = start() else { return };
    ready_sprint(&e, 3);
    assert_eq!(
        assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    let path = "/v0/coordinator/review-transitions";
    let mut event = json!({"event_id":"submit","repo_id":"repo-a","sprint_id":"POC-01",
        "task_id":"01-01","head_sha":SHA1,"pull_request":7,"assignment_id":"G1","generation":0,"action":"submit"});
    assert_eq!(e.post("assigner", path, &event).0, 201);
    e.db()
        .batch_execute(
            "ALTER TABLE review_transitions DISABLE TRIGGER review_transitions_append_only;
         UPDATE review_transitions SET recorded_at=clock_timestamp() - interval '61 minutes';
         ALTER TABLE review_transitions ENABLE TRIGGER review_transitions_append_only;",
        )
        .unwrap();
    event["event_id"] = json!("expired");
    event["action"] = json!("timeout");
    assert_eq!(e.post("assigner", path, &event).0, 201);

    let late_report = report("guardrail", "expired-claim", "G1", 0, "01-01", SHA1);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &late_report).0, 202);
    event["event_id"] = json!("late");
    event["action"] = json!("approve");
    event["report_id"] = json!("expired-claim");
    event["report_revision"] = json!(1);
    let (status, late) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{late}");
    assert_eq!(late["outcome"], "preserved_late");
    assert!(late["approved_head"].is_null());

    assert_eq!(
        assign(
            &e,
            "development",
            "D1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    event.as_object_mut().unwrap().remove("report_id");
    event.as_object_mut().unwrap().remove("report_revision");
    event["head_sha"] = json!(SHA2);
    event["event_id"] = json!("changed");
    event["action"] = json!("invalidate");
    let (status, invalidated) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{invalidated}");
    assert_eq!(invalidated["phase"], "Blocked");
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-01", SHA2, json!(null)).0,
        201
    );
    event["event_id"] = json!("new");
    event["action"] = json!("reassign");
    event["assignment_id"] = json!("G2");
    let (status, assigned) = e.post("assigner", path, &event);
    assert_eq!(status, 201, "{assigned}");
    assert_eq!(assigned["phase"], "Pending");
    assert_eq!(assigned["unauthorized_head_change"], true);
}

#[test]
fn p07_pending_review_fences_fast_forward_and_forced_head_changes() {
    if base_config().is_none() {
        return;
    }
    for force in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let dev = temp.path().join("dev");
        let bare = temp.path().join("remote");
        std::fs::create_dir(&dev).unwrap();
        std::fs::create_dir(&bare).unwrap();
        let remote = bare.to_str().unwrap();
        let branch = "refs/heads/topic/p07";
        fixture_git(&bare, &["init", "--bare"]);
        fixture_git(&dev, &["init", "-b", "topic/p07"]);
        fixture_git(&dev, &["commit", "--allow-empty", "-m", "base"]);
        fixture_git(&dev, &["commit", "--allow-empty", "-m", "under review"]);
        let before = fixture_git(&dev, &["rev-parse", "HEAD"]);
        fixture_git(&dev, &["push", remote, branch]);

        let receiver = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let token = temp.path().join("fixture-token");
        std::fs::write(&token, "p07-fixture").unwrap();
        let config = ieo_coord::github_write::Config::loopback(
            receiver.server_addr().to_ip().unwrap().port(),
            json!({"repo-a":{"repository":"example/fixture","push_token_file":token,
                "merge_token_file":token,"required_checks":["fixture/check"]}}),
            bare.clone(),
        );
        let mut e = start_with_github(Some(config.clone())).unwrap();
        ready_sprint(&e, 3);
        let development = |generation, target: &str, expected| {
            let result = e.post("assigner", "/v0/coordinator/assignments", &json!({
                "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":generation,
                "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":target,
                "expected_current":expected,"branch_ref":branch}));
            assert_eq!(result.0, 201, "{}", result.1);
        };
        development(0, &before, json!(null));
        assert_eq!(
            assign(&e, "guardrail", "G1", 0, "01-01", &before, json!(null)).0,
            201
        );
        let path = "/v0/coordinator/review-transitions";
        let mut event = json!({"event_id":"submit","repo_id":"repo-a","sprint_id":"POC-01",
            "task_id":"01-01","pull_request":7,"head_sha":before,"assignment_id":"G1","generation":0,"action":"submit"});
        assert_eq!(e.post("assigner", path, &event).0, 201);
        if force {
            fixture_git(&dev, &["switch", "--detach", "HEAD^"]);
        }
        fixture_git(
            &dev,
            &["commit", "--allow-empty", "-m", "unapproved change"],
        );
        let candidate = fixture_git(&dev, &["rev-parse", "HEAD"]);
        let mut write = json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
            "pull_request":7,"assignment_id":"D1","generation":0,"head_sha":candidate});
        let denied = e.post_k(
            "dev-a",
            "/v0/coordinator/github/push",
            "pending-push",
            &write,
        );
        assert_eq!(denied.0, 409);
        assert!(denied.1.to_string().contains("GITHUB_PUSH_DENIED"));
        assert_eq!(fixture_git(&bare, &["rev-parse", branch]), before);

        // Inject a change outside the writer, only into this disposable local remote.
        let parent = fixture_git(&dev, &["rev-parse", "HEAD^"]);
        assert_eq!(parent != before, force);
        let refspec = format!("{}HEAD:{branch}", if force { "+" } else { "" });
        fixture_git(&dev, &["push", remote, &refspec]);
        let after = fixture_git(&bare, &["rev-parse", branch]);
        assert_eq!(after, candidate);
        assert_ne!(before, after);
        development(1, &after, json!({"assignment_id":"D1","generation":0}));
        let mut stale = event.clone();
        let old_report = r10_claim("early-rejection", "G1", 0, &before, 1, true);
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &old_report).0, 202);
        stale["event_id"] = json!("reject-before-invalidation");
        stale["report_id"] = json!("early-rejection");
        stale["report_revision"] = json!(1);
        stale["action"] = json!("reject");
        let late = e.post("assigner", path, &stale);
        assert_eq!(late.1["outcome"], "preserved_late", "{late:?}");
        assert_eq!(late.1["developer_push_allowed"], false);
        let mut blocked_write = write.clone();
        blocked_write["generation"] = json!(1);
        let blocked_reply = e.post_k(
            "dev-a",
            "/v0/coordinator/github/push",
            "gap-push",
            &blocked_write,
        );
        assert_eq!(blocked_reply.0, 409, "{blocked_reply:?}");
        assert!(blocked_reply.1.to_string().contains("GITHUB_PUSH_DENIED"));
        assert_eq!(
            e.db()
                .query_one("SELECT count(*) FROM github_write_intents", &[])
                .unwrap()
                .get::<_, i64>(0),
            0
        );
        println!("P07 R10-1 force={force} late=preserved_late gap_push=409 intents=0");
        event["action"] = json!("invalidate");
        event["event_id"] = json!("invalidate");
        event["head_sha"] = json!(after);
        let blocked = e.post("assigner", path, &event);
        assert_eq!(blocked.0, 201, "{}", blocked.1);
        assert_eq!(blocked.1["phase"], "Blocked");
        assert_eq!(blocked.1["unauthorized_head_change"], true);
        e.reopen_github_server(config.clone());
        let repro = json!({"request_id":"p07-repro-1","repo_id":"repo-a","assignment_id":"G1","generation":0,
            "target_sha":before,"bundle_digest":"a".repeat(64),"command":["cargo","test"],"expected":"old"});
        let (status, denied) = e.post("gr-a", "/v0/agent/repro-requests", &repro);
        assert_eq!(status, 409, "{denied}");
        assert_eq!(code(&denied), "STALE_ASSIGNMENT");
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM assignment_heads WHERE role='guardrail'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            0
        );
        assert_eq!(
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &report("guardrail", "in-gap", "G1", 0, "01-01", &before)
            )
            .0,
            202
        );
        let mut gap = event.clone();
        gap["head_sha"] = json!(before);
        gap["event_id"] = json!("gap");
        gap["action"] = json!("approve");
        gap["report_id"] = json!("in-gap");
        gap["report_revision"] = json!(1);
        assert_eq!(
            e.post("assigner", path, &gap).1["outcome"],
            "preserved_late"
        );
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT disposition FROM events WHERE event_id='in-gap'",
                    &[]
                )
                .unwrap()
                .get::<_, &str>(0),
            "preserved_late"
        );
        assert_eq!(
            assign(&e, "guardrail", "G2", 0, "01-01", &after, json!(null)).0,
            201
        );
        println!(
            "P07 invalidation gap force={force} repro=409 previous_head=0 old_report=preserved_late"
        );
        event["action"] = json!("reassign");
        event["event_id"] = json!("reassigned");
        event["assignment_id"] = json!("G2");
        assert_eq!(e.post("assigner", path, &event).1["phase"], "Pending");
        e.reopen_github_server(config);
        write["generation"] = json!(1);
        for (id, head, aid) in [("late", &before, "G1"), ("current", &after, "G2")] {
            let claim = report("guardrail", id, aid, 0, "01-01", head);
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
            event["action"] = json!("approve");
            event["event_id"] = json!(id);
            event["assignment_id"] = json!(aid);
            event["head_sha"] = json!(head);
            event["report_id"] = json!(id);
            event["report_revision"] = json!(1);
            let (status, result) = e.post("assigner", path, &event);
            assert_eq!(status, 201, "{result}");
            assert_eq!(
                result["outcome"],
                if id == "late" {
                    "preserved_late"
                } else {
                    "recorded"
                }
            );
            assert_eq!(result["unauthorized_head_change"], true);
            assert!(result["approved_head"].is_null());
            assert_eq!(evidence(&e,&format!("ci-{id}"),"ci_run",
                json!({"sha":head,"conclusion":"success","pull_request":7,"source_ref":"fixture/check"})).0,201);
            write["head_sha"] = json!(head);
            let denied = e.post_k("judge", "/v0/coordinator/github/merge", id, &write);
            assert_eq!(denied.0, 409);
            assert!(denied.1.to_string().contains("GITHUB_MERGE_DENIED"));
        }
        assert_eq!(
            e.db()
                .query_one("SELECT count(*) FROM github_write_intents", &[])
                .unwrap()
                .get::<_, i64>(0),
            0
        );
        assert!(receiver.try_recv().unwrap().is_none());
        assert_eq!(fixture_git(&bare, &["rev-parse", branch]), after);
        println!(
            "P07 force={force} before={before} after={after} push=409 invalidated=G1/0 reissued=G2/0 restart=true late=preserved_late old_merge=409 current_merge=409 intents=0 remote_http=0"
        );
    }
}

fn fixture_git(dir: &std::path::Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn p06_complete_independent_repo(e: &Env) -> String {
    let mut isolated = spec("repo-b", 1, 3);
    isolated["sprint_id"] = json!("P06-B");
    isolated["tasks"] = json!([isolated["tasks"][0]]);
    isolated["tasks"][0]["task_id"] = json!("00-02");
    isolated["digest"] = json!(ieo_spec::spec_digest(&isolated));
    let (status, response) = e.post_k(
        "carol",
        "/v0/sprints?mode=executable",
        "p06-b-register",
        &isolated,
    );
    assert_eq!(status, 201, "{response}");
    let (status, response) = e.post("p06-reviewer-b", "/v0/sprints/P06-B/revisions/1/semantic-review",
        &json!({"decision":"passed","reason":"independent repo fixture","digest":isolated["digest"]}));
    assert_eq!(status, 201, "{response}");
    let (status, response) = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({"repo_id":"repo-b","role":"development","assignment_id":"P06-B1","generation":0,
                "sprint_id":"P06-B","sprint_revision":1,"task_id":"00-02","target_sha":SHA3,
                "expected_current":null}),
    );
    assert_eq!(status, 201, "{response}");
    for (id, kind, body) in [
        (
            "ci",
            "ci_run",
            json!({"sha":SHA3,"conclusion":"success","source_ref":"fixture/b-ci"}),
        ),
        (
            "review",
            "review",
            json!({"sha":SHA3,"reviewer":"b-reviewer","author":"b-developer",
             "state":"approved","source_ref":"fixture/b-review"}),
        ),
        (
            "merge",
            "merge",
            json!({"head_sha":SHA3,"merged_sha":MERGE,"source_ref":"fixture/b-pr"}),
        ),
        (
            "main",
            "main_ci",
            json!({"sha":MERGE,"conclusion":"success","source_ref":"fixture/b-main"}),
        ),
        (
            "output",
            "output",
            json!({"sha":SHA3,"task_id":"00-02","artifact_id":"01-01-output","ref":"fixture/b-output"}),
        ),
        (
            "followups",
            "followups",
            json!({"sha":MERGE,"task_id":"00-02","accepted":true,"ref":"fixture/b-followups"}),
        ),
    ] {
        let mut body = body;
        body["repo_id"] = json!("repo-b");
        let (status, response) = evidence(e, &format!("p06-b-{id}"), kind, body);
        assert_eq!(status, 201, "{response}");
    }
    let (status, verdict) = e.post(
        "judge",
        "/v0/coordinator/judgments",
        &json!({
        "repo_id":"repo-b","sprint_id":"P06-B","task_id":"00-02","judgment_id":"p06-b-done"}),
    );
    assert_eq!(status, 201, "{verdict}");
    assert_eq!(verdict["outcome"], "accepted", "{verdict}");
    verdict["event_id"].as_str().unwrap().to_owned()
}

#[test]
fn github_correction_transfers_new_objects_and_reconciles_lost_push_and_merge() {
    exercise_correction_and_merge(false);
}

#[test]
fn p07_r14_rejected_merge_fences_future_requests_after_restart() {
    exercise_correction_and_merge(true);
}

// Independent approvals and receiver journals. The normal P06 control
// must never reuse an approval already refused by a competing head.
fn exercise_correction_and_merge(head_race: bool) {
    exercise_github_write(head_race, None);
}

#[test]
fn p07_r16_push_confirmation_retires_review_before_reassignment() {
    for lost in [false, true] {
        exercise_github_write(false, Some(lost));
    }
}

fn exercise_github_write(head_race: bool, push_only: Option<bool>) {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    if base_config().is_none() {
        return;
    }
    let files = tempfile::tempdir().unwrap();
    let dev = files.path().join("developer");
    let remote = files.path().join("remote");
    std::fs::create_dir(&dev).unwrap();
    std::fs::create_dir(&remote).unwrap();
    fixture_git(&dev, &["init", "-b", "topic/test"]);
    fixture_git(&dev, &["commit", "--allow-empty", "-m", "base"]);
    let old = fixture_git(&dev, &["rev-parse", "HEAD"]);
    fixture_git(&remote, &["init", "--bare"]);
    fixture_git(
        &dev,
        &[
            "push",
            remote.to_str().unwrap(),
            "HEAD:refs/heads/topic/test",
        ],
    );
    std::fs::write(dev.join("correction.txt"), "new correction\n").unwrap();
    fixture_git(&dev, &["add", "correction.txt"]);
    fixture_git(&dev, &["commit", "-m", "correction"]);
    let sha = fixture_git(&dev, &["rev-parse", "HEAD"]);
    let absent = std::process::Command::new("git")
        .current_dir(&remote)
        .args(["cat-file", "-e", &sha])
        .output()
        .unwrap();
    assert!(!absent.status.success());
    for name in ["pre-receive", "post-receive"] {
        let hook = remote.join("hooks").join(name);
        std::fs::write(&hook, format!("#!/bin/sh\ncat >>p06-{name}\n")).unwrap();
        std::fs::set_permissions(hook, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let hook_rows = |name: &str| {
        let path = remote.join(format!("p06-{name}"));
        if !path.exists() {
            return Vec::new();
        }
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let token = files.path().join("token");
    let bundle = files.path().join("candidate.bundle");
    std::fs::write(&token, "fixture-only").unwrap();
    fixture_git(
        &dev,
        &["bundle", "create", bundle.to_str().unwrap(), "HEAD"],
    );

    let fixture = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let fixture = Arc::new(fixture);
    let receiver_control = fixture.clone();
    let port = fixture.server_addr().to_ip().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let requests = Arc::clone(&seen);
    let fixture_repo = remote.clone();
    let merge_journal = files.path().join("receiver-effects.jsonl");
    let receiver_journal = merge_journal.clone();
    let authority = files.path().join("authority");
    let receiver_authority = authority.clone();
    let old_fixture_head = old.clone();
    let worker = std::thread::spawn(move || {
        let mut merge_calls = 0;
        let mut commit_reads = 0;
        let calls = match push_only {
            Some(false) => 1,
            Some(true) => 4,
            None => 15,
        };
        for index in 0..calls {
            let Some(mut req) = fixture.recv_timeout(Duration::from_secs(12)).unwrap() else {
                assert!(head_race && merge_calls > 0);
                return;
            };
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body).unwrap();
            requests.lock().unwrap().push((
                req.method().as_str().to_owned(),
                req.url().to_owned(),
                serde_json::from_str::<serde_json::Value>(&body).unwrap_or(serde_json::Value::Null),
            ));
            let current = fixture_git(&fixture_repo, &["rev-parse", "refs/heads/topic/test"]);
            let (status, response) = match (req.method().as_str(), req.url()) {
                ("GET", "/repos/example/fixture/pulls/7") => (
                    200,
                    json!({
                    "state":if !head_race && merge_calls == 1 {"closed"} else {"open"},
                    "merged":!head_race && merge_calls == 1,"merge_commit_sha":MERGE,
                    "head":{"ref":"topic/test","sha":if index == 1 { &old_fixture_head } else { &current },
                            "repo":{"full_name":"example/fixture"}},
                    "base":{"ref":"main","repo":{"full_name":"example/fixture"}}}),
                ),
                ("GET", "/repos/example/fixture/git/ref/heads/topic/test") => (
                    200,
                    json!({"ref":"refs/heads/topic/test","object":{"sha":current}}),
                ),
                (
                    "GET",
                    "/repos/example/fixture/compare/4444444444444444444444444444444444444444...main",
                ) => (200, json!({"status":"ahead","base_commit":{"sha":MERGE}})),
                (
                    "GET",
                    "/repos/example/fixture/git/commits/4444444444444444444444444444444444444444",
                ) => {
                    commit_reads += 1;
                    match commit_reads {
                        1 => (404, json!({})),
                        _ => (
                            200,
                            json!({"sha":MERGE,"parents":[{"sha":"5555555555555555555555555555555555555555"},
                                {"sha":if !receiver_authority.exists() { &old_fixture_head } else { &current }}]}),
                        ),
                    }
                }
                ("PUT", "/repos/example/fixture/pulls/7/merge") => {
                    merge_calls += 1;
                    if head_race && merge_calls == 1 {
                        // Move the fixture ref after the PR read and before the server
                        // compares the request's approved SHA with the actual head.
                        fixture_git(
                            &fixture_repo,
                            &[
                                "update-ref",
                                "refs/heads/topic/test",
                                &old_fixture_head,
                                &current,
                            ],
                        );
                        let changed =
                            fixture_git(&fixture_repo, &["rev-parse", "refs/heads/topic/test"]);
                        let payload: serde_json::Value = serde_json::from_str(&body).unwrap();
                        assert_eq!(payload["sha"], current);
                        assert_ne!(payload["sha"], changed);
                        assert!(!receiver_journal.exists());
                        println!(
                            "P07 case=head-race approved_sha={current} actual_head={changed} successful_merges=0"
                        );
                        // Even an immediate return to the approved SHA cannot restore authority.
                        fixture_git(
                            &fixture_repo,
                            &["update-ref", "refs/heads/topic/test", &current, &changed],
                        );
                        (409, json!({"message":"Head branch was modified"}))
                    } else {
                        // Record the receiver effect durably, then close before writing HTTP.
                        let mut journal = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(&receiver_journal)
                            .unwrap();
                        writeln!(
                            journal,
                            "{}",
                            json!({"pr":7,"head_sha":current,"merged_sha":MERGE})
                        )
                        .unwrap();
                        journal.sync_all().unwrap();
                        drop(req.into_writer());
                        continue;
                    }
                }
                _ => (500, json!({})),
            };
            req.respond(
                tiny_http::Response::from_string(response.to_string()).with_status_code(status),
            )
            .unwrap();
        }
    });
    let config = ieo_coord::github_write::Config::loopback(
        port,
        json!({
            "repo-a":{"repository":"example/fixture","push_token_file":token,"merge_token_file":token,
                "push_bundle_file":bundle,"required_checks":["fixture/check"]}
        }),
        remote.clone(),
    );
    let mut e = start_with_github(Some(config.clone())).unwrap();
    let spec = ready_sprint(&e, 3);
    let development = |e: &Env, generation, target: &str, expected| {
        e.post(
            "assigner",
            "/v0/coordinator/assignments",
            &json!({
            "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":generation,
            "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":target,
            "expected_current":expected,"branch_ref":"refs/heads/topic/test"}),
        )
    };
    assert_eq!(development(&e, 0, &old, json!(null)).0, 201);
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", &old, json!(null)).0,
        201
    );
    let transition = "/v0/coordinator/review-transitions";
    let mut event = json!({"event_id":"submit","repo_id":"repo-a","sprint_id":"POC-01",
        "task_id":"01-01","head_sha":old,"pull_request":7,"assignment_id":"G1","generation":0,"action":"submit"});
    assert_eq!(e.post("assigner", transition, &event).0, 201);
    let mut write = json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":sha,
        "pull_request":7,"assignment_id":"D1","generation":0});
    let push = "/v0/coordinator/github/push";
    let merge = "/v0/coordinator/github/merge";
    let reconcile = "/v0/coordinator/github/reconcile";
    assert_eq!(e.post_k("gr-a", push, "unauthorized", &write).0, 403);
    assert_eq!(e.post_k("dev-a", push, "pending", &write).0, 409);

    let mut rejection = report("guardrail", "reject-claim", "G1", 0, "01-01", &old);
    rejection["body"]["verdict"] = json!("reject");
    rejection["body"]["findings"] = json!([{"finding_id":"F1","violated_condition":"fixture",
        "reproduction":{"command":"fixture","input":"fixture"},"expected":"yes","actual":"no",
        "severity":"P2","confidence":"reproduced","original_log_ref":"logs/1.txt"}]);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &rejection).0, 202);
    event["event_id"] = json!("rejected");
    event["action"] = json!("reject");
    event["report_id"] = json!("reject-claim");
    event["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", transition, &event).0, 201);

    // Round one: a removed credential is observed before an intent or a remote write.
    std::fs::remove_file(&token).unwrap();
    let (status, refusal) = e.post_k("dev-a", push, "correction", &write);
    assert_eq!(status, 503, "{refusal}");
    assert_eq!(refusal["code"], "GITHUB_WRITE_DISABLED");
    assert!(seen.lock().unwrap().is_empty());
    assert!(hook_rows("pre-receive").is_empty());
    assert!(hook_rows("post-receive").is_empty());
    assert_eq!(
        e.db()
            .query_one(
                "SELECT count(*) FROM github_write_intents WHERE request_id='correction'",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
        0
    );
    println!("P06 request=correction credential_unavailable received=0 applied=0 intents=0");
    std::fs::write(&token, "fixture-restored").unwrap();

    if let Some(lost) = push_only {
        assert_eq!(r16_queue(&e, "before-push", 0, &old).0, 202);
        if !lost {
            let got = e.post_k("dev-a", push, "correction", &write);
            assert_eq!(got.1["outcome"], "pushed", "{got:?}");
            worker.join().unwrap();
            e.reopen_github_server(config);
            r16_verify_push(&e, &old, &sha, lost);
            return;
        }
    }
    // Crash boundary: Git receives the new commit, but the durable result update fails.
    e.db()
        .batch_execute(
            "CREATE FUNCTION lose_push_receipt() RETURNS trigger LANGUAGE plpgsql AS
         $$ BEGIN RAISE EXCEPTION 'fixture lost result'; END; $$;
         CREATE TRIGGER lose_push_receipt BEFORE UPDATE ON github_write_intents
         FOR EACH ROW WHEN (OLD.request_id='correction') EXECUTE FUNCTION lose_push_receipt();",
        )
        .unwrap();
    assert_eq!(e.post_k("dev-a", push, "correction", &write).0, 500);
    assert_eq!(
        fixture_git(&remote, &["rev-parse", "refs/heads/topic/test"]),
        sha
    );
    assert_eq!(
        fixture_git(&remote, &["show", "refs/heads/topic/test:correction.txt"]),
        "new correction"
    );
    assert_eq!(e.post_k("dev-a", push, "other-key", &write).0, 409);
    e.db()
        .batch_execute("DROP TRIGGER lose_push_receipt ON github_write_intents")
        .unwrap();
    e.reopen_github_server(config.clone());
    let push_intent = json!({"repo_id":"repo-a","request_id":"correction"});
    assert_eq!(e.post("judge", reconcile, &push_intent).0, 202);
    let (status, confirmed) = e.post("judge", reconcile, &push_intent);
    assert_eq!(status, 200, "{confirmed}");
    assert_eq!(confirmed["outcome"], "pushed");
    assert_eq!(confirmed["reconciled"], true);
    if let Some(lost) = push_only {
        worker.join().unwrap();
        e.reopen_github_server(config);
        r16_verify_push(&e, &old, &sha, lost);
        return;
    }
    let effect = format!("{old} {sha} refs/heads/topic/test");
    assert_eq!(hook_rows("pre-receive"), std::slice::from_ref(&effect));
    assert_eq!(hook_rows("post-receive"), [effect.as_str()]);
    println!("P06 request=correction credential_restored received=1 applied=1 receiver={effect}");
    assert_eq!(e.post("judge", reconcile, &push_intent).1, confirmed);
    assert_eq!(e.post_k("dev-a", push, "correction", &write).1, confirmed);
    assert_eq!(
        e.post_k("dev-a", push, "duplicate-new-key", &write).1,
        confirmed
    );

    for (caller, key, body) in [
        ("dev-a-other", "different-principal", write.clone()),
        ("dev-a", "different-assignment", {
            let mut body = write.clone();
            body["assignment_id"] = json!("other-assignment");
            body
        }),
        ("dev-a", "different-generation", {
            let mut body = write.clone();
            body["generation"] = json!(1);
            body
        }),
    ] {
        let (status, rejected) = e.post_k(caller, push, key, &body);
        assert_eq!(status, 409, "{rejected}");
        assert!(
            rejected
                .to_string()
                .contains("GITHUB_WRITE_RECEIPT_MISMATCH")
        );
    }

    assert_eq!(
        development(&e, 1, &sha, json!({"assignment_id":"D1","generation":0})).0,
        201
    );
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G2",
            0,
            "01-01",
            &sha,
            json!({"assignment_id":"G1","generation":0})
        )
        .0,
        201
    );
    write["generation"] = json!(1);
    event["event_id"] = json!("submit-correction");
    event["assignment_id"] = json!("G2");
    event["head_sha"] = json!(sha);
    event["action"] = json!("submit");
    event.as_object_mut().unwrap().remove("report_id");
    event.as_object_mut().unwrap().remove("report_revision");
    assert_eq!(e.post("assigner", transition, &event).0, 201);
    assert_eq!(e.post_k("dev-a", push, "pending-new", &write).0, 409);
    assert_eq!(e.post_k("judge", merge, "before-approval", &write).0, 409);
    assert_eq!(
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &report("guardrail", "approved-claim", "G2", 0, "01-01", &sha)
        )
        .0,
        202
    );
    event["event_id"] = json!("approval");
    event["action"] = json!("approve");
    event["report_id"] = json!("approved-claim");
    event["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", transition, &event).0, 201);
    assert_eq!(
        evidence(
            &e,
            "ci-pr-7",
            "ci_run",
            json!({
                "sha":sha,"conclusion":"success","pull_request":7,"source_ref":"fixture/check"
            })
        )
        .0,
        201
    );
    let pr_state = |id, target, pr, decision, reviewers| {
        evidence(
            &e,
            id,
            "pr_review_state",
            json!({
                "sha":target,"pull_request":pr,"decision":decision,"reviewers":reviewers,
                "source_ref":"fixture/pr-review"
            }),
        )
        .0
    };
    assert_eq!(
        pr_state(
            "pr-old-change",
            &old,
            7,
            "CHANGES_REQUESTED",
            json!(["reviewer"])
        ),
        201
    );
    assert_eq!(pr_state("other-pr-ok", &sha, 8, "APPROVED", json!([])), 201);
    let (status, blocked) = e.post_k("judge", merge, "older-head-blocks-pr", &write);
    assert_eq!(status, 409);
    assert!(blocked.to_string().contains("GITHUB_MERGE_DENIED"));
    assert_eq!(pr_state("stale-clear", &old, 7, "APPROVED", json!([])), 201);
    assert_eq!(e.post_k("judge", merge, "stale-clear-hold", &write).0, 409);
    assert_eq!(pr_state("exact-clear", &sha, 7, "APPROVED", json!([])), 201);
    // Hold the evidence transaction after insertion, while the same-head
    // merge competes for its delivery-evidence lock.
    let mut barrier = e.db();
    barrier
        .batch_execute(
            "CREATE FUNCTION pause_n5_ingest() RETURNS trigger LANGUAGE plpgsql AS
         $$ BEGIN PERFORM pg_advisory_xact_lock(1230626); RETURN NEW; END; $$;
         CREATE TRIGGER pause_n5_ingest AFTER INSERT ON evidence
         FOR EACH ROW WHEN (NEW.evidence_id='same-head-changes')
         EXECUTE FUNCTION pause_n5_ingest();",
        )
        .unwrap();
    barrier
        .query_one("SELECT pg_advisory_lock(1230626)", &[])
        .unwrap();
    std::thread::scope(|scope| {
        let ingest = scope.spawn(|| {
            pr_state(
                "same-head-changes",
                &sha,
                7,
                "CHANGES_REQUESTED",
                json!(["reviewer"]),
            )
        });
        let wait_for_lock = |sql: &str| {
            let start = std::time::Instant::now();
            let mut observer = e.db();
            while !observer.query_one(sql, &[]).unwrap().get::<_, bool>(0) {
                assert!(start.elapsed() < std::time::Duration::from_secs(3));
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        wait_for_lock(
            "SELECT EXISTS(SELECT 1 FROM pg_locks WHERE locktype='advisory' AND objid=1230626 AND NOT granted)",
        );
        let merge = scope.spawn(|| e.post_k("judge", merge, "same-head-blocked", &write));
        wait_for_lock(
            "SELECT EXISTS(SELECT 1 FROM pg_locks WHERE locktype='advisory' AND objid<>1230626 AND NOT granted AND database=(SELECT oid FROM pg_database WHERE datname=current_database()))",
        );
        barrier
            .query_one("SELECT pg_advisory_unlock(1230626)", &[])
            .unwrap();
        assert_eq!(ingest.join().unwrap(), 201);
        let (status, blocked) = merge.join().unwrap();
        assert_eq!(status, 409, "{blocked}");
        assert!(blocked.to_string().contains("GITHUB_MERGE_DENIED"));
    });
    assert!(
        seen.lock()
            .unwrap()
            .iter()
            .all(|(method, _, _)| method != "PUT")
    );
    assert_eq!(
        pr_state("clear-same-head", &sha, 7, "APPROVED", json!([])),
        201
    );
    if head_race {
        let (status, refused) = e.post_k("judge", merge, "merge-raced", &write);
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["github_status"], 409, "{refused}");
        assert_eq!(e.post_k("judge", merge, "merge-raced", &write).1, refused);

        e.reopen_github_server(config);
        assert_eq!(e.post_k("judge", merge, "merge-raced", &write).1, refused);
        let retry = e.post_k("judge", merge, "different-key", &write);
        receiver_control.unblock();
        worker.join().unwrap();
        let calls = seen.lock().unwrap();
        let puts = calls.iter().filter(|(m, _, _)| m == "PUT").count();
        let row=e.db().query_one("SELECT (SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha' IS NULL), (SELECT count(*) FROM github_write_intents WHERE request_id='different-key')",&[]).unwrap();
        let fence: i64 = row.get(0);
        let extra: i64 = row.get(1);
        println!(
            "P07 R14-1 status={status} different_key={} puts={puts} departure={fence} extra_intents={extra} effect={}",
            retry.0,
            merge_journal.exists()
        );
        assert_eq!(
            (retry.0, puts, fence, extra, merge_journal.exists()),
            (409, 1, 1, 0, false)
        );
        assert_eq!(
            judge(&e, "after-server-change", "01-01").1["outcome"],
            "not_accepted"
        );
        return;
    }
    for (id, kind, body) in [
        (
            "n5-main",
            "main_ci",
            json!({"sha":MERGE,"conclusion":"success","source_ref":"fixture/main"}),
        ),
        (
            "n5-output",
            "output",
            json!({"sha":sha,"task_id":"01-01","artifact_id":"01-01-output","ref":"fixture/output"}),
        ),
        (
            "n5-followups",
            "followups",
            json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"fixture/followups"}),
        ),
    ] {
        assert_eq!(evidence(&e, id, kind, body).0, 201);
    }
    let followup = json!({"plan_id":"p06-successor","trigger_task":"01-01","assignment":{
        "repo_id":"repo-a","role":"development","assignment_id":"P06-A2","generation":0,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-02","target_sha":SHA2,
        "expected_current":{"assignment_id":"D1","generation":1}}});
    let successor_count = |e: &Env| {
        e.db()
            .query_one(
                "SELECT count(*) FROM assignments WHERE assignment_id='P06-A2'",
                &[],
            )
            .unwrap()
            .get::<_, i64>(0)
    };
    let (status, result) = e.post("assigner", "/v0/coordinator/followups", &followup);
    assert_eq!(status, 201, "{result}");
    let (status, lost) = e.post_k("judge", merge, "merge-lost", &write);
    assert_eq!(status, 502, "{lost}");
    assert_eq!(lost["outcome"], "unknown");
    assert_eq!(e.post_k("judge", merge, "merge-another-key", &write).0, 409);
    e.reopen_github_server(config);
    let merge_intent = json!({"repo_id":"repo-a","request_id":"merge-lost"});
    for _ in 0..2 {
        let (status, pending) = e.post("judge", reconcile, &merge_intent);
        assert_eq!(status, 202, "{pending}");
        assert_eq!(pending["outcome"], "unknown");
        assert_eq!(
            e.post_k("judge", merge, "merge-still-blocked", &write).0,
            409
        );
        assert_eq!(
            e.post_k("judge", merge, "merge-lost", &write).1["outcome"],
            "unknown"
        );
    }
    let receiver_effect = std::fs::read_to_string(&merge_journal).unwrap();
    let receipt: serde_json::Value = serde_json::from_str(receiver_effect.trim_end()).unwrap();
    assert_eq!(receipt, json!({"pr":7,"head_sha":sha,"merged_sha":MERGE}));
    let b_event = p06_complete_independent_repo(&e);
    assert_eq!(
        judge(&e, "p06-a-awaiting-evidence", "01-01").1["outcome"],
        "not_accepted"
    );
    assert_eq!(successor_count(&e), 0);
    assert_eq!(
        std::fs::read_to_string(&merge_journal).unwrap(),
        receiver_effect
    );
    let before_puts = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|entry| entry.0 == "PUT")
        .count();
    assert_eq!(before_puts, 1, "one lost response; no dependent writes");
    println!(
        "P06 request=merge-lost reopened=true applied=1 dependent_writes=0 successor=0 repo_b=accepted repo_b_event={b_event} receiver={receipt}"
    );

    let mut timeline = e.db();
    let released_at: String = timeline
        .query_one("SELECT clock_timestamp()::text", &[])
        .unwrap()
        .get(0);
    let opened = Instant::now();
    std::fs::write(&authority, "reveal original merge commit").unwrap();
    let (status, reconciled) = std::thread::scope(|scope| {
        let first = scope.spawn(|| e.post("judge", reconcile, &merge_intent));
        let second = scope.spawn(|| e.post("judge", reconcile, &merge_intent));
        let first = first.join().unwrap();
        assert_eq!(second.join().unwrap(), first);
        first
    });
    assert_eq!(status, 200, "{reconciled}");
    assert_eq!(reconciled["merged_sha"], MERGE);
    let confirmed_intents = e.db().query_one(
        "SELECT count(*) FROM github_write_intents WHERE repo_id='repo-a' AND request_id='merge-lost' AND result->>'merged_sha'=$1",
        &[&MERGE],
    ).unwrap().get::<_, i64>(0);
    assert_eq!(confirmed_intents, 1);
    let receipt_observed_at: String = timeline
        .query_one("SELECT clock_timestamp()::text", &[])
        .unwrap()
        .get(0);
    assert_eq!(e.post("judge", reconcile, &merge_intent).1, reconciled);
    assert_eq!(e.post_k("judge", merge, "merge-lost", &write).1, reconciled);
    assert_eq!(
        e.post_k("judge", merge, "merge-duplicate-new-key", &write)
            .1,
        reconciled
    );
    let (status, judgment) = judge(&e, "merge-reconciled", "01-01");
    assert_eq!(status, 201, "{judgment}");
    assert_eq!(judgment["merged_sha"], MERGE);
    assert_eq!(judgment["outcome"], "accepted", "{judgment}");
    assert_eq!(successor_count(&e), 1);
    let own = "/v0/repos/repo-a/roles/development/assignment";
    let checkpoints = "/v0/repos/repo-a/roles/development/checkpoints";
    let (status, assignment) = e.get("sup-dev-a", own);
    assert_eq!(status, 200, "{assignment}");
    assert_eq!(assignment["assignment_id"], "P06-A2");
    assert_eq!(assignment["generation"], 0);
    assert_eq!(assignment["target_sha"], SHA2);
    assert_eq!(assignment["spec_digest"], spec["digest"]);

    let raw = checkpoint(
        1,
        0,
        spec["digest"].as_str().unwrap(),
        json!({
            "phase":"takeover", "session_id":"p06-resumed-role",
            "assignment_id":assignment["assignment_id"], "target_sha":assignment["target_sha"]
        }),
    );
    // Simulate only the transport admission. The mock role authenticates and
    // reports its actual takeover through the production HTTP checkpoint route.
    ensure_delivery(&e, raw.as_bytes());
    let checkpoint_body = json!({"seq":1,"checkpoint_json":raw});
    let (status, taken) = e.post("sup-dev-a", checkpoints, &checkpoint_body);
    assert_eq!(status, 201, "{taken}");
    let takeover_row = |db: &mut postgres::Client| {
        db.query_one(
            "SELECT jsonb_build_object('delivery_id',t.delivery_id,'assignment_id',t.assignment_id,
                        'generation',t.generation,'session_id',t.session_id,'seq',t.seq,
                        'checkpoint_sha256',t.checkpoint_sha256,'reported_by',t.reported_by,
                        'assigned_at',a.issued_at::text,'taken_at',t.received_at::text),
                    $1::text::timestamptz <= $2::text::timestamptz
                        AND $2::text::timestamptz <= a.issued_at AND a.issued_at <= t.received_at
             FROM role_takeovers t JOIN assignments a USING (assignment_id,generation)
             JOIN role_deliveries d ON d.delivery_id=t.delivery_id
                                  AND d.assignment_id=t.assignment_id AND d.generation=t.generation
             WHERE t.repo_id='repo-a' AND t.role='development' AND t.assignment_id='P06-A2'",
            &[&released_at, &receipt_observed_at],
        )
        .unwrap()
    };
    let row = takeover_row(&mut timeline);
    assert!(
        row.get::<_, bool>(1),
        "release, reconciliation, assignment, takeover order"
    );
    let takeover: serde_json::Value = row.get(0);
    assert_eq!(takeover["delivery_id"], "D-t-repo-a-development-P06-A2-0-1");
    assert_eq!(takeover["generation"], assignment["generation"]);
    assert_eq!(takeover["reported_by"], "sup-dev-a");
    assert_eq!(takeover["checkpoint_sha256"], taken["checkpoint_sha256"]);
    let elapsed = opened.elapsed();
    assert!(
        elapsed < Duration::from_secs(10),
        "P06 observed {elapsed:?}"
    );
    let disposition: serde_json::Value = e
        .db()
        .query_one(
            "SELECT disposition FROM followup_plans WHERE plan_id='p06-successor'",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(disposition["cause"], "event");
    assert_eq!(disposition["event_id"], judgment["event_id"]);
    assert_eq!(judge(&e, "merge-reconciled", "01-01").0, 200);
    assert_eq!(
        e.post(
            "watcher",
            "/v0/coordinator/followups/reconcile",
            &json!({"repo_id":"repo-a"})
        )
        .0,
        200
    );
    assert_eq!(successor_count(&e), 1);
    assert_eq!(
        std::fs::read_to_string(&merge_journal).unwrap(),
        receiver_effect
    );
    assert_eq!(
        e.post("judge", reconcile, &merge_intent),
        (200, reconciled.clone())
    );
    assert_eq!(e.post_k("judge", merge, "merge-lost", &write).1, reconciled);
    let (status, replay) = e.post("sup-dev-a", checkpoints, &checkpoint_body);
    assert_eq!(status, 200, "{replay}");
    assert_eq!(replay["duplicate"], true);
    assert_eq!(replay["checkpoint_sha256"], takeover["checkpoint_sha256"]);
    // query_one requires exactly one record; compare all persisted identity and time fields.
    assert_eq!(
        takeover_row(&mut timeline).get::<_, serde_json::Value>(0),
        takeover
    );
    assert_eq!(
        std::fs::read_to_string(&merge_journal).unwrap(),
        receiver_effect
    );
    println!(
        "P06 timeline request=merge-lost proof_release_barrier={released_at} receipt_observed={receipt_observed_at} elapsed_ms={} takeover_count=1 takeover={takeover}",
        elapsed.as_millis()
    );
    println!(
        "P06 request=merge-lost confirmed=true elapsed_ms={} additional_writes=0 successor=1 driver=review_lifecycle_test_pid:{} admission=coordinator_event event={} receipt={reconciled}",
        elapsed.as_millis(),
        std::process::id(),
        judgment["event_id"]
    );
    assert_eq!(
        evidence(
            &e,
            "external-change",
            "pr_review_state",
            json!({"sha":old,"pull_request":7,"decision":"CHANGES_REQUESTED",
               "reviewers":["reviewer"],"source_ref":"fixture/pr-review"})
        )
        .0,
        201
    );
    let (status, verdict) = judge(&e, "n5-outside-merge", "01-01");
    assert_eq!(status, 201, "{verdict}");
    assert_eq!(verdict["outcome"], "accepted", "{verdict}");
    assert!(
        verdict["summary"]
            .as_str()
            .unwrap()
            .contains("외부 상태 불일치")
    );
    assert!(
        verdict["facts"]["inputs"]
            .to_string()
            .contains("external-change")
    );
    worker.join().unwrap();
    let seen = seen.lock().unwrap();
    let puts: Vec<_> = seen
        .iter()
        .filter(|(method, _, _)| method == "PUT")
        .collect();
    assert_eq!(puts.len(), 1);
    assert!(
        puts.iter()
            .all(|entry| entry.2 == json!({"sha":sha,"merge_method":"merge"}))
    );
}

#[test]
fn historical_judgment_uses_the_latest_assignment_and_its_review_lifecycle() {
    let Some(e) = start() else { return };
    let mut s = spec("repo-a", 5, 3);
    s["tasks"][1]["prerequisites"] = json!([]);
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    assert_eq!(
        e.post_k(
            "alice",
            "/v0/sprints?mode=executable",
            "historical-registration",
            &s
        )
        .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
    let previous = |id, generation| json!({"assignment_id":id,"generation":generation});
    let transition = |event, action, head, aid, report_id: Option<&str>| {
        let mut body = json!({"event_id":event,"repo_id":"repo-a","sprint_id":"POC-01",
            "task_id":"01-01","pull_request":7,"head_sha":head,"assignment_id":aid,"generation":0,"action":action});
        if let Some(report_id) = report_id {
            body["report_id"] = json!(report_id);
            body["report_revision"] = json!(1);
        }
        let (status, reply) = e.post("assigner", "/v0/coordinator/review-transitions", &body);
        assert_eq!(status, 201, "{reply}");
        reply
    };
    let approve = |head, aid, event, report_id| {
        assert_eq!(
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &report("guardrail", report_id, aid, 0, "01-01", head)
            )
            .0,
            202
        );
        assert_eq!(
            transition(event, "approve", head, aid, Some(report_id))["phase"],
            "Approved"
        );
    };
    let record = |prefix, head, merged| {
        for (tag, kind, body) in [
            (
                "ci",
                "ci_run",
                json!({"sha":head,"conclusion":"success","pull_request":7,"source_ref":"fixture/ci"}),
            ),
            (
                "merge",
                "merge",
                json!({"head_sha":head,"merged_sha":merged,"pull_request":7,"source_ref":"fixture/pr"}),
            ),
            (
                "main",
                "main_ci",
                json!({"sha":merged,"conclusion":"success","source_ref":"fixture/main"}),
            ),
            (
                "output",
                "output",
                json!({"sha":head,"task_id":"01-01","artifact_id":"01-01-output","ref":"fixture/output"}),
            ),
            (
                "followups",
                "followups",
                json!({"sha":merged,"task_id":"01-01","accepted":true,"ref":"fixture/followups"}),
            ),
        ] {
            assert_eq!(evidence(&e, &format!("{prefix}-{tag}"), kind, body).0, 201);
        }
    };
    assert_eq!(
        assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    assert_eq!(
        evidence(
            &e,
            "old-approved",
            "review",
            json!({"sha":SHA1,"pull_request":7,"reviewer":"independent","author":"developer",
               "state":"approved","source_ref":"fixture/old-review"})
        )
        .0,
        201
    );
    record("old", SHA1, SHA3);
    assert_eq!(judge(&e, "old-complete", "01-01").1["outcome"], "accepted");

    assert_eq!(
        assign(&e, "development", "D1", 1, "01-01", SHA2, previous("D1", 0)).0,
        201
    );
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-01", SHA2, json!(null)).0,
        201
    );
    assert_eq!(
        transition("submit-new", "submit", SHA2, "G2", None)["phase"],
        "Pending"
    );
    assert_eq!(
        assign(&e, "development", "D2", 0, "01-02", SHA3, previous("D1", 1)).0,
        201
    );
    let (status, missing) = judge(&e, "historical-missing", "01-01");
    assert_eq!(status, 201, "{missing}");
    assert_eq!(missing["head_sha"], SHA2);
    assert_eq!(missing["outcome"], "not_accepted");
    record("new", SHA2, MERGE);
    assert_eq!(
        judge(&e, "historical-pending", "01-01").1["outcome"],
        "not_accepted"
    );
    approve(SHA2, "G2", "approve-new", "guardrail-new");
    let (status, accepted) = judge(&e, "historical-accepted", "01-01");
    assert_eq!(status, 201, "{accepted}");
    assert_eq!(accepted["head_sha"], SHA2);
    assert_eq!(accepted["merged_sha"], MERGE);
    assert_eq!(accepted["outcome"], "accepted", "{accepted}");
}

const REVIEW: &str = "/v0/coordinator/review-transitions";
fn r10_claim(
    id: &str,
    aid: &str,
    generation: u64,
    head: &str,
    revision: u64,
    rejected: bool,
) -> serde_json::Value {
    let mut r = report("guardrail", id, aid, generation, "01-01", head);
    r["event_revision"] = json!(revision);
    if rejected {
        r["body"]["verdict"] = json!("reject");
        r["body"]["findings"] = json!([{"finding_id":"F1","violated_condition":"fixture",
        "reproduction":{"command":"fixture","input":"fixture"},"expected":"yes","actual":"no",
        "severity":"P2","confidence":"reproduced","original_log_ref":"logs/1.txt"}]);
    }
    r
}

fn r10_event(id: &str, action: &str, head: &str, generation: u64) -> serde_json::Value {
    json!({"event_id":id,"action":action,"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
        "head_sha":head,"pull_request":7,"assignment_id":"G1","generation":generation})
}

fn r10_start(e: &Env, ceiling: u64) {
    ready_sprint(e, ceiling);
    for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
        let result = assign(e, role, id, 0, "01-01", SHA1, json!(null));
        assert_eq!(result.0, 201, "{result:?}");
    }
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("start", "submit", SHA1, 0))
            .0,
        201
    );
}

fn r10_verdict(e: &Env, id: &str, sha: &str, generation: u64, reject: bool) -> serde_json::Value {
    let mut event = r10_event(
        id,
        if reject { "reject" } else { "approve" },
        sha,
        generation,
    );
    let rid = format!("claim-{id}");
    let claim = r10_claim(&rid, "G1", generation, sha, 1, reject);
    let sent = e.post("gr-a", "/v0/agent/reports", &claim);
    assert_eq!(sent.0, 202, "{sent:?}");
    event["report_id"] = json!(rid);
    event["report_revision"] = json!(1);
    let result = e.post("assigner", REVIEW, &event);
    assert_eq!(result.0, 201, "{result:?}");
    result.1
}

#[test]
fn p07_r10_out_of_order_claim_cannot_restore_approval() {
    if base_config().is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let token = dir.path().join("fixture");
    std::fs::write(&token, "fixture").unwrap();
    let receiver = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let config = ieo_coord::github_write::Config::loopback(
        receiver.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","merge_token_file":token,"required_checks":["fixture/check"]}}),
        dir.path().to_path_buf(),
    );
    let mut e = start_with_github(Some(config.clone())).unwrap();
    ready_sprint(&e, 3);
    let dev = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
        "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":0,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
        "expected_current":null,"branch_ref":"refs/heads/p07"}),
    );
    assert_eq!(dev.0, 201, "{dev:?}");
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("start", "submit", SHA1, 0))
            .0,
        201
    );
    full_evidence(&e, SHA1, "r10");
    assert_eq!(
        evidence(
            &e,
            "ci-pr",
            "ci_run",
            json!({"sha":SHA1,"source_ref":"fixture/check","conclusion":"success","pull_request":7})
        )
        .0,
        201
    );
    assert_eq!(
        evidence(
            &e,
            "merge-pr",
            "merge",
            json!({"head_sha":SHA1,"merged_sha":MERGE,"source_ref":"pull/merge","pull_request":7})
        )
        .0,
        201
    );
    assert_eq!(
        r10_verdict(&e, "accept", SHA1, 0, false)["approved_head"],
        SHA1
    );
    assert_eq!(judge(&e, "approve-r1", "01-01").1["outcome"], "accepted");
    for rev in [3, 2] {
        let r = r10_claim("claim-accept", "G1", 0, SHA1, rev, rev == 3);
        let sent = e.post("gr-a", "/v0/agent/reports", &r);
        assert_eq!(sent.0, 202, "{sent:?}");
        for restart in [false, true] {
            if restart {
                e.reopen_github_server(config.clone());
            }
            let key = format!("r10-{rev}-{restart}");
            let result = judge(&e, &key, "01-01");
            assert_eq!(result.1["outcome"], "not_accepted", "{key}");
            let denied = e.post_k(
                "judge",
                "/v0/coordinator/github/merge",
                &key,
                &json!({
                "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":SHA1,
                "pull_request":7,"assignment_id":"D1","generation":0}),
            );
            assert_eq!(denied.0, 409, "{denied:?}");
            assert!(denied.1.to_string().contains("GITHUB_MERGE_DENIED"));
        }
    }
    assert_eq!(
        e.db()
            .query_one("SELECT count(*) FROM github_write_intents", &[])
            .unwrap()
            .get::<_, i64>(0),
        0
    );
    assert!(receiver.try_recv().unwrap().is_none());
    println!("P07 R10-2 revisions=1,3,2 accepted_then_blocked merge=409x4 intents=0");
}

#[test]
fn p07_r10_rechecks_replacement_at_issue_for_the_whole_pr() {
    let Some(mut e) = start() else { return };
    let mut s = spec("repo-a", 5, 3);
    s["tasks"][1]["prerequisites"] = json!([]);
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    assert_eq!(
        e.post_k("alice", "/v0/sprints?mode=executable", "two-tasks", &s)
            .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
    let mut previous = json!(null);
    let mut develop = |task: &str, id: &str| {
        let issued = assign(&e, "development", id, 0, task, SHA1, previous.clone());
        assert_eq!(issued.0, 201, "{issued:?}");
        previous = json!({"assignment_id":id,"generation":0});
    };
    for (task, d, g) in [("01-01", "D1", "G1"), ("01-02", "D2", "G2")] {
        develop(task, d);
        assert_eq!(
            assign(&e, "guardrail", g, 0, task, SHA1, json!(null)).0,
            201
        );
        let mut event = r10_event(&format!("start-{g}"), "submit", SHA1, 0);
        event["task_id"] = json!(task);
        event["assignment_id"] = json!(g);
        assert_eq!(e.post("assigner", REVIEW, &event).0, 201);
        age_all_reviews(&e);
        event["action"] = json!("timeout");
        event["event_id"] = json!(format!("expire-{g}"));
        let expired = e.post("assigner", REVIEW, &event);
        assert_eq!(expired.1["replacement_candidate"], true, "{expired:?}");
    }
    assert_eq!(
        assign(&e, "guardrail", "GA", 0, "01-02", SHA1, json!(null)).0,
        201
    );
    develop("01-01", "D3");
    e.reopen_server(None);
    let before = e.counts();
    let denied = assign(
        &e,
        "guardrail",
        "GB",
        0,
        "01-01",
        SHA1,
        json!({"assignment_id":"GA","generation":0}),
    );
    assert_eq!(denied.0, 409, "{denied:?}");
    assert_eq!(e.counts(), before);
    let row = e
        .db()
        .query_one(
            "SELECT (SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'),
        (SELECT assignment_id FROM assignment_heads WHERE role='guardrail'),
        (SELECT issued FROM task_attempts WHERE role='guardrail' AND task_id='01-01'),
        (SELECT count(*) FROM assignments WHERE assignment_id='GB')",
            &[],
        )
        .unwrap();
    assert_eq!(
        (
            row.get::<_, i64>(0),
            row.get::<_, &str>(1),
            row.get::<_, i64>(2),
            row.get::<_, i64>(3)
        ),
        (1, "GA", 1, 0)
    );
    println!("P07 R10-3 candidates=2 replacement=1 second=409 issued_unchanged");
}

#[test]
fn p07_r10_approved_generation_survives_same_sha_issue() {
    let Some(mut e) = start() else { return };
    r10_start(&e, 3);
    assert_eq!(
        r10_verdict(&e, "approved", SHA1, 0, false)["approved_head"],
        SHA1
    );
    let before = e.counts();
    let issue = |e: &Env, head| {
        assign(
            e,
            "guardrail",
            "G1",
            1,
            "01-01",
            head,
            json!({"assignment_id":"G1","generation":0}),
        )
    };
    assert_eq!(issue(&e, SHA1).0, 409);
    assert_eq!(issue(&e, SHA2).0, 409);
    assert_eq!(before, e.counts());
    e.reopen_server(None);
    let row=e.db().query_one("SELECT h.generation,t.issued,r.response->>'approved_head' FROM assignment_heads h
        JOIN task_attempts t USING(role) CROSS JOIN review_transitions r WHERE h.role='guardrail' AND r.event_id='approved'",&[]).unwrap();
    assert_eq!(
        (
            row.get::<_, i64>(0),
            row.get::<_, i64>(1),
            row.get::<_, &str>(2)
        ),
        (0, 1, SHA1)
    );
    assert_eq!(
        assign(
            &e,
            "development",
            "D1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(issue(&e, SHA2).0, 201);
    assert_eq!(issue(&e, SHA2).0, 200);
    let changed = e.post(
        "assigner",
        REVIEW,
        &r10_event("next", "head_changed", SHA2, 1),
    );
    assert_eq!(changed.1["phase"], "Pending", "{changed:?}");
    println!("P07 R10-5 same=409 unrelated=409 approved=retained new_head=201");
}

fn r10_decision(e: &Env, id: &str) -> serde_json::Value {
    let rows = e
        .db()
        .query(
            "SELECT ev.report FROM events ev JOIN outbox o USING(sprint_id,sprint_seq)
        WHERE ev.event_id=$1 AND ev.evidence_level='verified' AND ev.report_type='decision_request'
        AND o.destination='client'",
            &[&id],
        )
        .unwrap();
    assert_eq!(rows.len(), 1);
    let report: serde_json::Value = rows[0].get(0);
    assert!(ieo_report::validate_report(&report).is_empty());
    let state = e.get("alice", "/v0/sprints/POC-01/state").1;
    assert!(state["verified"].as_array().unwrap().contains(&report));
    report
}

#[test]
fn p07_r10_first_expiry_without_assignment_budget_reports_revocation() {
    let Some(mut e) = start() else { return };
    r10_start(&e, 0);
    age_all_reviews(&e);
    let expired = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
    assert_eq!(expired.1["replacement_candidate"], true);
    let issue = |e: &Env| assign(e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
    let first = issue(&e);
    assert_eq!(first.0, 202);
    e.reopen_server(None);
    assert_eq!(issue(&e).0, 409);
    assert_eq!(
        e.db()
            .query_one(
                "SELECT count(*) FROM assignment_heads WHERE role='guardrail'",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
        0
    );
    let report = r10_decision(&e, first.1["decision_event_id"].as_str().unwrap());
    for field in [
        &report["body"]["options"],
        &report["decision"]["options"],
        &report["resume_condition"],
    ] {
        let text = field.to_string();
        for term in ["회수", "승인", "상한", "대체", "예산"] {
            assert!(text.contains(term), "{text}");
        }
        assert!(!text.contains("담당은 유지"));
    }
    println!("P07 R10-6 G5=202 duplicate=409 revoked=1 notice=1");
}

#[test]
fn p07_r10_fourth_replacement_reject_notifies_once_with_budget_left() {
    let Some(mut e) = start() else { return };
    r10_start(&e, 4);
    for (i, sha) in [SHA1, SHA2, SHA3].into_iter().enumerate() {
        let n = i as u64;
        if n != 0 {
            for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
                let issued = assign(
                    &e,
                    role,
                    id,
                    n,
                    "01-01",
                    sha,
                    json!({"assignment_id":id,"generation":n-1}),
                );
                assert_eq!(issued.0, 201, "{issued:?}");
            }
            assert_eq!(
                e.post(
                    "assigner",
                    REVIEW,
                    &r10_event(&format!("start-{n}"), "submit", sha, n)
                )
                .0,
                201
            );
        }
        if n < 2 {
            assert_eq!(
                r10_verdict(&e, &format!("reject-{n}"), sha, n, true)["phase"],
                "Correction"
            );
        }
    }
    age_all_reviews(&e);
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA3, 2))
            .1["replacement_candidate"],
        true
    );
    assert_eq!(
        assign(&e, "guardrail", "G1", 3, "01-01", SHA3, json!(null)).0,
        201
    );
    let result = r10_verdict(&e, "reject-last", SHA3, 3, true);
    assert_eq!(result["phase"], "Blocked");
    e.reopen_server(None);
    let mut again = r10_event("reject-last", "reject", SHA3, 3);
    again["report_id"] = json!("claim-reject-last");
    again["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", REVIEW, &again), (200, result.clone()));
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G1",
            4,
            "01-01",
            SHA3,
            json!({"assignment_id":"G1","generation":3})
        )
        .0,
        409
    );
    let id = result["decision_event_id"]
        .as_str()
        .expect("missing review limit decision");
    let notice = r10_decision(&e, id);
    assert_eq!(notice["resume_condition"], result["resume_condition"]);
    assert_eq!(notice["next_owner"], "user");
    for term in ["검토 정책", "별도 승인"] {
        assert!(notice["resume_condition"].to_string().contains(term));
    }
    let row = e
        .db()
        .query_one(
            "SELECT (SELECT count(*) FROM events WHERE report_type='decision_request'),
      (SELECT count(*) FROM assignments WHERE role='guardrail')",
            &[],
        )
        .unwrap();
    assert_eq!((row.get::<_, i64>(0), row.get::<_, i64>(1)), (1, 4));
    println!("P07 R10-7 replacement_rejected=4 replay=200 fifth=409 notice=1");
}

const GUARD_CP: &str = "/v0/repos/repo-a/roles/guardrail/checkpoints";

fn current_guard(e: &Env) -> (String, serde_json::Value) {
    let spec = ready_sprint(e, 3);
    for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
        assert_eq!(assign(e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
    }
    let event = json!({"event_id":"guard-submit","action":"submit","repo_id":"repo-a",
        "sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":SHA1,
        "assignment_id":"G1","generation":0});
    assert_eq!(e.post("assigner", REVIEW, &event).0, 201);
    (spec["digest"].as_str().unwrap().into(), event)
}

#[test]
fn p07_only_the_revoked_runs_terminal_checkpoint_can_close_its_takeover() {
    for action in ["timeout", "invalidate"] {
        for phase in ["after_run", "error"] {
            for issued in [false, true] {
                let Some(mut e) = start() else { return };
                let (digest, mut event) = current_guard(&e);
                let mut fields = json!({"role":"guardrail","phase":"takeover","assignment_id":"G1",
                    "delivery_id":"D-t-guard1","session_id":"resumed"});
                let takeover = checkpoint(1, 0, &digest, fields.clone());
                ensure_delivery(&e, takeover.as_bytes());
                e.db()
                    .batch_execute(
                        "INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome)
                    VALUES ('D-t-guard1',1,'[]','accepted')",
                    )
                    .unwrap();
                let receipt = e.post(
                    "sup-gr-a",
                    GUARD_CP,
                    &json!({"seq":1,"checkpoint_json":takeover}),
                );
                assert_eq!(receipt.0, 201, "{receipt:?}");
                let target = if action == "timeout" {
                    age_pending_review(&e, 3601);
                    SHA1
                } else {
                    assert_eq!(
                        assign(
                            &e,
                            "development",
                            "D1",
                            1,
                            "01-01",
                            SHA2,
                            json!({"assignment_id":"D1","generation":0})
                        )
                        .0,
                        201
                    );
                    SHA2
                };
                event["action"] = json!(action);
                event["event_id"] = json!("revoke");
                event["head_sha"] = json!(target);
                assert_eq!(e.post("assigner", REVIEW, &event).0, 201);
                e.reopen_server(None);
                let issue = |env: &Env| {
                    let next = assign(env, "guardrail", "G1", 1, "01-01", target, json!(null));
                    assert_eq!(next.0, 201, "{next:?}");
                };
                if issued {
                    issue(&e);
                }
                let send = |env: &Env, f: &serde_json::Value| {
                    env.post(
                        "sup-gr-a",
                        GUARD_CP,
                        &json!({"seq":2,"checkpoint_json":checkpoint(2,0,&digest,f.clone())}),
                    )
                };
                assert_eq!(send(&e, &fields).0, 409);
                fields["phase"] = json!(phase);
                fields["attempt_id"] = json!("D-t-guard1");
                for key in [
                    "attempt_id",
                    "delivery_id",
                    "session_id",
                    "assignment_id",
                    "target_sha",
                ] {
                    for bad in [json!("other"), json!(null)] {
                        let mut invalid = fields.clone();
                        invalid[key] = bad;
                        let denied = send(&e, &invalid);
                        assert!(matches!(denied.0, 400 | 409), "{key} {denied:?}");
                    }
                }
                // A successor must not claim this earlier takeover as its own.
                let mut other = fields.clone();
                other["generation"] = json!(1);
                other["target_sha"] = json!(target);
                assert_eq!(send(&e, &other).0, 409);
                let result = send(&e, &fields);
                assert_eq!(result.0, 201, "{phase} {action} issued={issued} {result:?}");
                assert_eq!(result.1["current_assignment"], false);
                if !issued {
                    issue(&e);
                }
                e.reopen_server(None);
                assert_eq!(send(&e, &fields).0, 200);
                let row=e.db().query_one("SELECT count(*),count(*) FILTER(WHERE current_assignment),
                    (SELECT generation FROM assignment_heads WHERE role='guardrail'),
                    (SELECT count(*) FROM role_takeovers) FROM role_checkpoints WHERE role='guardrail'",&[]).unwrap();
                assert_eq!(
                    (0..4).map(|n| row.get::<_, i64>(n)).collect::<Vec<_>>(),
                    [2, 1, 1, 1]
                );
                println!(
                    "P07 {action} {phase} successor_issued={issued} closed_noncurrent=1 replay=200 old_takeovers=1"
                );
            }
        }
    }
}

#[test]
fn p07_review_revisions_are_local_to_the_candidate_and_generation() {
    for verdict in ["approve", "reject"] {
        let Some(mut e) = start() else { return };
        let (_, mut event) = current_guard(&e);
        age_pending_review(&e, 3601);
        event["event_id"] = json!("expire");
        event["action"] = json!("timeout");
        assert_eq!(e.post("assigner", REVIEW, &event).0, 201);
        assert_eq!(
            assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
            201
        );
        let post = |generation, revision| {
            let mut r = report("guardrail", "shared-id", "G1", generation, "01-01", SHA1);
            r["event_revision"] = json!(revision);
            if verdict == "reject" && generation == 1 && revision == 2 {
                r["body"]["verdict"] = json!("reject");
                r["body"]["findings"] = json!([{"finding_id":"F1","violated_condition":"fixture",
                    "reproduction":{"command":"fixture","input":"fixture"},"expected":"yes","actual":"no",
                    "severity":"P2","confidence":"reproduced","original_log_ref":"logs/1.txt"}]);
            }
            let got = e.post("gr-a", "/v0/agent/reports", &r);
            assert_eq!(got.0, 202, "{got:?}");
        };
        post(1, 1);
        post(1, 2);
        event["action"] = json!("approve");
        event["report_id"] = json!("shared-id");
        event["event_id"] = json!("outdated");
        event["generation"] = json!(1);
        event["report_revision"] = json!(1);
        assert_eq!(
            e.post("assigner", REVIEW, &event).1["code"],
            "REVIEW_REPORT_MISMATCH"
        );
        post(0, 3);
        e.reopen_server(None);
        event["event_id"] = json!("late");
        event["generation"] = json!(0);
        event["report_revision"] = json!(3);
        assert_eq!(
            e.post("assigner", REVIEW, &event).1["outcome"],
            "preserved_late"
        );
        event["event_id"] = json!("current");
        event["generation"] = json!(1);
        event["action"] = json!(verdict);
        event["report_revision"] = json!(2);
        let (st, outcome) = e.post("assigner", REVIEW, &event);
        assert_eq!(st, 201, "{outcome}");
        assert_eq!(
            outcome["phase"],
            if verdict == "approve" {
                "Approved"
            } else {
                "Correction"
            }
        );
        assert_eq!(e.post("assigner", REVIEW, &event), (200, outcome));
        println!(
            "P07 verdict={verdict} same_generation_old=409 late_r3=preserved_late current_r2=201 replay=200"
        );
    }
}

#[test]
fn p07_fourth_rejection_records_one_limit_decision() {
    let Some(mut e) = start() else { return };
    ready_sprint(&e, 3);
    let path = "/v0/coordinator/review-transitions";
    for (i, sha) in [SHA1, SHA2, SHA3, "4444444444444444444444444444444444444444"]
        .into_iter()
        .enumerate()
    {
        let i = i as u64;
        for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
            let prev = if i == 0 {
                json!(null)
            } else {
                json!({"assignment_id":id,"generation":i-1})
            };
            let issued = assign(&e, role, id, i, "01-01", sha, prev);
            assert_eq!(issued.0, 201, "{issued:?}");
        }
        let mut event = json!({"event_id":format!("submit-{i}"),"repo_id":"repo-a","sprint_id":"POC-01",
            "task_id":"01-01","pull_request":7,"head_sha":sha,"assignment_id":"G1","generation":i,"action":"submit"});
        let submit = e.post("assigner", path, &event);
        assert_eq!(submit.0, 201, "{submit:?}");
        let rid = format!("findings-{i}");
        let mut rejection = report("guardrail", &rid, "G1", i, "01-01", sha);
        rejection["body"]["verdict"] = json!("reject");
        rejection["body"]["findings"] = json!([{"finding_id":"F1","violated_condition":"fixture",
            "reproduction":{"command":"fixture","input":"fixture"},"expected":"yes","actual":"no",
            "severity":"P2","confidence":"reproduced","original_log_ref":"logs/1.txt"}]);
        let submitted = e.post("gr-a", "/v0/agent/reports", &rejection);
        assert_eq!(submitted.0, 202, "{submitted:?}");
        event["event_id"] = json!(format!("reject-{i}"));
        event["action"] = json!("reject");
        event["report_id"] = json!(rid);
        event["report_revision"] = json!(1);
        let rejected = e.post("assigner", path, &event);
        assert_eq!(
            rejected.1["phase"],
            if i == 3 { "Blocked" } else { "Correction" },
            "{rejected:?}"
        );
    }
    let excess = |e: &Env, prev: u64| {
        assign(
            e,
            "guardrail",
            "G1",
            4,
            "01-01",
            "5555555555555555555555555555555555555555",
            json!({"assignment_id":"G1","generation":prev}),
        )
    };
    let before = e.counts();
    assert_eq!(excess(&e, 2).0, 409);
    assert_eq!(e.counts(), before);
    let (status, decision) = excess(&e, 3);
    assert_eq!(status, 202, "{decision}");
    assert_eq!(decision["outcome"], "limit_reached");
    assert_eq!(decision["attempts_issued"], 4);
    assert_eq!(decision["ceiling"], 3);
    let after = e.counts();
    e.reopen_server(None);
    let (status, again) = excess(&e, 3);
    assert_eq!((status, code(&again)), (409, "LIMIT_REACHED".into()));
    assert_eq!(after, e.counts());
    let id = decision["decision_event_id"].as_str().unwrap();
    let row=e.db().query_one(
        "SELECT (SELECT count(*) FROM events ev JOIN outbox o USING(sprint_id,sprint_seq)
                    WHERE ev.event_id=$1 AND ev.scope_role='coordinator' AND ev.evidence_level='verified'
                    AND ev.report_type='decision_request' AND o.destination='client'),
                (SELECT count(*) FROM assignments WHERE role='guardrail'),
                (SELECT count(*) FROM assignment_heads WHERE role='guardrail' AND assignment_id='G1' AND generation=3),
                (SELECT issued FROM task_attempts WHERE role='guardrail' AND limit_reached AND reached_ceiling=3)",
        &[&id]).unwrap();
    assert_eq!(
        (0..4).map(|i| row.get::<_, i64>(i)).collect::<Vec<_>>(),
        [1, 4, 1, 4]
    );
    let (_, state) = e.get("alice", "/v0/sprints/POC-01/state");
    assert_eq!(
        state["verified"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["report_type"] == "decision_request" && r["event_id"] == id)
            .count(),
        1
    );
    // A higher executable ceiling cannot grant a fifth review. Check the
    // client-facing advice against the actual result after a revision change.
    let notice = state["verified"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["event_id"] == id)
        .unwrap();
    let revision = spec("repo-a", 6, 4);
    let registered = e.post_k(
        "alice",
        "/v0/sprints?mode=executable",
        "reg-key-r6",
        &revision,
    );
    assert_eq!(registered.0, 201, "{registered:?}");
    let reviewed = e.post(
        "bob",
        "/v0/sprints/POC-01/revisions/6/semantic-review",
        &json!({"decision":"passed","reason":"fixture","digest":revision["digest"]}),
    );
    assert_eq!(reviewed.0, 201, "{reviewed:?}");
    let before = e.counts();
    let (status, blocked) = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
            "repo_id":"repo-a", "role":"guardrail","assignment_id":"G1","generation":4,
            "sprint_id":"POC-01","sprint_revision":6,"task_id":"01-01",
            "target_sha":"5555555555555555555555555555555555555555",
            "expected_current":{"assignment_id":"G1","generation":3}
        }),
    );
    assert_eq!(
        (status, code(&blocked)),
        (409, "OWNERSHIP_CONFLICT".into()),
        "{blocked}"
    );
    assert_eq!(before, e.counts());
    let queued: serde_json::Value = e
        .db()
        .query_one(
            "SELECT ev.report FROM events ev JOIN outbox o USING (sprint_id,sprint_seq)
             WHERE ev.event_id=$1 AND o.destination='client'",
            &[&id],
        )
        .unwrap()
        .get(0);
    assert_eq!(&queued, notice);
    assert!(ieo_report::validate_report(notice).is_empty());
    assert_eq!(notice["decision"]["default_action"], "정지 유지");
    println!(
        "P07 G5 revised_ceiling=4 issuance={status} option={} resume={}",
        notice["body"]["options"][1]["label"], notice["resume_condition"]
    );
    for obj in [&notice["decision"], &notice["body"]] {
        let options = obj["options"].to_string();
        assert!(!options.contains("상한 변경 후 재개"), "{options}");
        assert!(
            options.contains("검토 정책") && options.contains("별도 승인"),
            "{options}"
        );
        assert_eq!(obj["question"], notice["decision"]["question"]);
        let question = obj["question"].as_str().unwrap();
        assert!(
            question.contains("교정 3회") && question.contains("검토 4회"),
            "{question}"
        );
    }
    let resume = notice["resume_condition"].as_str().unwrap();
    assert!(
        resume.contains("명세") && resume.contains("검토 정책") && resume.contains("별도 승인"),
        "{resume}"
    );
    println!(
        "P07 rejections=4 stale=409 excess=202 restart_replay=409 verified_decision=1 outbox=1 issued=4 owner=G1/3"
    );
}

// Hold the same transaction lock as delivery::record_result. The view in this
// disposable DB puts a second barrier *inside* the first statement's snapshot.
// A reader lacking the result lock will reach this barrier and see stale D2.
fn commit_during_timeout(e: &Env, event: &serde_json::Value) -> (u16, serde_json::Value) {
    use std::time::{Duration, Instant};
    let mut writer = e.db();
    writer
        .batch_execute(
            "ALTER TABLE role_deliveries RENAME TO fixture_deliveries;
         CREATE FUNCTION fixture_gate() RETURNS boolean LANGUAGE plpgsql VOLATILE AS $$
           BEGIN PERFORM pg_advisory_xact_lock(40703); RETURN true; END $$;
         CREATE VIEW role_deliveries AS SELECT * FROM fixture_deliveries WHERE fixture_gate();",
        )
        .unwrap();
    writer
        .batch_execute(
            "BEGIN;
         SELECT pg_advisory_xact_lock(hashtextextended('delivery:repo-a:guardrail',0));
         SELECT pg_advisory_xact_lock(40703);",
        )
        .unwrap();
    writer.batch_execute(NOT_CALLED).unwrap();
    let released = std::thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(5);
        let mut blocked = false;
        while Instant::now() < until {
            if let Some(row) = writer.query_opt(
                "SELECT CASE WHEN classid=0 AND objid=40703 THEN 'activity_snapshot'
                      ELSE 'delivery_lock' END FROM pg_locks
                 WHERE locktype='advisory' AND NOT granted AND pg_backend_pid()=ANY(pg_blocking_pids(pid))",
                &[],
            ).unwrap() {
                println!("P07 concurrent_wait={}", row.get::<_, &str>(0));
                blocked = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        writer.batch_execute("COMMIT").unwrap();
        blocked
    });
    let expiry = e.post("assigner", "/v0/coordinator/review-transitions", event);
    assert!(
        released.join().unwrap(),
        "timeout never reached either barrier"
    );
    e.db()
        .batch_execute(
            "DROP VIEW role_deliveries;
        ALTER TABLE fixture_deliveries RENAME TO role_deliveries; DROP FUNCTION fixture_gate()",
        )
        .unwrap();
    expiry
}

const NOT_CALLED: &str = "INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome)
    VALUES ('D-second',1,'[]','not_called')";

#[test]
fn p07_timeout_serializes_delivery_result_and_activity() {
    let path = "/v0/coordinator/review-transitions";
    for order in ["before", "after", "concurrent"] {
        let Some(mut e) = start() else { return };
        let event = seed_review_activity(&e, None);
        age_pending_review(&e, 3600);
        assert_eq!(e.db().execute(
            "INSERT INTO role_deliveries (delivery_id,repo_id,role,request_id,body,assignment_id,
             generation,attempt_id,session_id,logical_name,coordinator_record,target_sha,requested_by)
             SELECT 'D-second',repo_id,role,'request-second','{}',assignment_id,generation,'attempt-second',
             session_id,logical_name,coordinator_record,target_sha,requested_by FROM role_deliveries WHERE role='guardrail'",
            &[]).unwrap(),1);
        let (status, expired) = if order == "concurrent" {
            commit_during_timeout(&e, &event)
        } else {
            if order == "after" {
                let before = e.counts();
                let (status, held) = e.post("assigner", path, &event);
                assert_eq!(status, 409, "{held}");
                assert_eq!(held["code"], "REVIEW_RECONCILIATION_REQUIRED");
                assert_eq!(before, e.counts());
            }
            e.db().batch_execute(NOT_CALLED).unwrap();
            e.post("assigner", path, &event)
        };
        assert_eq!(status, 201, "{expired}");
        assert_eq!(
            expired["review_activity"], "InProgress",
            "order={order} {expired}"
        );
        assert_eq!(expired["replacement_candidate"], true);
        e.reopen_server(None);
        assert_eq!(e.post("assigner", path, &event), (200, expired));
        let row=e.db().query_one("SELECT (SELECT count(*) FROM review_transitions WHERE request->>'action'='timeout'),
            (SELECT count(*) FROM assignment_heads WHERE role='guardrail')",&[]).unwrap();
        assert_eq!((row.get::<_, i64>(0), row.get::<_, i64>(1)), (1, 0));
        println!("P07 D2_not_called={order} activity=InProgress timeout=1 revoked=1 replay=200");
    }
}

// R11 uses the same PR-bound HTTP fixture for both report order and observed head history.
fn r11_fixture() -> Option<(
    Env,
    ieo_coord::github_write::Config,
    tempfile::TempDir,
    tiny_http::Server,
)> {
    github_review_fixture(true)
}

fn github_before_submit() -> Option<(
    Env,
    ieo_coord::github_write::Config,
    tempfile::TempDir,
    tiny_http::Server,
)> {
    base_config()?;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("fixture");
    std::fs::write(&file, "fixture").unwrap();
    let receiver = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let config = ieo_coord::github_write::Config::loopback(
        receiver.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","push_token_file":file,
        "merge_token_file":file,"required_checks":["fixture/check"]}}),
        dir.path().to_path_buf(),
    );
    let e = start_with_github(Some(config.clone())).unwrap();
    ready_sprint(&e, 4);
    r11_develop(&e, 0, SHA1);
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    Some((e, config, dir, receiver))
}

fn github_review_fixture(
    merged: bool,
) -> Option<(
    Env,
    ieo_coord::github_write::Config,
    tempfile::TempDir,
    tiny_http::Server,
)> {
    let (e, config, dir, receiver) = github_before_submit()?;
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("submit", "submit", SHA1, 0))
            .0,
        201
    );
    if merged {
        r11_evidence(&e, SHA1, "original");
    } else {
        full_evidence(&e, SHA1, "original");
        assert_eq!(evidence(&e,"pr-ci","ci_run",json!({"sha":SHA1,"source_ref":"fixture/check","conclusion":"success","pull_request":7})).0,201);
    }
    Some((e, config, dir, receiver))
}

fn r11_develop(e: &Env, generation: u64, sha: &str) {
    let prev = if generation == 0 {
        json!(null)
    } else {
        json!({"assignment_id":"D1","generation":generation-1})
    };
    let got = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
        "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":generation,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":sha,
        "expected_current":prev,"branch_ref":"refs/heads/p07"}),
    );
    assert_eq!(got.0, 201, "{got:?}");
}

fn r11_evidence(e: &Env, sha: &str, tag: &str) {
    full_evidence(e, sha, tag);
    for (kind, body) in [
        (
            "ci_run",
            json!({"sha":sha,"source_ref":"fixture/check","conclusion":"success","pull_request":7}),
        ),
        (
            "merge",
            json!({"head_sha":sha,"merged_sha":MERGE,"source_ref":"pull/merge","pull_request":7}),
        ),
    ] {
        assert_eq!(evidence(e, &format!("{tag}-pr-{kind}"), kind, body).0, 201);
    }
}

fn r11_denied(e: &Env, key: &str, merge: bool, generation: u64) {
    let (actor, path, sha, reason) = if merge {
        ("judge", "merge", SHA1, "GITHUB_MERGE_DENIED")
    } else {
        ("dev-a", "push", SHA2, "GITHUB_PUSH_DENIED")
    };
    let result = e.post_k(
        actor,
        &format!("/v0/coordinator/github/{path}"),
        key,
        &json!({
        "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":sha,
        "pull_request":7,"assignment_id":"D1","generation":generation}),
    );
    assert_eq!(
        (result.0, code(&result.1)),
        (409, reason.to_owned()),
        "{result:?}"
    );
    assert_eq!(
        e.db()
            .query_one("SELECT count(*) FROM github_write_intents", &[])
            .unwrap()
            .get::<_, i64>(0),
        0
    );
}

#[test]
fn p07_r11_different_events_cannot_reopen_a_stale_verdict() {
    for reject in [true, false] {
        let Some((mut e, config, _dir, receiver)) = r11_fixture() else {
            return;
        };
        let first = r10_claim("R", "G1", 0, SHA1, 1, reject);
        let mut newer = r10_claim("S", "G1", 0, SHA1, 1, !reject);
        if reject {
            newer["body"]["verdict"] = json!("needs_confirmation");
        }
        for r in [first, newer] {
            let reply = e.post("gr-a", "/v0/agent/reports", &r);
            assert_eq!(reply.0, 202, "{reply:?}");
        }
        let mut old = r10_event("stale", if reject { "reject" } else { "approve" }, SHA1, 0);
        old["report_id"] = json!("R");
        old["report_revision"] = json!(1);
        for restart in [false, true] {
            if restart {
                e.reopen_github_server(config.clone());
            }
            let got = e.post("assigner", REVIEW, &old);
            assert_eq!(
                (got.0, code(&got.1)),
                (409, "REVIEW_REPORT_MISMATCH".into()),
                "{got:?}"
            );
            r11_denied(&e, &format!("r11-stale-{restart}"), !reject, 0);
        }
        assert!(receiver.try_recv().unwrap().is_none());
        println!("P07 R11-1 stale_reject={reject} blocked=409x2 writes=0");
    }
}

#[test]
fn p07_r11_development_returns_to_reviewed_sha() {
    for approved in [false, true] {
        let Some((mut e, config, _dir, receiver)) = r11_fixture() else {
            return;
        };
        if approved {
            r10_verdict(&e, "approve-a", SHA1, 0, false);
            assert_eq!(judge(&e, "before-return", "01-01").1["outcome"], "accepted");
        }
        r11_develop(&e, 1, SHA2);
        e.reopen_github_server(config.clone());
        r11_develop(&e, 2, SHA1);
        e.reopen_github_server(config.clone());
        if !approved {
            let late = r10_verdict(&e, "late-a", SHA1, 0, false);
            assert_eq!(late["outcome"], "preserved_late", "{late}");
            assert_eq!(late["unauthorized_head_change"], true);
        }
        assert_eq!(
            judge(&e, "after-return", "01-01").1["outcome"],
            "not_accepted"
        );
        r11_denied(&e, "r11-returned", true, 2);
        assert!(receiver.try_recv().unwrap().is_none());
        let stale = e.post(
            "assigner",
            REVIEW,
            &r10_event("reuse-old", "head_changed", SHA1, 0),
        );
        assert_eq!(stale.0, 409, "{stale:?}");
        let blocked = e.post(
            "assigner",
            REVIEW,
            &r10_event("invalidate-return", "invalidate", SHA1, 0),
        );
        assert_eq!(blocked.0, 201, "{blocked:?}");
        assert_eq!(blocked.1["unauthorized_head_change"], true);
        assert_eq!(blocked.1["revoked_assignment"]["assignment_id"], "G1");
        assert_eq!(
            assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
            201
        );
        let fresh = e.post(
            "assigner",
            REVIEW,
            &r10_event("reassign-return", "reassign", SHA1, 1),
        );
        assert_eq!(fresh.1["phase"], "Pending", "{fresh:?}");
        assert_eq!(
            r10_verdict(&e, "new-a", SHA1, 1, false)["approved_head"],
            json!(null)
        );
        r11_denied(&e, "r11-violation-remains", true, 2);
        let row = e
            .db()
            .query_one(
                "SELECT count(*) FROM history WHERE action='assignment.issued'
           AND subject->>'assignment_id'='D1' AND subject->>'target_sha'=$1",
                &[&SHA2],
            )
            .unwrap();
        assert_eq!(row.get::<_, i64>(0), 1);
        println!("P07 R11-2 approved={approved} A-B-A stored=1 merge=409 writes=0 revoked=G1");
    }
    let Some(mut e) = start() else { return };
    r10_start(&e, 3);
    r11_develop(&e, 1, SHA1);
    e.reopen_server(None);
    assert_eq!(
        r10_verdict(&e, "same-head", SHA1, 0, false)["approved_head"],
        SHA1
    );
}

#[test]
fn p07_r11_new_task_cannot_strand_pending_review() {
    let Some(mut e) = start() else { return };
    let mut s = spec("repo-a", 5, 3);
    s["tasks"][1]["prerequisites"] = json!([]);
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    assert_eq!(
        e.post_k("alice", "/v0/sprints?mode=executable", "r11-register", &s)
            .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
    for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
        assert_eq!(assign(&e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
    }
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("submit", "submit", SHA1, 0))
            .0,
        201
    );
    let before = e.counts();
    let denied = assign(
        &e,
        "guardrail",
        "G2",
        0,
        "01-02",
        SHA2,
        json!({"assignment_id":"G1","generation":0}),
    );
    assert_eq!(denied.0, 409, "{denied:?}");
    assert_eq!(before, e.counts());
    e.reopen_server(None);
    age_all_reviews(&e);
    let expire = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
    assert_eq!(expire.1["replacement_candidate"], true, "{expire:?}");
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-02", SHA2, json!(null)).0,
        201
    );
    println!("P07 R11-3 other_task=409 prior_timeout=201 after_revocation=201");
}

#[test]
fn p07_r11_latest_rejection_overrides_approval_once() {
    let Some((mut e, config, _dir, receiver)) = r11_fixture() else {
        return;
    };
    r10_verdict(&e, "original", SHA1, 0, false);
    let submit = |e: &Env, rev| {
        let r = r10_claim("claim-original", "G1", 0, SHA1, rev, rev == 3);
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &r).0, 202);
    };
    submit(&e, 3);
    let mut reject = r10_event("revoke", "reject", SHA1, 0);
    reject["report_id"] = json!("claim-original");
    reject["report_revision"] = json!(3);
    let result = e.post("assigner", REVIEW, &reject);
    assert_eq!(result.1["phase"], "Correction", "{result:?}");
    assert_eq!(result.1["approved_head"], json!(null));
    e.reopen_github_server(config);
    submit(&e, 2);
    assert_eq!(e.post("assigner", REVIEW, &reject), (200, result.1));
    reject["event_id"] = json!("same-rejection");
    assert_eq!(e.post("assigner", REVIEW, &reject).0, 409);
    r11_denied(&e, "r11-rejected", true, 0);
    assert!(receiver.try_recv().unwrap().is_none());
    r11_develop(&e, 1, SHA2);
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"G1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(
        e.post(
            "assigner",
            REVIEW,
            &r10_event("corrected", "submit", SHA2, 1)
        )
        .0,
        201
    );
    r11_evidence(&e, SHA2, "corrected");
    assert_eq!(
        r10_verdict(&e, "new", SHA2, 1, false)["approved_head"],
        SHA2
    );
    assert_eq!(
        judge(&e, "corrected-approval", "01-01").1["outcome"],
        "accepted"
    );
    println!(
        "P07 R11-4 approve-reject-correct replay=200 duplicate=409 merge_old=409 new=accepted"
    );
}

fn r11_replacement(e: &Env, ceiling: u64, heads: &[&str]) {
    r10_start(e, ceiling);
    for n in 1..heads.len() {
        let generation = n as u64;
        r10_verdict(
            e,
            &format!("reject-{n}"),
            heads[n - 1],
            generation - 1,
            true,
        );
        for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
            assert_eq!(
                assign(
                    e,
                    role,
                    id,
                    generation,
                    "01-01",
                    heads[n],
                    json!({"assignment_id":id,"generation":generation-1})
                )
                .0,
                201
            );
        }
        assert_eq!(
            e.post(
                "assigner",
                REVIEW,
                &r10_event(&format!("submit-{n}"), "submit", heads[n], generation)
            )
            .0,
            201
        );
    }
    let n = heads.len() as u64;
    let head = heads.last().unwrap();
    age_all_reviews(e);
    assert_eq!(
        e.post(
            "assigner",
            REVIEW,
            &r10_event("timeout", "timeout", head, n - 1)
        )
        .1["replacement_candidate"],
        true
    );
    assert_eq!(
        assign(e, "guardrail", "G1", n, "01-01", head, json!(null)).0,
        201
    );
}

#[test]
fn p07_r11_fourth_invalidation_reports_review_exhaustion() {
    let Some(mut e) = start() else { return };
    r11_replacement(&e, 4, &[SHA1, SHA2, SHA3]);
    let next = "4444444444444444444444444444444444444444";
    r11_develop(&e, 3, next);
    let invalidate = r10_event("last-change", "invalidate", next, 3);
    let reply = e.post("assigner", REVIEW, &invalidate);
    assert_eq!(reply.0, 201, "{reply:?}");
    let id = reply.1["decision_event_id"]
        .as_str()
        .expect("exhaustion decision");
    let notice = r10_decision(&e, id);
    assert_eq!(notice["resume_condition"], reply.1["resume_condition"]);
    for term in [SHA3, next] {
        assert!(notice["evidence"].to_string().contains(term), "{notice}");
    }
    assert!(notice["resume_condition"].to_string().contains("별도 승인"));
    e.reopen_server(None);
    assert_eq!(e.post("assigner", REVIEW, &invalidate), (200, reply.1));
    assert_eq!(
        assign(&e, "guardrail", "G1", 4, "01-01", next, json!(null)).0,
        409
    );
    r11_check_decision_counts(&e, 4);
    println!("P07 R11-5 invalidated=4 issued=4 notice=1 outbox=1 fifth=409");
}

fn r11_check_decision_counts(e: &Env, issued: i64) {
    let r = e
        .db()
        .query_one(
            "SELECT (SELECT count(*) FROM assignment_heads WHERE role='guardrail'),
        (SELECT issued FROM task_attempts WHERE role='guardrail'),
        (SELECT count(*) FROM events WHERE report_type='decision_request'),
        (SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq)
        WHERE report_type='decision_request' AND destination='client')",
            &[],
        )
        .unwrap();
    assert_eq!(
        (0..4).map(|i| r.get::<_, i64>(i)).collect::<Vec<_>>(),
        [0, issued, 1, 1]
    );
}

#[test]
fn p07_r11_g5_after_invalidation_reports_revocation() {
    let Some(mut e) = start() else { return };
    r11_replacement(&e, 1, &[SHA1]);
    r11_develop(&e, 1, SHA2);
    let reply = e.post(
        "assigner",
        REVIEW,
        &r10_event("change", "invalidate", SHA2, 1),
    );
    assert_eq!(reply.1["revoked_assignment"]["generation"], 1);
    let issue = |e: &Env| assign(e, "guardrail", "G1", 2, "01-01", SHA2, json!(null));
    let decision = issue(&e);
    assert_eq!(decision.0, 202, "{decision:?}");
    let id = decision.1["decision_event_id"].as_str().unwrap();
    let notice = r10_decision(&e, id);
    e.reopen_server(None);
    assert_eq!(issue(&e).0, 409);
    assert_eq!(notice, r10_decision(&e, id));
    for section in [
        &notice["body"]["options"],
        &notice["decision"]["options"],
        &notice["resume_condition"],
    ] {
        let text = section.to_string();
        for term in ["회수", "새 후보", "승인", "예산"] {
            assert!(text.contains(term), "{text}");
        }
        assert!(!text.contains("유지된다"));
    }
    r11_check_decision_counts(&e, 2);
    println!("P07 R11-6 invalidation G5=202 replay=409 heads=0 issued=2 notice=1 outbox=1");
}

#[test]
fn p07_r11_issuance_serializes_with_final_delivery_fence() {
    use std::time::{Duration, Instant};
    let Some(e) = start() else { return };
    ready_sprint(&e, 3);
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    // Hold the row exactly as in the final delivery fence before it compares
    // the checkpoint. Wait for the real HTTP issuance to contend for this row.
    let mut db = e.db();
    db.batch_execute(
        "BEGIN; SET LOCAL lock_timeout='1s';
        SELECT 1 FROM assignment_heads WHERE repo_id='repo-a' AND role='guardrail' FOR SHARE;
        SELECT pg_advisory_xact_lock(hashtextextended('delivery-evidence:repo-a',0))",
    )
    .unwrap();
    let fence = std::thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(6);
        loop {
            if db
                .query_one(
                    "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                WHERE pg_backend_pid()=ANY(pg_blocking_pids(pid)) AND datname=current_database())",
                    &[],
                )
                .unwrap()
                .get::<_, bool>(0)
            {
                break;
            }
            assert!(
                Instant::now() < end,
                "issuance never contended for role head"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let checkpoint = db.batch_execute(
            "SELECT pg_advisory_xact_lock(hashtextextended('checkpoint:repo-a:guardrail',0))",
        );
        db.batch_execute("COMMIT").unwrap();
        checkpoint
    });
    let issue = assign(
        &e,
        "guardrail",
        "G1",
        1,
        "01-01",
        SHA1,
        json!({"assignment_id":"G1","generation":0}),
    );
    fence
        .join()
        .unwrap()
        .expect("checkpoint after role head must not time out");
    assert_eq!(issue.0, 201, "{issue:?}");
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G1",
            2,
            "01-01",
            SHA1,
            json!({"assignment_id":"G1","generation":0})
        )
        .0,
        409
    );
    println!("P07 R11-7 fence_commit=1 issuance=201 stale_cas=409 lock_failures=0");
}

#[test]
fn p07_r11_replacement_requires_service_even_with_assign_scope() {
    let Some(e) = start() else { return };
    r10_start(&e, 3);
    age_all_reviews(&e);
    assert_eq!(
        e.post(
            "assigner",
            REVIEW,
            &r10_event("timeout", "timeout", SHA1, 0)
        )
        .1["replacement_candidate"],
        true
    );
    let issue = |actor| {
        e.post(actor,"/v0/coordinator/assignments",&json!({
        "repo_id":"repo-a","role":"guardrail","assignment_id":"G1","generation":1,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,"expected_current":null}))
    };
    let before = e.counts();
    let denied = issue("assign-user");
    assert_eq!(
        (denied.0, code(&denied.1)),
        (403, "SCOPE_DENIED".into()),
        "{denied:?}"
    );
    assert_eq!(e.counts(), before);
    assert_eq!(issue("assigner").0, 201);
    println!("P07 R11-8 user_with_assign=403 no_effect=1 service=201");
}

// R13 uses the ordinary coordinator API. SQL is confined to clock/lock
// barriers, admission fixtures and independent reads of persisted effects.
#[test]
fn p07_r13_merge_get_departure_survives_return_and_restart() {
    use std::time::Duration;
    let Some((mut e, config, _dir, receiver)) = r11_fixture() else {
        return;
    };
    r10_verdict(&e, "pass", SHA1, 0, false);
    let server = std::thread::spawn(move || {
        let mut gets = 0;
        let mut puts = 0;
        while let Some(req) = receiver.recv_timeout(Duration::from_secs(2)).unwrap() {
            let reply = if req.method() == &tiny_http::Method::Get {
                gets += 1;
                json!({"state":"open","head":{"repo":{"full_name":"example/fixture"},"ref":"p07",
                    "sha":if gets==1 {SHA2} else {SHA1}},"base":{"repo":{"full_name":"example/fixture"},"ref":"main"}})
            } else {
                puts += 1;
                json!({"merged":true,"sha":MERGE})
            };
            req.respond(tiny_http::Response::from_string(reply.to_string()))
                .unwrap();
        }
        (gets, puts)
    });
    let send = |e: &Env, k| {
        e.post_k(
            "judge",
            "/v0/coordinator/github/merge",
            k,
            &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":SHA1,
        "pull_request":7,"assignment_id":"D1","generation":0}),
        )
    };
    let first = send(&e, "observed-b");
    e.reopen_github_server(config);
    let other = send(&e, "returned-a");
    let calls = server.join().unwrap();
    let recorded:i64=e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get(0);
    println!(
        "P07 R13-1 GET/PUT={calls:?} statuses={}/{} recorded={recorded}",
        first.0, other.0
    );
    assert_eq!((first.0, other.0, calls, recorded), (409, 409, (1, 0), 1));
    assert_eq!(judge(&e, "returned", "01-01").1["outcome"], "not_accepted");
}

#[test]
fn p07_r13_judgment_serializes_ci_and_review() {
    use std::time::{Duration, Instant};
    let Some((e, _config, _dir, _receiver)) = r11_fixture() else {
        return;
    };
    r10_verdict(&e, "pass", SHA1, 0, false);
    let review = |id: &str, state: &str| {
        assert_eq!(
            evidence(
                &e,
                id,
                "review",
                json!({"sha":SHA1,
        "reviewer":"reader","author":"dev","state":state,"pull_request":7,"source_ref":id})
            )
            .0,
            201
        )
    };
    review("opposed", "changes_requested");
    // Stop current_claim after the CI read on the original implementation.
    // A concurrent evidence writer can only commit if judge omitted the fence.
    let mut db = e.db();
    db.batch_execute("BEGIN; LOCK TABLE events IN ACCESS EXCLUSIVE MODE")
        .unwrap();
    let competing = std::thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(6);
        while !db
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE datname=current_database()
             AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",
                &[],
            )
            .unwrap()
            .get::<_, bool>(0)
        {
            assert!(
                Instant::now() < end,
                "judge did not reach the claim barrier"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let writer: bool = db
            .query_one(
                "SELECT pg_try_advisory_xact_lock(hashtextextended('delivery-evidence:repo-a',0))",
                &[],
            )
            .unwrap()
            .get(0);
        if writer {
            for (id, field, value) in [
                ("original-pr-ci_run", "conclusion", "failure"),
                ("opposed", "state", "dismissed"),
            ] {
                assert_eq!(db.execute("INSERT INTO evidence(repo_id,evidence_id,kind,sha,body,ingested_by)
                  SELECT repo_id,evidence_id||'-changed',kind,sha,body||jsonb_build_object($2::text,$3::text),ingested_by
                  FROM evidence WHERE evidence_id=$1",&[&id,&field,&value]).unwrap(),1);
            }
        }
        db.batch_execute("COMMIT").unwrap();
        writer
    });
    let during = judge(&e, "interleaved", "01-01");
    let raced = competing.join().unwrap();
    println!(
        "P07 R13-2 evidence_writer_admitted={raced} concurrent={}",
        during.1["outcome"]
    );
    assert_eq!(during.1["outcome"], "not_accepted");
    assert!(!raced);
    assert_eq!(
        evidence(
            &e,
            "failed",
            "ci_run",
            json!({"sha":SHA1,"source_ref":"fixture/check","pull_request":7,"conclusion":"failure"})
        )
        .0,
        201
    );
    review("withdrawn", "dismissed");
    assert_eq!(judge(&e, "after", "01-01").1["outcome"], "not_accepted");
    assert_eq!(
        e.db()
            .query_one(
                "SELECT count(*) FROM judgments WHERE outcome='accepted'",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
        0
    );
}

#[test]
fn p07_r13_required_ci_cannot_be_substituted() {
    let Some((mut e, _config, dir, _receiver)) = r11_fixture() else {
        return;
    };
    r10_verdict(&e, "pass", SHA1, 0, false);
    // Add a second required source to the actual server configuration.
    let listener = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let c = ieo_coord::github_write::Config::loopback(
        listener.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/check","fixture/required"]}}),
        dir.path().to_path_buf(),
    );
    e.reopen_github_server(c);
    let missing = judge(&e, "missing-check", "01-01");
    assert_eq!(evidence(&e,"required","ci_run",json!({"sha":SHA1,"source_ref":"fixture/required","pull_request":7,"conclusion":"success"})).0,201);
    let complete = judge(&e, "full-check", "01-01");
    println!(
        "P07 R13-3 missing={} complete={}",
        missing.1["outcome"], complete.1["outcome"]
    );
    assert_eq!(missing.1["outcome"], "not_accepted");
    assert_eq!(complete.1["outcome"], "accepted");
}

fn r13_takeover(
    e: &Env,
    digest: &str,
    seq: u64,
    aid: &str,
    sha: &str,
    phase: &str,
) -> (u16, serde_json::Value) {
    let d = format!("D-t-guard-{aid}");
    let raw = checkpoint(
        seq,
        0,
        digest,
        json!({"role":"guardrail","assignment_id":aid,
      "phase":phase,"session_id":format!("role-{aid}"),"delivery_id":d,"target_sha":sha}),
    );
    if phase == "takeover" {
        ensure_delivery(e, raw.as_bytes());
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ($1,1,'[]','accepted')",&[&d]).unwrap();
    }
    e.post(
        "sup-gr-a",
        GUARD_CP,
        &json!({"seq":seq,"checkpoint_json":raw}),
    )
}

#[test]
fn p07_r13_departure_fences_takeover_and_repro_queue() {
    let Some(mut e) = start() else { return };
    let (digest, _) = current_guard(&e);
    let queue = |e: &Env, id| {
        e.post(
            "gr-a",
            "/v0/agent/repro-requests",
            &json!({"request_id":id,
        "repo_id":"repo-a","assignment_id":"G1","generation":0,"target_sha":SHA1,
        "bundle_digest":"a".repeat(64),"command":["fixture"],"expected":"fixture"}),
        )
    };
    assert_eq!(queue(&e, "before-move").0, 202);
    r11_develop(&e, 1, SHA2);
    e.reopen_server(None);
    let cp = r13_takeover(&e, &digest, 1, "G1", SHA1, "takeover");
    let new = queue(&e, "after-move");
    let tmp = tempfile::tempdir().unwrap();
    let runner = ieo_supervisor::repro::Runner::new(
        tmp.path(),
        tmp.path(),
        tmp.path(),
        format!("sha256:{}", "1".repeat(64)),
    )
    .unwrap();
    ieo_coord::repro::tick(&mut e.db(), "repo-a", &runner).unwrap();
    let replay = queue(&e, "before-move");
    println!(
        "P07 R13-4 takeover={} queue={} replay={} state={}",
        cp.0, new.0, replay.0, replay.1["state"]
    );
    assert_eq!((cp.0, new.0, replay.0), (409, 409, 200));
    assert_eq!(replay.1["state"], "rejected_stale_generation");
    assert_eq!(
        e.db()
            .query_one(
                "SELECT count(*) FROM repro_requests WHERE run_key IS NOT NULL",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
        0
    );
}

fn r13_two_tasks(e: &Env) -> String {
    two_task_review(e, 3)
}
fn two_task_review(e: &Env, ceiling: u64) -> String {
    handoff_plan(e, ceiling, false)
}
fn handoff_plan(e: &Env, ceiling: u64, third_independent: bool) -> String {
    let mut s = spec("repo-a", 5, ceiling);
    s["tasks"][1]["prerequisites"] = json!([]);
    if third_independent {
        s["tasks"][2]["prerequisites"] = json!([]);
    }
    s["tasks"][1]["outputs"] =
        json!([{"artifact_id":"01-02-output","description":"required output","required":true}]);
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    assert_eq!(
        e.post_k("alice", "/v0/sprints?mode=executable", "r13-register", &s)
            .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
    for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
        assert_eq!(assign(e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
    }
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("start", "submit", SHA1, 0))
            .0,
        201
    );
    s["digest"].as_str().unwrap().into()
}

fn r13_next(e: &Env, guard: bool) -> (u16, serde_json::Value) {
    let (role, id, prev) = if guard {
        ("guardrail", "G2", "G1")
    } else {
        ("development", "D2", "D1")
    };
    assign(
        e,
        role,
        id,
        0,
        "01-02",
        SHA2,
        json!({"assignment_id":prev,"generation":0}),
    )
}

#[test]
fn p07_r13_pending_can_expire_after_developer_moves() {
    let Some(mut e) = start() else { return };
    r13_two_tasks(&e);
    assert_eq!(r13_next(&e, false).0, 201);
    e.reopen_server(None);
    let expire = || e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
    age_pending_review(&e, 3599);
    let early = expire();
    age_pending_review(&e, 3600);
    let due = expire();
    println!("P07 R13-5 3599={} 3600={}", early.0, due.0);
    assert_eq!(
        (early.0, code(&early.1)),
        (409, "REVIEW_TIMEOUT_NOT_DUE".to_string())
    );
    assert_eq!(due.0, 201, "{due:?}");
    assert_eq!(expire().0, 200);
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-02", SHA2, json!(null)).0,
        201
    );
}

#[test]
fn p07_r13_approval_protected_until_task_completion() {
    let Some(mut e) = start() else { return };
    r13_two_tasks(&e);
    r10_verdict(&e, "approved", SHA1, 0, false);
    let before = e.counts();
    let switched = r13_next(&e, true);
    assert_eq!(switched.0, 409, "{switched:?}");
    assert_eq!(e.counts(), before);
    e.reopen_server(None);
    let reject = r10_verdict(&e, "withdraw", SHA1, 0, true);
    assert_eq!(reject["phase"], "Correction");
    println!("P07 R13-6 switch=409 unchanged=1 after_restart=Correction");
}

#[test]
fn p07_r13_closed_guardrail_handoff_to_next_task() {
    check_task_handoff(false);
}
#[test]
fn p07_r14_replace_unclaimed_handoff() {
    check_task_handoff(true);
}
fn check_task_handoff(expire_first: bool) {
    let Some(mut e) = start() else { return };
    let digest = r13_two_tasks(&e);
    assert_eq!(r13_takeover(&e, &digest, 1, "G1", SHA1, "takeover").0, 201);
    r10_verdict(&e, "approved", SHA1, 0, false);
    r11_evidence(&e, SHA1, "first");
    assert_eq!(
        judge(&e, "accepted-first", "01-01").1["outcome"],
        "accepted"
    );
    assert_eq!(r13_next(&e, true).0, 409);
    let end = r13_takeover(&e, &digest, 2, "G1", SHA1, "after_run");
    assert_eq!(end.0, 201, "{end:?}");
    e.reopen_server(None);
    assert_eq!(r13_next(&e, false).0, 201);
    let second = r13_next(&e, true);
    assert_eq!(second.0, 201, "{second:?}");
    let mut submit = r10_event("second", "submit", SHA2, 0);
    submit["assignment_id"] = json!("G2");
    submit["task_id"] = json!("01-02");
    submit["pull_request"] = json!(8);
    if expire_first {
        assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
        submit["event_id"] = json!("timeout-2");
        submit["action"] = json!("timeout");
        age_pending_review(&e, 3600);
        assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
        e.reopen_server(None);
        let replace = |e: &Env| assign(e, "guardrail", "G2", 1, "01-02", SHA2, json!(null));
        let result = replace(&e);
        println!(
            "P07 R14-4 replacement={} after_unclaimed_expiry=true",
            result.0
        );
        assert_eq!(result.0, 201, "{result:?}");
        e.reopen_server(None);
        assert_eq!(replace(&e).0, 200);
        let row=e.db().query_one("SELECT (SELECT count(*) FROM assignments WHERE assignment_id='G2' AND generation=1),(SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'), (SELECT count(*) FROM history WHERE action='guardrail.handoff')",&[]).unwrap();
        assert_eq!(
            (
                row.get::<_, i64>(0),
                row.get::<_, i64>(1),
                row.get::<_, i64>(2)
            ),
            (1, 1, 1)
        );
    }
    // Restart once more. Compare via a local role status endpoint. The
    // handoff cannot override a mismatch or permit reconnecting as G1.
    let receiver = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let address = receiver.server_addr().to_ip().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("fixture");
    std::fs::write(&file, "fixture").unwrap();
    drop(e.http_server.take());
    let (mut app, tokens, _) = fixture(&e.cfg, "handoff");
    app.ctx.roles["repo-a"]["guardrail"] =
        json!({"url":format!("http://{address}"),"adapter_token_file":file});
    e.tokens = tokens;
    e.app = std::sync::Arc::new(app);
    let (addr, server) = TestHttpServer::start(e.app.clone(), e.cfg.clone());
    e.addr = addr;
    e.http_server = Some(server);
    let hash: String = e
        .db()
        .query_one(
            "SELECT checkpoint_sha256 FROM role_checkpoints WHERE seq=2",
            &[],
        )
        .unwrap()
        .get(0);
    let supervisor = std::thread::spawn(move || {
        for h in ["f".repeat(64), hash] {
            let call = receiver
                .recv_timeout(std::time::Duration::from_secs(8))
                .unwrap()
                .unwrap();
            assert_eq!(call.url(), "/v0/role/status");
            call.respond(tiny_http::Response::from_string(
                json!({"running":null,"checkpoint_seq":2,"checkpoint_sha256":h}).to_string(),
            ))
            .unwrap();
        }
    });
    let compare = || {
        e.get(
            "operator",
            "/v0/repos/repo-a/roles/guardrail/checkpoints/compare",
        )
        .1
    };
    assert_eq!(compare()["decision"], "external_reconciliation_required");
    assert_eq!(compare()["decision"], "stale_generation");
    supervisor.join().unwrap();
    if expire_first {
        let d = "D-t-guard-G2-replacement";
        let raw = checkpoint(
            3,
            1,
            &digest,
            json!({"role":"guardrail","assignment_id":"G2","session_id":"replacement-G2","phase":"takeover","target_sha":SHA2,"delivery_id":d}),
        );
        ensure_delivery(&e, raw.as_bytes());
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ($1,1,'[]','accepted')",&[&d]).unwrap();
        let take = || {
            e.post(
                "sup-gr-a",
                GUARD_CP,
                &json!({"seq":3,"checkpoint_json":raw}),
            )
        };
        let first = take();
        assert_eq!(first.0, 201, "{first:?}");
        assert_eq!(take().0, 200);
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM role_takeovers WHERE assignment_id='G2' AND generation=1",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
        println!(
            "P07 R14-4 replaces=1 handoff=1 local_mismatch=held matched=stale_generation takeovers=1"
        );
        return;
    }
    assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
    let take = r13_takeover(&e, &digest, 3, "G2", SHA2, "takeover");
    assert_eq!(take.0, 201, "{take:?}");
    assert_eq!(r13_takeover(&e, &digest, 4, "G2", SHA2, "after_run").0, 201);
    let claim = report("guardrail", "second-pass", "G2", 0, "01-02", SHA2);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    submit["event_id"] = json!("second-approved");
    submit["action"] = json!("approve");
    submit["report_id"] = json!("second-pass");
    submit["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
    for (kind, body) in [
        (
            "ci_run",
            json!({"sha":SHA2,"source_ref":"fixture/check","pull_request":8,"conclusion":"success"}),
        ),
        (
            "merge",
            json!({"head_sha":SHA2,"merged_sha":SHA3,"source_ref":"pull/8","pull_request":8}),
        ),
        (
            "main_ci",
            json!({"sha":SHA3,"source_ref":"main/8","conclusion":"success"}),
        ),
        (
            "output",
            json!({"sha":SHA2,"task_id":"01-02","artifact_id":"01-02-output","ref":"docs/y.md"}),
        ),
        (
            "followups",
            json!({"sha":SHA3,"task_id":"01-02","accepted":true,"ref":"ledger"}),
        ),
    ] {
        assert_eq!(evidence(&e, &format!("second-{kind}"), kind, body).0, 201);
    }
    assert_eq!(
        judge(&e, "accepted-second", "01-02").1["outcome"],
        "accepted"
    );
    println!(
        "P07 R13-7 unfinished=409 after_run=201 tasks=2/2 checkpoints=4 local_mismatch=held matched=stale_generation"
    );
}

#[test]
fn p07_r13_g5_before_invalidation_cannot_leave_stale_advice() {
    let Some(mut e) = start() else { return };
    r11_replacement(&e, 1, &[SHA1]);
    r11_develop(&e, 1, SHA2);
    let before = assign(
        &e,
        "guardrail",
        "G1",
        2,
        "01-01",
        SHA2,
        json!({"assignment_id":"G1","generation":1}),
    );
    assert_eq!(
        e.post(
            "assigner",
            REVIEW,
            &r10_event("change", "invalidate", SHA2, 1)
        )
        .0,
        201
    );
    e.reopen_server(None);
    let issue = || assign(&e, "guardrail", "G1", 2, "01-01", SHA2, json!(null));
    let after = issue();
    let n = r10_decision(&e, "limit-POC-01-01-01-guardrail-c1");
    println!(
        "P07 R13-8 before={} after={} notice={}",
        before.0, after.0, n["resume_condition"]
    );
    for term in ["회수", "새 후보", "예산", "위반"] {
        assert!(
            n["resume_condition"]
                .as_str()
                .unwrap_or_default()
                .contains(term)
        );
    }
    assert_eq!(issue().0, 409);
    r11_check_decision_counts(&e, 2);
}

#[test]
fn p07_r13_replacement_caller_checked_before_g5() {
    for user_first in [true, false] {
        let Some(e) = start() else { return };
        r10_start(&e, 0);
        age_all_reviews(&e);
        assert_eq!(
            e.post(
                "assigner",
                REVIEW,
                &r10_event("timeout", "timeout", SHA1, 0)
            )
            .1["replacement_candidate"],
            true
        );
        let issue = |who| {
            e.post(who,"/v0/coordinator/assignments",&json!({"repo_id":"repo-a","role":"guardrail","assignment_id":"G1","generation":1,
          "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,"expected_current":null}))
        };
        if !user_first {
            assert_eq!(issue("assigner").0, 202);
        }
        let before = e.counts();
        assert_eq!(issue("assign-user").0, 403);
        assert_eq!(before, e.counts());
        if user_first {
            assert_eq!(issue("assigner").0, 202);
        }
        assert_eq!(issue("assigner").0, 409);
        r10_decision(&e, "limit-POC-01-01-01-guardrail-c0");
        println!(
            "P07 R13-9 user_first={user_first} denied=403 service=202 repeats=409 decisions=1"
        );
    }
}

#[test]
fn p07_r13_late_revision_keeps_current_claim_and_receipt() {
    let Some(mut e) = start() else { return };
    r10_start(&e, 3);
    let send = |e: &Env, r| {
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("priority", "G1", 0, SHA1, r, r == 3),
        )
    };
    for n in [1, 3] {
        assert_eq!(send(&e, n).0, 202);
    }
    let delayed = send(&e, 2);
    assert_eq!(delayed.0, 202);
    for restart in [false, true] {
        if restart {
            e.reopen_server(None);
        }
        let state = e.get("alice", "/v0/sprints/POC-01/state").1;
        let claims = state["latest_claims"].as_array().unwrap();
        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0]["event_revision"], 3);
        assert_eq!(claims[0]["body"]["verdict"], "reject");
        assert_eq!(delayed.1["counts_for_current_judgment"], false);
        for n in [1, 2, 3] {
            let result = send(&e, n);
            assert_eq!(result.0, 200);
            assert_eq!(result.1["counts_for_current_judgment"], n == 3);
        }
        println!("P07 R13-10 restart={restart} current=3 verdict=reject historical=2");
    }
}

// The barrier is in the required output read between main CI and followups.
// Both competing writes use the regular HTTP evidence endpoint.
#[test]
fn p07_r14_main_ci_and_followups_share_judgment_snapshot() {
    use std::time::{Duration, Instant};
    let Some((e, _config, _dir, _receiver)) = r11_fixture() else {
        return;
    };
    r10_verdict(&e, "approve", SHA1, 0, false);
    assert_eq!(
        evidence(
            &e,
            "held",
            "followups",
            json!({"sha":MERGE,"task_id":"01-01","accepted":false,"ref":"ledger"})
        )
        .0,
        201
    );
    let plan = json!({"plan_id":"r14-wait","trigger_task":"01-01","assignment":{
       "repo_id":"repo-a","role":"development","assignment_id":"WAIT","generation":0,
       "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-02","target_sha":SHA2,
       "expected_current":{"assignment_id":"D1","generation":0}}});
    assert_eq!(
        e.post("assigner", "/v0/coordinator/followups", &plan).0,
        201
    );
    let mut barrier = e.db();
    barrier.batch_execute("ALTER TABLE evidence RENAME TO evidence_rows;
    CREATE FUNCTION wait_for_output() RETURNS boolean LANGUAGE plpgsql VOLATILE AS $$
        BEGIN PERFORM pg_advisory_xact_lock(140002); RETURN true; END $$;
    CREATE VIEW evidence AS SELECT * FROM evidence_rows
     WHERE CASE WHEN kind='output' AND current_query() LIKE '%artifact_id%' THEN wait_for_output() ELSE true END;
    SELECT pg_advisory_lock(140002);").unwrap();
    let (during, blocked) = std::thread::scope(|scope| {
        let judge_call = scope.spawn(|| judge(&e, "between", "01-01"));
        let start = Instant::now();
        let waiting = |db: &mut postgres::Client, sql: &str| {
            db.query_one(sql, &[]).unwrap().get::<_, bool>(0)
        };
        while !waiting(
            &mut barrier,
            "SELECT EXISTS(SELECT FROM pg_stat_activity WHERE datname=current_database() AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",
        ) {
            assert!(
                start.elapsed() < Duration::from_secs(8),
                "no output barrier"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let writer = scope.spawn(|| {
            let ci = evidence(
                &e,
                "main-failure",
                "main_ci",
                json!({"sha":MERGE,"conclusion":"failure","source_ref":"actions/run/2"}),
            );
            let receipt = evidence(
                &e,
                "done",
                "followups",
                json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"ledger"}),
            );
            (ci.0, receipt.0)
        });
        let mut blocked = false;
        while !writer.is_finished() && start.elapsed() < Duration::from_secs(10) {
            if waiting(
                &mut barrier,
                "SELECT EXISTS(SELECT FROM pg_locks WHERE locktype='advisory' AND NOT granted AND objid<>140002 AND database=(SELECT oid FROM pg_database WHERE datname=current_database()))",
            ) {
                blocked = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        barrier
            .batch_execute("SELECT pg_advisory_unlock(140002)")
            .unwrap();
        let result = judge_call.join().unwrap();
        assert_eq!(writer.join().unwrap(), (201, 201));
        (result, blocked)
    });
    let after = judge(&e, "after", "01-01");
    let row=barrier.query_one("SELECT (SELECT count(*) FROM judgments WHERE outcome='accepted'),(SELECT count(*) FROM assignments WHERE assignment_id='WAIT')",&[]).unwrap();
    let counts = (row.get::<_, i64>(0), row.get::<_, i64>(1));
    println!(
        "P07 R14-2 blocked={blocked} concurrent={} after={} accepted/successor={counts:?}",
        during.1["outcome"], after.1["outcome"]
    );
    assert_eq!((during.0, after.0), (201, 201));
    assert!(blocked);
    assert_eq!(counts, (0, 0));
    assert_eq!(during.1["outcome"], "not_accepted");
    assert_eq!(after.1["outcome"], "not_accepted");
    // Each kind must independently wait for the evidence lock.
    for (kind, body) in [
        (
            "followups",
            json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"ledger"}),
        ),
        (
            "main_ci",
            json!({"sha":MERGE,"conclusion":"failure","source_ref":"actions/run/2"}),
        ),
    ] {
        barrier.batch_execute("BEGIN; SELECT pg_advisory_xact_lock(hashtextextended('delivery-evidence:repo-a',0))").unwrap();
        std::thread::scope(|scope| {
            let result = scope.spawn(|| evidence(&e, kind, kind, body));
            let start = Instant::now();
            let mut waiting = false;
            while !result.is_finished() && start.elapsed() < Duration::from_secs(6) {
                waiting=barrier.query_one("SELECT EXISTS(SELECT FROM pg_stat_activity WHERE datname=current_database() AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",&[]).unwrap().get(0);
                if waiting {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            barrier.batch_execute("COMMIT").unwrap();
            assert_eq!(result.join().unwrap().0, 201);
            assert!(waiting, "{kind}");
        });
    }
}

#[test]
fn p07_r14_bound_branch_departure_survives_a_return() {
    for approved in [true, false] {
        let Some((mut e, config, _dir, receiver)) = r11_fixture() else {
            return;
        };
        if approved {
            r10_verdict(&e, "approval", SHA1, 0, false);
        }
        let observe = |e: &Env, id, branch, sha| {
            evidence(
                e,
                id,
                "branch_head",
                json!({"sha":sha,"ref":branch,"source_ref":id}),
            )
        };
        let branch = "refs/heads/p07";
        let departures = |e: &Env| {
            e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get::<_,i64>(0)
        };
        assert_eq!(observe(&e, "a", branch, SHA1).0, 201);
        assert_eq!(
            observe(&e, "unrelated", "refs/heads/unrelated", SHA2).0,
            201
        );
        assert_eq!(departures(&e), 0);
        if approved {
            assert_eq!(judge(&e, "unrelated", "01-01").1["outcome"], "accepted");
        }
        assert_eq!(observe(&e, "b", branch, SHA2).0, 201);
        let count = departures(&e);
        println!("P07 R14-3 approved={approved} unrelated=0 departure={count}");
        assert_eq!(count, 1);
        r11_denied(&e, "at-b", true, 0);
        assert_eq!(observe(&e, "back", branch, SHA1).0, 201);
        e.reopen_github_server(config);
        assert_eq!(observe(&e, "b", branch, SHA2).0, 200);
        assert_eq!(departures(&e), 1);
        if !approved {
            assert_eq!(
                r10_verdict(&e, "late", SHA1, 0, false)["outcome"],
                "preserved_late"
            );
        }
        r11_denied(&e, "back-at-a", true, 0);
        assert!(receiver.try_recv().unwrap().is_none());
        assert_eq!(judge(&e, "blocked", "01-01").1["outcome"], "not_accepted");
        println!("P07 R14-3 approved={approved} A-B-A PUT=0 intents=0 restart=held");
    }
}

#[test]
fn p07_r14_invalidate_original_after_move_to_other_task() {
    let Some(mut e) = start() else { return };
    two_task_review(&e, 1);
    r11_develop(&e, 1, SHA2);
    let moved = assign(
        &e,
        "development",
        "D2",
        0,
        "01-02",
        SHA3,
        json!({"assignment_id":"D1","generation":1}),
    );
    assert_eq!(moved.0, 201, "{moved:?}");
    e.reopen_server(None);
    let release =
        |e: &Env, id, sha| e.post("assigner", REVIEW, &r10_event(id, "invalidate", sha, 0));
    assert_eq!(release(&e, "foreign", SHA3).0, 409);
    assert_eq!(release(&e, "original", SHA1).0, 409);
    let got = release(&e, "prior", SHA2);
    println!(
        "P07 R14-5 invalidate={} reverted={} foreign=409",
        got.0, got.1["revoked_assignment"]
    );
    assert_eq!(got.0, 201, "{got:?}");
    assert_eq!(
        got.1["revoked_assignment"],
        json!({"assignment_id":"G1","generation":0})
    );
    e.reopen_server(None);
    assert_eq!(release(&e, "prior", SHA2).0, 200);
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-02", SHA3, json!(null)).0,
        201
    );
    assert_eq!(
        r10_verdict(&e, "late", SHA1, 0, false)["outcome"],
        "preserved_late"
    );
    let row=e.db().query_one("SELECT (SELECT assignment_id FROM assignment_heads WHERE role='development'),(SELECT assignment_id FROM assignment_heads WHERE role='guardrail'),(SELECT issued FROM task_attempts WHERE task_id='01-01' AND role='development')",&[]).unwrap();
    assert_eq!(
        (
            row.get::<_, &str>(0),
            row.get::<_, &str>(1),
            row.get::<_, i64>(2)
        ),
        ("D2", "G2", 2)
    );
    println!("P07 R14-5 current=D2/G2 original_issued=2 old_claim=late");
}

#[test]
fn p07_r14_first_timeout_and_g5_order() {
    for early in [false, true] {
        let Some(mut e) = start() else { return };
        r10_start(&e, 0);
        let issue = |e: &Env, prev| assign(e, "guardrail", "G1", 1, "01-01", SHA1, prev);
        let before = early.then(|| issue(&e, json!({"assignment_id":"G1","generation":0})).0);
        age_pending_review(&e, 3600);
        let expired = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
        assert_eq!(expired.1["replacement_candidate"], true);
        e.reopen_server(None);
        let after = issue(&e, json!(null));
        let report = r10_decision(&e, "limit-POC-01-01-01-guardrail-c0");
        println!(
            "P07 R14-6 before={before:?} after={} notice={}",
            after.0, report["resume_condition"]
        );
        assert_eq!(before, early.then_some(409));
        assert_eq!(after.0, 202);
        assert_eq!(issue(&e, json!(null)).0, 409);
        for term in ["회수", "상한", "대체", "예산"] {
            assert!(report["resume_condition"].as_str().unwrap().contains(term));
        }
        let row=e.db().query_one("SELECT (SELECT count(*) FROM assignment_heads WHERE role='guardrail'),(SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'),(SELECT count(*) FROM assignments WHERE role='guardrail')",&[]).unwrap();
        assert_eq!(
            (
                row.get::<_, i64>(0),
                row.get::<_, i64>(1),
                row.get::<_, i64>(2)
            ),
            (0, 0, 1)
        );
    }
}

#[test]
fn p07_r14_departed_claims_are_history_even_before_revocation() {
    let Some(mut e) = start() else { return };
    r10_start(&e, 3);
    let send = |e: &Env, id| {
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim(id, "G1", 0, SHA1, 1, true),
        )
    };
    assert_eq!(send(&e, "earlier").1["counts_for_current_judgment"], true);
    r11_develop(&e, 1, SHA2);
    let old = send(&e, "earlier");
    let late = send(&e, "later");
    let mut event = r10_event("late", "reject", SHA1, 0);
    event["report_id"] = json!("later");
    event["report_revision"] = json!(1);
    let transition = e.post("assigner", REVIEW, &event);
    assert_eq!(transition.1["outcome"], "preserved_late");
    for restarted in [false, true] {
        if restarted {
            e.reopen_server(None);
        }
        let state = e.get("alice", "/v0/sprints/POC-01/state").1;
        let claims = state["latest_claims"].as_array().unwrap();
        let judged = judge(&e, if restarted { "after" } else { "before" }, "01-01");
        println!(
            "P07 R14-7 restart={restarted} previous={} late={} disposition={} claims={} outcome={}",
            old.1["counts_for_current_judgment"],
            late.1["counts_for_current_judgment"],
            late.1["disposition"],
            claims.len(),
            judged.1["outcome"]
        );
        assert_eq!(old.1["counts_for_current_judgment"], false);
        assert_eq!(late.1["counts_for_current_judgment"], false);
        assert_eq!(late.1["disposition"], "preserved_late");
        assert!(claims.is_empty());
        assert_eq!(judged.1["outcome"], "not_accepted");
        assert!(!judged.1["facts"]["inputs"].to_string().contains("claim:"));
        for (id, receipt) in [("earlier", &old.1), ("later", &late.1)] {
            assert_eq!(send(&e, id), (200, receipt.clone()));
            assert_eq!(receipt["attributed_target_sha"], SHA1);
        }
    }
}

// A closed PR must still retire a known stale approval. A response for
// another PR or another branch must never retire this PR's approval.
#[test]
fn p07_r15_closed_pull_preserves_only_bound_departures() {
    use std::time::Duration;
    let Some((mut e, config, _dir, receiver)) = r11_fixture() else {
        return;
    };
    r10_verdict(&e, "pass", SHA1, 0, false);
    assert_eq!(
        evidence(
            &e,
            "previous-a",
            "branch_head",
            json!({"sha":SHA1,"ref":"refs/heads/p07","source_ref":"prior"})
        )
        .0,
        201
    );
    let server = std::thread::spawn(move || {
        let (mut gets, mut puts) = (0, 0);
        while let Some(req) = receiver.recv_timeout(Duration::from_secs(2)).unwrap() {
            let data = if req.method() == &tiny_http::Method::Get {
                assert!(req.url().ends_with("/pulls/7"));
                gets += 1;
                json!({"number":if gets==1{8}else{7},"state":if gets<=3{"closed"}else{"open"},
                    "merged":false,"head":{"repo":{"full_name":"example/fixture"},"ref":if gets==2{"elsewhere"}else{"p07"},
                    "sha":if gets<=3{SHA2}else{SHA1}},"base":{"repo":{"full_name":"example/fixture"},"ref":"main"}})
            } else {
                puts += 1;
                json!({"merged":true,"sha":MERGE})
            };
            req.respond(tiny_http::Response::from_string(data.to_string()))
                .unwrap();
        }
        (gets, puts)
    });
    let send = |e: &Env, key| {
        e.post_k(
            "judge",
            "/v0/coordinator/github/merge",
            key,
            &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":SHA1,
        "pull_request":7,"assignment_id":"D1","generation":0}),
        )
    };
    let count = |e: &Env| {
        e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get::<_,i64>(0)
    };
    for key in ["other-pr", "other-branch"] {
        assert_eq!(send(&e, key).0, 409);
        assert_eq!(count(&e), 0);
    }
    let first = send(&e, "closed-b");
    e.reopen_github_server(config);
    let next = send(&e, "open-a");
    let calls = server.join().unwrap();
    println!(
        "P07 R15-1 closed={} reopened={} GET/PUT={calls:?} departures={}",
        first.0,
        next.0,
        count(&e)
    );
    assert_eq!((first.0, next.0, calls, count(&e)), (409, 409, (3, 0), 1));
    assert_eq!(judge(&e, "reopened", "01-01").1["outcome"], "not_accepted");
    assert_eq!(
        e.post(
            "assigner",
            REVIEW,
            &r10_event("release", "invalidate", SHA1, 0)
        )
        .0,
        201
    );
    let issue = || assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
    assert_eq!(issue().0, 409);
    assert_eq!(
        evidence(
            &e,
            "back-to-a",
            "branch_head",
            json!({"sha":SHA1,"ref":"refs/heads/p07","source_ref":"fresh"})
        )
        .0,
        201
    );
    assert_eq!(issue().0, 201);
}

#[test]
fn p07_r15_reassignment_needs_current_branch_at_issue_and_transition() {
    reassignment_confirmation(0);
}
fn reassignment_confirmation(upgrades: usize) {
    for returned in [true, false] {
        let Some((mut e, config, _dir, _receiver)) = r11_fixture() else {
            return;
        };
        let branch = |e: &Env, id, sha| {
            assert_eq!(
                evidence(
                    e,
                    id,
                    "branch_head",
                    json!({"sha":sha,"ref":"refs/heads/p07","source_ref":id})
                )
                .0,
                201
            )
        };
        branch(&e, "depart", SHA2);
        let invalidate =
            |e: &Env, id, sha| e.post("assigner", REVIEW, &r10_event(id, "invalidate", sha, 0));
        assert_eq!(invalidate(&e, "invalidate", SHA1).0, 201);
        e.reopen_github_server(config.clone());
        let issue = |e: &Env, sha| assign(e, "guardrail", "G1", 1, "01-01", sha, json!(null));
        let held = issue(&e, SHA1);
        println!("P07 R15-2 observed=B still_assigned=A issue={}", held.0);
        assert_eq!(held.0, 409);
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT issued FROM task_attempts WHERE role='guardrail'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
        let sha = if returned {
            branch(&e, "return", SHA1);
            SHA1
        } else {
            r11_develop(&e, 1, SHA2);
            assert_eq!(invalidate(&e, "match-b", SHA2).0, 201);
            SHA2
        };
        assert_eq!(issue(&e, sha).0, 201);
        let event = r10_event("fresh", "reassign", sha, 1);
        branch(&e, "moved-again", SHA3);
        for _ in 0..upgrades {
            ieo_coord::api::migrate(&mut e.db()).unwrap();
        }
        e.reopen_github_server(config);
        assert_eq!(e.post("assigner", REVIEW, &event).0, 409);
        branch(&e, "back-again", sha);
        let fresh = e.post("assigner", REVIEW, &event);
        if upgrades > 0 {
            println!(
                "P07 R26-8 returned={returned} upgrades={upgrades} status={}",
                fresh.0
            );
        }
        assert_eq!(fresh.1["phase"], "Pending", "{fresh:?}");
        assert_eq!(fresh.1["unauthorized_head_change"], true);
        println!(
            "P07 R15-2 return_to_A={returned} issue=201 changed_before_transition=409 confirmed=201"
        );
    }
}

#[test]
fn p07_r15_authorized_correction_retires_prior_claim_and_reproduction() {
    let Some(mut e) = start() else { return };
    r10_start(&e, 3);
    let queue = |e: &Env, id| {
        e.post("gr-a","/v0/agent/repro-requests",
        &json!({"request_id":id,"repo_id":"repo-a","assignment_id":"G1","generation":0,
        "target_sha":SHA1,"bundle_digest":"a".repeat(64),"command":["fixture"],"expected":"fixture"}))
    };
    assert_eq!(queue(&e, "queued-a").0, 202);
    assert_eq!(
        r10_verdict(&e, "reject", SHA1, 0, true)["phase"],
        "Correction"
    );
    r11_develop(&e, 1, SHA2);
    e.reopen_server(None);
    let report = |e: &Env, id| {
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim(id, "G1", 0, SHA1, 1, true),
        )
    };
    let late = report(&e, "late-a");
    let denied = queue(&e, "new-a-after-correction");
    println!(
        "P07 R15-3 before_new_review queue={} report={} current={}",
        denied.0, late.1["disposition"], late.1["counts_for_current_judgment"]
    );
    assert_eq!(denied.0, 409);
    assert_eq!(late.1["disposition"], "preserved_late");
    assert_eq!(
        report(&e, "claim-reject").1["counts_for_current_judgment"],
        false
    );
    assert_eq!(
        e.get("alice", "/v0/sprints/POC-01/state").1["latest_claims"],
        json!([])
    );
    assert!(
        !judge(&e, "in-correction", "01-01").1["facts"]["inputs"]
            .to_string()
            .contains("claim:")
    );
    let tmp = tempfile::tempdir().unwrap();
    let runner = ieo_supervisor::repro::Runner::new(
        tmp.path(),
        tmp.path(),
        tmp.path(),
        format!("sha256:{}", "1".repeat(64)),
    )
    .unwrap();
    ieo_coord::repro::tick(&mut e.db(), "repo-a", &runner).unwrap();
    assert_eq!(
        queue(&e, "queued-a").1["state"],
        "rejected_stale_generation"
    );
    assert_eq!(
        e.db()
            .query_one(
                "SELECT count(*) FROM repro_requests WHERE run_key IS NOT NULL",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
        0
    );
    assert_eq!(
        assign(
            &e,
            "guardrail",
            "G1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"G1","generation":0})
        )
        .0,
        201
    );
    let next = e.post(
        "assigner",
        REVIEW,
        &r10_event("corrected", "submit", SHA2, 1),
    );
    assert_eq!(next.1["unauthorized_head_change"], false, "{next:?}");
    e.reopen_server(None);
    assert_eq!(report(&e, "after-b").1["disposition"], "preserved_late");
    assert_eq!(
        r10_verdict(&e, "approve-b", SHA2, 1, false)["approved_head"],
        SHA2
    );
    r11_evidence(&e, SHA2, "corrected");
    assert_eq!(judge(&e, "final-b", "01-01").1["outcome"], "accepted");
    println!("P07 R15-3 stale=rejected_stale_generation runs=0 violation=false corrected=accepted");
}

#[test]
fn p07_r15_judgment_and_reconciled_merge_use_one_snapshot() {
    check_lost_merge(false);
}
#[test]
fn p07_r16_merge_reconciliation_remembers_intermediate_head() {
    check_lost_merge(true);
}
fn check_lost_merge(departure: bool) {
    use std::time::{Duration, Instant};
    let Some((mut e, config, _dir, receiver)) = github_review_fixture(false) else {
        return;
    };
    r10_verdict(&e, "approved", SHA1, 0, false);
    // Lose the reply to an authorized conditional PUT. Use the real
    // coordinator intent and leave no independent PR merge evidence.
    std::thread::scope(|scope| {
        let send =
            scope.spawn(|| {
                e.post_k("judge","/v0/coordinator/github/merge","merge-lost",
          &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":SHA1,
          "pull_request":7,"assignment_id":"D1","generation":0}))
            });
        let recv = || {
            receiver
                .recv_timeout(Duration::from_secs(8))
                .unwrap()
                .unwrap()
        };
        let get = recv();
        assert_eq!(get.method(), &tiny_http::Method::Get);
        assert!(get.url().ends_with("/pulls/7"));
        let pull = json!({"number":7,"state":"open","head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":SHA1},
            "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}});
        get.respond(tiny_http::Response::from_string(pull.to_string()))
            .unwrap();
        let mut put = recv();
        assert_eq!(put.method(), &tiny_http::Method::Put);
        assert!(put.url().ends_with("/pulls/7/merge"));
        let body: serde_json::Value = serde_json::from_reader(put.as_reader()).unwrap();
        assert_eq!(body["sha"], SHA1);
        put.respond(tiny_http::Response::from_string("truncated"))
            .unwrap();
        assert_eq!(send.join().unwrap().1["outcome"], "unknown");
    });
    if departure {
        for (pr, branch, count) in [
            (8, "p07", 0_i64),
            (7, "other", 0),
            (7, "p07", 1),
            (7, "p07", 1),
        ] {
            std::thread::scope(|scope| {
                let get = scope.spawn(|| {
                    e.post(
                        "judge",
                        "/v0/coordinator/github/reconcile",
                        &json!({"repo_id":"repo-a","request_id":"merge-lost"}),
                    )
                });
                let req = receiver
                    .recv_timeout(Duration::from_secs(8))
                    .unwrap()
                    .unwrap();
                assert_eq!(req.method(), &tiny_http::Method::Get);
                assert!(req.url().ends_with("/pulls/7"));
                let body = json!({"number":pr,"state":"open","merged":false,
                    "head":{"repo":{"full_name":"example/fixture"},"ref":branch,"sha":SHA2},
                    "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}});
                req.respond(tiny_http::Response::from_string(body.to_string()))
                    .unwrap();
                assert_eq!(get.join().unwrap().0, 202);
            });
            assert_eq!(e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get::<_,i64>(0),count);
        }
        e.reopen_github_server(config);
    }
    let mut barrier = e.db();
    // Pause the unresolved read inside its snapshot. The receipt query
    // following it must not see a commit that this read cannot see.
    barrier.batch_execute("ALTER TABLE github_write_intents RENAME TO original_intents;
      CREATE FUNCTION pause_unknown() RETURNS boolean LANGUAGE plpgsql VOLATILE AS $$
      BEGIN PERFORM pg_advisory_xact_lock(150004); RETURN true; END $$;
      CREATE VIEW github_write_intents AS SELECT * FROM original_intents
      WHERE CASE WHEN current_query() LIKE 'SELECT EXISTS(SELECT 1 FROM github_write_intents%' THEN pause_unknown() ELSE true END;
      SELECT pg_advisory_lock(150004);").unwrap();
    let server = std::thread::spawn(move || {
        for (path, data) in [
            (
                "/pulls/7".to_string(),
                json!({"number":7,"merged":true,"merge_commit_sha":MERGE,
            "head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":SHA1},
            "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}}),
            ),
            (
                format!("/compare/{MERGE}...main"),
                json!({"status":"identical","base_commit":{"sha":MERGE}}),
            ),
            (
                format!("/git/commits/{MERGE}"),
                json!({"sha":MERGE,"parents":[{"sha":SHA2},{"sha":SHA1}]}),
            ),
        ] {
            let req = receiver
                .recv_timeout(Duration::from_secs(12))
                .unwrap()
                .unwrap();
            assert_eq!(req.method(), &tiny_http::Method::Get);
            assert!(req.url().ends_with(&path));
            req.respond(tiny_http::Response::from_string(data.to_string()))
                .unwrap();
        }
    });
    let (during, restored, blocked) = std::thread::scope(|scope| {
        let first = scope.spawn(|| judge(&e, "during-loss", "01-01"));
        let start = Instant::now();
        let waiting = |db: &mut postgres::Client, sql: &str| {
            db.query_one(sql, &[]).unwrap().get::<_, bool>(0)
        };
        while !waiting(
            &mut barrier,
            "SELECT EXISTS(SELECT FROM pg_stat_activity WHERE datname=current_database() AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",
        ) {
            assert!(
                start.elapsed() < Duration::from_secs(6) && !first.is_finished(),
                "missing snapshot barrier"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let second = scope.spawn(|| {
            e.post(
                "judge",
                "/v0/coordinator/github/reconcile",
                &json!({"repo_id":"repo-a","request_id":"merge-lost"}),
            )
        });
        let mut blocked = false;
        while !second.is_finished() && start.elapsed() < Duration::from_secs(8) {
            if waiting(
                &mut barrier,
                "SELECT EXISTS(SELECT FROM pg_stat_activity WHERE datname=current_database() AND cardinality(pg_blocking_pids(pid))>0 AND NOT pg_backend_pid()=ANY(pg_blocking_pids(pid)))",
            ) {
                blocked = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        barrier
            .batch_execute("SELECT pg_advisory_unlock(150004)")
            .unwrap();
        (first.join().unwrap(), second.join().unwrap(), blocked)
    });
    server.join().unwrap();
    let after = judge(&e, "restored", "01-01");
    let receipt = |v: &serde_json::Value| {
        v["facts"]["inputs"]
            .to_string()
            .contains("github-write:merge-lost")
    };
    println!(
        "P07 R15-4 waited={blocked} during={} receipt={} after={} receipt={}",
        during.1["outcome"],
        receipt(&during.1),
        after.1["outcome"],
        receipt(&after.1)
    );
    assert_eq!(restored.1["outcome"], "merged", "{restored:?}");
    assert_eq!(during.1["outcome"], "not_accepted");
    assert!(during.1["merged_sha"].is_null() && !receipt(&during.1) && blocked);
    assert_eq!(
        after.1["outcome"],
        if departure {
            "not_accepted"
        } else {
            "accepted"
        },
        "{after:?}"
    );
    assert!(receipt(&after.1));
    if departure {
        println!("P07 R16-2 wrong_pr_ref=ignored departure=1 return=A merged=true accepted=false");
    }
}

#[test]
fn p07_r15_stopped_review_can_handoff_only_after_matching_end() {
    for dependent in [true, false] {
        let Some(mut e) = start() else { return };
        let digest = if dependent {
            let spec = ready_sprint(&e, 3);
            for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
                assert_eq!(assign(&e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
            }
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("first", "submit", SHA1, 0))
                    .0,
                201
            );
            spec["digest"].as_str().unwrap().to_owned()
        } else {
            r13_two_tasks(&e)
        };
        let next = |e: &Env| {
            assign(
                e,
                "guardrail",
                "G2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"G1","generation":3}),
            )
        };
        for (i, sha) in [SHA1, SHA2, SHA3, "4444444444444444444444444444444444444444"]
            .into_iter()
            .enumerate()
        {
            let n = i as u64;
            if n > 0 {
                for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
                    assert_eq!(
                        assign(
                            &e,
                            role,
                            id,
                            n,
                            "01-01",
                            sha,
                            json!({"assignment_id":id,"generation":n-1})
                        )
                        .0,
                        201
                    );
                }
                assert_eq!(
                    e.post(
                        "assigner",
                        REVIEW,
                        &r10_event(&format!("s-{n}"), "submit", sha, n)
                    )
                    .0,
                    201
                );
            }
            let d = format!("D-t-limit-{n}");
            let cp = |phase: &str, seq| {
                checkpoint(
                    seq,
                    n,
                    &digest,
                    json!({"role":"guardrail","assignment_id":"G1",
                "phase":phase,"session_id":format!("g-{n}"),"delivery_id":d,"target_sha":sha}),
                )
            };
            let save = |e: &Env, seq, raw| {
                e.post(
                    "sup-gr-a",
                    GUARD_CP,
                    &json!({"seq":seq,"checkpoint_json":raw}),
                )
            };
            let raw = cp("takeover", 2 * n + 1);
            ensure_delivery(&e, raw.as_bytes());
            e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ($1,1,'[]','accepted')",&[&d]).unwrap();
            let take = save(&e, 2 * n + 1, raw);
            assert_eq!(take.0, 201, "{take:?}");
            let verdict = r10_verdict(&e, &format!("rejection-{n}"), sha, n, true);
            if n == 3 {
                assert_eq!(verdict["phase"], "Blocked");
                assert_ne!(next(&e).0, 201);
            }
            let end = save(&e, 2 * n + 2, cp("after_run", 2 * n + 2));
            assert_eq!(end.0, 201, "{end:?}");
        }
        e.reopen_server(None);
        if !dependent {
            // An end checkpoint alone is insufficient. The latest
            // observation for that takeover must also be accepted.
            let result = |n: i32, outcome: &str| {
                e.db()
                    .execute(
                        "INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome)
                    VALUES ('D-t-limit-3',$1,'[]',$2)",
                        &[&n, &outcome],
                    )
                    .unwrap();
            };
            result(2, "unknown");
            assert_eq!(next(&e).0, 409);
            result(3, "accepted");
            println!("P07 R15-5 unfinished=held latest_delivery_unknown=409");
        }
        let got = next(&e);
        println!(
            "P07 R15-5 stopped=4 checkpoints=8 dependent={dependent} next={}",
            got.0
        );
        if dependent {
            assert!(got.1.to_string().contains("PREREQUISITE_UNMET"), "{got:?}");
            continue;
        }
        assert_eq!(got.0, 201, "{got:?}");
        assert_eq!(next(&e).0, 200);
        let row=e.db().query_one("SELECT (SELECT count(*) FROM role_checkpoints), (SELECT issued FROM task_attempts WHERE role='guardrail' AND task_id='01-01'), (SELECT count(*) FROM history WHERE action='guardrail.handoff'), (SELECT assignment_id FROM assignment_heads WHERE role='guardrail')",&[]).unwrap();
        assert_eq!(
            (
                row.get::<_, i64>(0),
                row.get::<_, i64>(1),
                row.get::<_, i64>(2),
                row.get::<_, &str>(3)
            ),
            (8, 4, 1, "G2")
        );
        assert_eq!(
            judge(&e, "still-blocked", "01-01").1["outcome"],
            "not_accepted"
        );
    }
}

#[test]
fn p07_r15_approved_overflow_cannot_consume_revocation_notice() {
    let Some(mut e) = start() else { return };
    r11_replacement(&e, 1, &[SHA1]);
    assert_eq!(
        r10_verdict(&e, "approve", SHA1, 1, false)["phase"],
        "Approved"
    );
    let early = assign(
        &e,
        "guardrail",
        "G1",
        2,
        "01-01",
        SHA1,
        json!({"assignment_id":"G1","generation":1}),
    );
    r11_develop(&e, 1, SHA2);
    let revoke = e.post(
        "assigner",
        REVIEW,
        &r10_event("revoke", "invalidate", SHA2, 1),
    );
    assert_eq!(revoke.1["revoked_assignment"]["generation"], 1);
    e.reopen_server(None);
    let request = |e: &Env| assign(e, "guardrail", "G1", 2, "01-01", SHA2, json!(null));
    let notice = request(&e);
    println!("P07 R15-6 early={} after_revoke={}", early.0, notice.0);
    assert_eq!((early.0, notice.0), (409, 202));
    assert_eq!(request(&e).0, 409);
    let stored = r10_decision(&e, notice.1["decision_event_id"].as_str().unwrap());
    for section in [
        &stored["body"]["options"],
        &stored["decision"]["options"],
        &stored["resume_condition"],
    ] {
        let message = section.to_string();
        assert!(!message.contains("유지된다"));
        for term in ["회수", "새 후보", "승인", "예산"] {
            assert!(message.contains(term), "{message}");
        }
    }
    r11_check_decision_counts(&e, 2);
}

// Exercise the last review with real supervisor checkpoints. Keep the
// fourth takeover open so each case can place the stop on either side.
const R16_LAST: &str = "5555555555555555555555555555555555555555";

fn r16_checkpoint(e: &Env, digest: &str, n: u64, sha: &str, end: bool) -> (u16, serde_json::Value) {
    r17_checkpoint(e, digest, n, sha, end, 2 * n + 1)
}
fn r17_checkpoint(
    e: &Env,
    digest: &str,
    n: u64,
    sha: &str,
    end: bool,
    takeover: u64,
) -> (u16, serde_json::Value) {
    let seq = takeover + u64::from(end);
    let d = format!("D-t-r16-{n}");
    let raw = checkpoint(
        seq,
        n,
        digest,
        json!({"role":"guardrail","assignment_id":"G1",
        "phase":if end {"after_run"} else {"takeover"},"session_id":format!("r16-{n}"),
        "delivery_id":d,"target_sha":sha}),
    );
    if !end {
        ensure_delivery(e, raw.as_bytes());
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ($1,1,'[]','accepted')",&[&d]).unwrap();
    }
    e.post(
        "sup-gr-a",
        GUARD_CP,
        &json!({"seq":seq,"checkpoint_json":raw}),
    )
}

fn r16_fourth(e: &Env, dependent: bool) -> String {
    review_four_rounds(e, dependent, 4)
}
fn review_four_rounds(e: &Env, dependent: bool, takeovers: u64) -> String {
    let digest = if dependent {
        let spec = ready_sprint(e, 4);
        for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
            assert_eq!(assign(e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
        }
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("first", "submit", SHA1, 0))
                .0,
            201
        );
        spec["digest"].as_str().unwrap().to_owned()
    } else {
        two_task_review(e, 4)
    };
    r17_open_fourth(e, digest, takeovers)
}

fn r17_open_fourth(e: &Env, digest: String, takeovers: u64) -> String {
    for (index, sha) in [SHA1, SHA2, SHA3, R16_LAST].into_iter().enumerate() {
        let n = index as u64;
        if n > 0 {
            r11_develop(e, n, sha);
            assert_eq!(
                assign(
                    e,
                    "guardrail",
                    "G1",
                    n,
                    "01-01",
                    sha,
                    json!({"assignment_id":"G1","generation":n-1})
                )
                .0,
                201
            );
            assert_eq!(
                e.post(
                    "assigner",
                    REVIEW,
                    &r10_event(&format!("submit-{n}"), "submit", sha, n)
                )
                .0,
                201
            );
        }
        if n < takeovers {
            let take = r16_checkpoint(e, &digest, n, sha, false);
            assert_eq!(take.0, 201, "{take:?}");
        }
        if n < 3 {
            assert_eq!(
                r10_verdict(e, &format!("no-{n}"), sha, n, true)["phase"],
                "Correction"
            );
            if n < takeovers {
                assert_eq!(r16_checkpoint(e, &digest, n, sha, true).0, 201);
            }
        }
    }
    digest
}

fn r16_next(e: &Env, guard: bool, vacant: bool) -> (u16, serde_json::Value) {
    let (role, id, old) = if guard {
        ("guardrail", "G2", "G1")
    } else {
        ("development", "D2", "D1")
    };
    assign(
        e,
        role,
        id,
        0,
        "01-02",
        SHA2,
        if vacant {
            json!(null)
        } else {
            json!({"assignment_id":old,"generation":3})
        },
    )
}

fn r16_finish_handoff(e: &mut Env, digest: &str, dev_gen: u64) {
    assert_eq!(
        assign(
            e,
            "development",
            "D2",
            0,
            "01-02",
            SHA2,
            json!({"assignment_id":"D1","generation":dev_gen})
        )
        .0,
        201
    );
    let mut submit = r10_event("second", "submit", SHA2, 0);
    submit["assignment_id"] = json!("G2");
    submit["task_id"] = json!("01-02");
    submit["pull_request"] = json!(8);
    assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
    e.reopen_server(None);
    let take = r13_takeover(e, digest, 9, "G2", SHA2, "takeover");
    assert_eq!(take.0, 201, "{take:?}");
    assert_eq!(r13_takeover(e, digest, 10, "G2", SHA2, "after_run").0, 201);
}

#[test]
fn p07_r16_generation_order_is_local_to_pinned_handoff() {
    for mismatch in [false, true] {
        let Some(mut e) = start() else { return };
        let digest = r16_fourth(&e, false);
        assert_eq!(
            r10_verdict(&e, "last", R16_LAST, 3, true)["phase"],
            "Blocked"
        );
        assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
        let stale = checkpoint(
            9,
            2,
            &digest,
            json!({"role":"guardrail","assignment_id":"G1",
            "phase":"takeover","session_id":"old-session","delivery_id":"D-t-r16-2","target_sha":SHA3}),
        );
        assert_eq!(
            e.post(
                "sup-gr-a",
                GUARD_CP,
                &json!({"seq":9,"checkpoint_json":stale})
            )
            .0,
            409
        );
        assert_eq!(r16_next(&e, true, false).0, 201);
        if mismatch {
            e.db().batch_execute("ALTER TABLE history DISABLE TRIGGER history_append_only;
                UPDATE history SET subject=subject || jsonb_build_object('checkpoint_sha256',repeat('0',64)) WHERE action='guardrail.handoff';
                ALTER TABLE history ENABLE TRIGGER history_append_only;").unwrap();
            assert_eq!(r13_takeover(&e, &digest, 9, "G2", SHA2, "takeover").0, 409);
        } else {
            r16_finish_handoff(&mut e, &digest, 3);
        }
    }
    println!("P07 R16-1 G1/3=8 G2/0=9,10 stale=409 mismatched_pin=409");
}

#[test]
fn p07_r16_accepted_prerequisite_cannot_survive_stop() {
    let Some(mut e) = start() else { return };
    let digest = r16_fourth(&e, true);
    assert_eq!(
        r10_verdict(&e, "passed", R16_LAST, 3, false)["phase"],
        "Approved"
    );
    r11_evidence(&e, R16_LAST, "passed");
    let first = judge(&e, "first-pass", "01-01");
    assert_eq!(first.1["outcome"], "accepted", "{first:?}");
    assert_eq!(
        r10_verdict(&e, "withdraw", R16_LAST, 3, true)["phase"],
        "Blocked"
    );
    assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
    e.reopen_server(None);
    let before = [r16_next(&e, false, false), r16_next(&e, true, false)];
    assert_eq!(judge(&e, "stopped", "01-01").1["outcome"], "not_accepted");
    for got in [
        before[0].clone(),
        before[1].clone(),
        r16_next(&e, false, false),
        r16_next(&e, true, false),
    ] {
        assert!(
            got.0 == 409 && got.1.to_string().contains("PREREQUISITE_UNMET"),
            "{got:?}"
        );
    }
    assert_eq!(
        e.db()
            .query_one(
                "SELECT array_agg(outcome ORDER BY event_seq) FROM judgments WHERE task_id='01-01'",
                &[]
            )
            .unwrap()
            .get::<_, Vec<String>>(0),
        ["accepted", "not_accepted"]
    );
    println!("P07 R16-3 historical=accepted latest=not_accepted before_after=409x4");
}

#[test]
fn p07_r16_terminal_revocation_allows_only_closed_independent_handoff() {
    for (timeout, dependent) in [(true, false), (false, false), (true, true)] {
        let Some(mut e) = start() else { return };
        let digest = r16_fourth(&e, dependent);
        assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
        let (action, sha) = if timeout {
            age_all_reviews(&e);
            ("timeout", R16_LAST)
        } else {
            r11_develop(&e, 4, SHA1);
            ("invalidate", SHA1)
        };
        let got = e.post("assigner", REVIEW, &r10_event("stop", action, sha, 3));
        assert_eq!(got.1["phase"], "Blocked", "{got:?}");
        assert!(got.1["decision_event_id"].is_string());
        e.reopen_server(None);
        let observe = |n: i32, outcome: &str| {
            e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-r16-3',$1,'[]',$2)",&[&n,&outcome]).unwrap();
        };
        observe(2, "unknown");
        assert_eq!(r16_next(&e, true, true).0, 409);
        observe(3, "accepted");
        let next = r16_next(&e, true, true);
        if dependent {
            assert!(
                next.0 == 409 && next.1.to_string().contains("PREREQUISITE_UNMET"),
                "{next:?}"
            );
        } else {
            assert_eq!(next.0, 201, "{next:?}");
            assert_eq!(r16_next(&e, true, true).0, 200);
            r16_finish_handoff(&mut e, &digest, if timeout { 3 } else { 4 });
        }
        println!(
            "P07 R16-4 action={action} unknown=409 dependent={dependent} next={}",
            next.0
        );
    }
}

fn r16_queue(e: &Env, id: &str, generation: u64, sha: &str) -> (u16, serde_json::Value) {
    e.post(
        "gr-a",
        "/v0/agent/repro-requests",
        &json!({"request_id":id,"repo_id":"repo-a",
    "assignment_id":"G1","generation":generation,"target_sha":sha,"bundle_digest":"a".repeat(64),
    "command":["fixture"],"expected":"fixture"}),
    )
}
fn r16_no_runs(e: &Env, id: &str, generation: u64, sha: &str) {
    let tmp = tempfile::tempdir().unwrap();
    let runner = ieo_supervisor::repro::Runner::new(
        tmp.path(),
        tmp.path(),
        tmp.path(),
        format!("sha256:{}", "1".repeat(64)),
    )
    .unwrap();
    ieo_coord::repro::tick(&mut e.db(), "repo-a", &runner).unwrap();
    assert_eq!(
        r16_queue(e, id, generation, sha).1["state"],
        "rejected_stale_generation"
    );
    assert_eq!(
        e.db()
            .query_one(
                "SELECT count(*) FROM repro_requests WHERE run_key IS NOT NULL",
                &[]
            )
            .unwrap()
            .get::<_, i64>(0),
        0
    );
}
fn r16_verify_push(e: &Env, old: &str, sha: &str, lost: bool) {
    let late = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("late-old", "G1", 0, old, 1, true),
    );
    let got = r16_queue(e, "after-push", 0, old);
    assert_eq!(got.0, 409, "{got:?}");
    assert_eq!(late.1["disposition"], "preserved_late");
    r16_no_runs(e, "before-push", 0, old);
    assert_eq!(e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1 AND response->>'unauthorized_head_change'='false'",&[&sha]).unwrap().get::<_,i64>(0),1);
    println!("P07 R16-5 lost={lost} prior=409 report=preserved_late runs=0 violation=false");
}

#[test]
fn p07_r16_stop_fences_reproduction_before_and_after_branch_change() {
    let Some(mut e) = start() else { return };
    let digest = r16_fourth(&e, false);
    assert_eq!(r16_queue(&e, "before-stop", 3, R16_LAST).0, 202);
    assert_eq!(
        r10_verdict(&e, "last", R16_LAST, 3, true)["phase"],
        "Blocked"
    );
    e.reopen_server(None);
    let first = r16_queue(&e, "after-stop", 3, R16_LAST);
    assert_eq!(
        evidence(
            &e,
            "movement",
            "branch_head",
            json!({"sha":SHA2,"ref":"refs/heads/p07","source_ref":"fixture"})
        )
        .0,
        201
    );
    let after = r16_queue(&e, "after-move", 3, R16_LAST);
    assert_eq!((first.0, after.0), (409, 409));
    r16_no_runs(&e, "before-stop", 3, R16_LAST);
    assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
    println!("P07 R16-6 stopped=409 moved=409 runs=0 receipt=preserved end=201");
}

fn r17_prerequisite_denied(got: (u16, serde_json::Value)) {
    assert!(
        got.0 == 409 && got.1.to_string().contains("PREREQUISITE_UNMET"),
        "{got:?}"
    );
}

#[test]
fn p07_r17_approval_withdrawal_fences_g1_before_transition() {
    for external in [false, true] {
        let Some(mut e) = start() else { return };
        if external {
            ready_sprint(&e, 3);
            r11_develop(&e, 0, SHA1);
            full_evidence(&e, SHA1, "github");
            assert_eq!(evidence(&e,"original","review",json!({"sha":SHA1,"reviewer":"peer","author":"dev","state":"approved","source_ref":"fixture"})).0,201);
        } else {
            r10_start(&e, 3);
            r10_verdict(&e, "accept", SHA1, 0, false);
            r11_evidence(&e, SHA1, "first");
        }
        let got = judge(&e, "pass", "01-01");
        assert_eq!(got.1["outcome"], "accepted", "{got:?}");
        if external {
            assert_eq!(evidence(&e,"withdraw","review",json!({"sha":SHA1,"reviewer":"peer","author":"dev","state":"dismissed","source_ref":"fixture"})).0,201);
        } else {
            for rev in [3, 2] {
                let got = e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("claim-accept", "G1", 0, SHA1, rev, rev == 3),
                );
                assert_eq!(got.0, 202, "{got:?}");
            }
        }
        for restart in [false, true] {
            if restart {
                e.reopen_server(None);
            }
            r17_prerequisite_denied(r13_next(&e, false));
            assert!(e.db().query_one("SELECT (SELECT assignment_id FROM assignment_heads WHERE role='development')='D1'
                AND NOT EXISTS(SELECT FROM task_attempts WHERE task_id='01-02') AND (SELECT count(*) FROM judgments)=1",&[]).unwrap().get::<_,bool>(0));
        }
        println!("P07 R17-1 external={external} withdrawal=409 restart=409 successor_attempts=0");
    }
}

#[test]
fn p07_r17_stopped_verified_result_is_not_acceptance() {
    for recorded in [true, false] {
        let Some(mut e) = start() else { return };
        let mut s = spec("repo-a", 5, 4);
        if recorded {
            s["tasks"][1]["prerequisites"][0]["required_state"] = json!("result_recorded");
        }
        s["digest"] = json!(ieo_spec::spec_digest(&s));
        let registered = e.post_k("alice", "/v0/sprints?mode=executable", "reg-r17-result", &s);
        assert_eq!(registered.0, 201, "{registered:?}");
        assert_eq!(
            e.post(
                "bob",
                "/v0/sprints/POC-01/revisions/5/semantic-review",
                &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
            )
            .0,
            201
        );
        for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
            assert_eq!(assign(&e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
        }
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("first", "submit", SHA1, 0))
                .0,
            201
        );
        let digest = r17_open_fourth(&e, s["digest"].as_str().unwrap().to_owned(), 4);
        assert_eq!(
            r10_verdict(&e, "fourth", R16_LAST, 3, true)["phase"],
            "Blocked"
        );
        assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
        r17_prerequisite_denied(r16_next(&e, false, false));
        assert_eq!(
            judge(&e, "verified-stop", "01-01").1["outcome"],
            "not_accepted"
        );
        e.reopen_server(None);
        let got = r16_next(&e, false, false);
        println!(
            "P07 R17-4 recorded={recorded} stop_only=409 not_accepted={}",
            got.0
        );
        if recorded {
            assert_eq!(got.0, 201, "{got:?}");
        } else {
            r17_prerequisite_denied(got);
        }
    }
}

#[test]
fn p07_r17_expired_replacement_can_yield_after_its_last_end() {
    for finish_late in [false, true] {
        let Some(mut e) = start() else { return };
        let digest = r13_two_tasks(&e);
        let expire = |e: &Env, n| {
            age_all_reviews(e);
            e.post(
                "assigner",
                REVIEW,
                &r10_event(&format!("expiry-{n}"), "timeout", SHA1, n),
            )
        };
        assert_eq!(expire(&e, 0).1["replacement_candidate"], true);
        let replace = |e: &Env, n| assign(e, "guardrail", "G1", n, "01-01", SHA1, json!(null));
        assert_eq!(replace(&e, 1).0, 201);
        assert_eq!(r17_checkpoint(&e, &digest, 1, SHA1, false, 1).0, 201);
        let close = |e: &Env| assert_eq!(r17_checkpoint(e, &digest, 1, SHA1, true, 1).0, 201);
        if !finish_late {
            close(&e);
        }
        let stop = expire(&e, 1);
        assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
        assert!(stop.1["decision_event_id"].is_string());
        e.reopen_server(None);
        assert_eq!(replace(&e, 2).0, 409);
        if finish_late {
            assert_eq!(r16_next(&e, true, true).0, 409);
            close(&e);
        }
        for (n, outcome) in [(2_i32, "unknown"), (3, "accepted")] {
            e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-r16-1',$1,'[]',$2)",&[&n,&outcome]).unwrap();
            if n == 2 {
                assert_eq!(r16_next(&e, true, true).0, 409);
            }
        }
        let next = r16_next(&e, true, true);
        assert_eq!(next.0, 201, "{next:?}");
        assert_eq!(r16_next(&e, true, true).0, 200);
        assert_eq!(r13_next(&e, false).0, 201);
        let mut second = r10_event("second", "submit", SHA2, 0);
        second["assignment_id"] = json!("G2");
        second["task_id"] = json!("01-02");
        second["pull_request"] = json!(8);
        assert_eq!(e.post("assigner", REVIEW, &second).0, 201);
        assert_eq!(r13_takeover(&e, &digest, 3, "G2", SHA2, "takeover").0, 201);
        assert_eq!(r13_takeover(&e, &digest, 4, "G2", SHA2, "after_run").0, 201);
        println!(
            "P07 R17-5 late_end={finish_late} replacement2=409 unknown=409 independent=201 replay=200 end=201"
        );
    }
}

#[test]
fn p07_r17_ref_reuse_does_not_reopen_handed_off_acceptance() {
    for completed in [true, false] {
        let Some(mut e) = start() else { return };
        let mut s = spec("repo-a", 5, 4);
        if !completed {
            s["tasks"][1]["prerequisites"] = json!([]);
        }
        s["digest"] = json!(ieo_spec::spec_digest(&s));
        assert_eq!(
            e.post_k("alice", "/v0/sprints?mode=executable", "r17-reuse", &s)
                .0,
            201
        );
        assert_eq!(
            e.post(
                "bob",
                "/v0/sprints/POC-01/revisions/5/semantic-review",
                &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
            )
            .0,
            201
        );
        r11_develop(&e, 0, SHA1);
        assert_eq!(
            assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
            201
        );
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("first", "submit", SHA1, 0))
                .0,
            201
        );
        let digest = s["digest"].as_str().unwrap();
        assert_eq!(r13_takeover(&e, digest, 1, "G1", SHA1, "takeover").0, 201);
        if completed {
            r10_verdict(&e, "approved", SHA1, 0, false);
            r11_evidence(&e, SHA1, "original");
            assert_eq!(
                judge(&e, "accepted-first", "01-01").1["outcome"],
                "accepted"
            );
            assert_eq!(r13_takeover(&e, digest, 2, "G1", SHA1, "after_run").0, 201);
        }
        let dev = |e: &Env, n: u64| {
            e.post(
                "assigner",
                "/v0/coordinator/assignments",
                &json!({
            "repo_id":"repo-a","role":"development","assignment_id":"D2","generation":n,
            "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-02","target_sha":SHA2,
            "expected_current":{"assignment_id":if n==0 {"D1"}else{"D2"},"generation":0},
            "branch_ref":"refs/heads/p07"}),
            )
        };
        assert_eq!(dev(&e, 0).0, 201);
        if completed {
            assert_eq!(r13_next(&e, true).0, 201);
            let mut submit = r10_event("second", "submit", SHA2, 0);
            submit["assignment_id"] = json!("G2");
            submit["task_id"] = json!("01-02");
            submit["pull_request"] = json!(8);
            assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
            let late = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("late", "G1", 0, SHA1, 1, true),
            );
            assert_eq!(late.1["disposition"], "preserved_late");
        }
        assert_eq!(
            evidence(
                &e,
                "new-head",
                "branch_head",
                json!({"ref":"refs/heads/p07","sha":SHA2,"source_ref":"fixture"})
            )
            .0,
            201
        );
        e.reopen_server(None);
        let count=e.db().query_one("SELECT count(*) FROM review_transitions WHERE task_id='01-01' AND request->>'action'='development_changed'",&[]).unwrap().get::<_,i64>(0);
        let next = dev(&e, 1);
        println!(
            "P07 R17-6 handed_off={completed} old_departures={count} followup={}",
            next.0
        );
        assert_eq!((count, next.0), (i64::from(!completed), 201));
    }
}

#[test]
fn p07_r17_second_push_supersedes_first_observation() {
    for recover in [false, true] {
        r17_push_sequence(Some(recover));
    }
}
#[test]
fn p07_r17_incomplete_push_reconciliation_retires_departed_candidate() {
    r17_push_sequence(None);
}

#[test]
fn p07_r18_first_push_binds_review_before_submit() {
    for preissued in [false, true] {
        push_sequence(PushCase::BeforeSubmit(preissued));
    }
}
#[test]
fn p07_r18_refused_push_keeps_bound_pr_observation() {
    push_sequence(PushCase::Refused);
}
enum PushCase {
    Shared(&'static str),
    Correction(Option<bool>),
    BeforeSubmit(bool),
    FirstRefused(bool),
    ObservedBeforePush(bool),
    Refused,
}
// All commits travel through a real Git bundle and a local bare remote.
// None loses the first receipt and withholds the ref read. Some(lost)
// publishes a second correction before the first review can start.
fn r17_push_sequence(second: Option<bool>) {
    push_sequence(PushCase::Correction(second));
}
fn push_sequence(scenario: PushCase) {
    let second = match scenario {
        PushCase::Correction(mode) => mode,
        _ => Some(false),
    };

    if base_config().is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("dev");
    let remote = dir.path().join("remote");
    for p in [&repo, &remote] {
        std::fs::create_dir(p).unwrap();
    }
    fixture_git(&repo, &["init", "-b", "p07"]);
    fixture_git(&remote, &["init", "--bare"]);
    let commit = |label: &str| {
        fixture_git(&repo, &["commit", "--allow-empty", "-m", label]);
        fixture_git(&repo, &["rev-parse", "HEAD"])
    };
    let a = commit("original");
    fixture_git(
        &repo,
        &["push", remote.to_str().unwrap(), "HEAD:refs/heads/p07"],
    );
    let b = commit("first");
    let c = commit("second");
    let token = dir.path().join("fixture");
    let bundle = dir.path().join("candidate.bundle");
    std::fs::write(&token, "fixture").unwrap();
    fixture_git(
        &repo,
        &["bundle", "create", bundle.to_str().unwrap(), "HEAD"],
    );
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let config = ieo_coord::github_write::Config::loopback(
        server.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","push_token_file":token,
        "push_bundle_file":bundle,"merge_token_file":token,"required_checks":["fixture/check"]}}),
        remote.clone(),
    );
    let mut e = start_with_github(Some(config.clone())).unwrap();
    if let PushCase::Shared(phase) = scenario {
        return r22_shared(&mut e, phase, (&server, config), &remote, &a, &b);
    }
    ready_sprint(&e, 4);
    if let PushCase::ObservedBeforePush(_) = scenario {
        fixture_git(
            &repo,
            &[
                "push",
                remote.to_str().unwrap(),
                &format!("{b}:refs/heads/p07"),
            ],
        );
        r11_develop(&e, 0, &b);
        let mut open = r10_event("open", "open", &b, 0);
        open["assignment_id"] = json!("D1");
        assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
        assert_eq!(r19_guard(&e, 0, &b).0, 201);
    } else {
        r11_develop(&e, 0, &a);
        if let PushCase::BeforeSubmit(preissued) = scenario {
            let mut open = r10_event("open", "open", &a, 0);
            open["assignment_id"] = json!("D1");
            let got = e.post("assigner", REVIEW, &open);
            assert_eq!(got.0, 201, "{got:?}");
            if preissued {
                assert_eq!(
                    assign(&e, "guardrail", "G1", 0, "01-01", &a, json!(null)).0,
                    201
                );
            }
        } else {
            assert_eq!(
                assign(&e, "guardrail", "G1", 0, "01-01", &a, json!(null)).0,
                201
            );
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("initial", "submit", &a, 0))
                    .0,
                201
            );
            assert_eq!(
                r10_verdict(&e, "rejected", &a, 0, true)["phase"],
                "Correction"
            );
        }
    }
    let reply = |url: &str, body: serde_json::Value, status: u16| {
        let req = server
            .recv_timeout(std::time::Duration::from_secs(8))
            .unwrap()
            .unwrap();
        assert_eq!(req.method(), &tiny_http::Method::Get);
        assert!(req.url().ends_with(url), "{}", req.url());
        req.respond(tiny_http::Response::from_string(body.to_string()).with_status_code(status))
            .unwrap();
    };
    let pull = |pr: i32, branch: &str, head: &str| {
        reply(
            "/pulls/7",
            json!({"number":pr,"state":"open",
        "head":{"repo":{"full_name":"example/fixture"},"ref":branch,"sha":head},
        "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}}),
            200,
        )
    };
    let push = |e: &Env, key: &str, n: u64, prior: &str, sha: &str, lose: bool| {
        if lose {
            e.db().batch_execute("CREATE FUNCTION lose_result() RETURNS trigger LANGUAGE plpgsql AS
                $$ BEGIN RAISE EXCEPTION 'fixture lost result'; END; $$;
                CREATE TRIGGER drop_receipt BEFORE UPDATE ON github_write_intents FOR EACH ROW EXECUTE FUNCTION lose_result();").unwrap();
        }
        let got = std::thread::scope(|scope| {
            let send = scope.spawn(|| {
                e.post_k(
                    "dev-a",
                    "/v0/coordinator/github/push",
                    key,
                    &json!({
                "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":sha,
                "pull_request":7,"assignment_id":"D1","generation":n}),
                )
            });
            pull(7, "p07", prior);
            send.join().unwrap()
        });
        assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), sha);
        if lose {
            assert_eq!(got.0, 500, "{got:?}");
            e.db()
                .batch_execute("DROP TRIGGER drop_receipt ON github_write_intents")
                .unwrap();
        } else {
            assert_eq!(got.1["outcome"], "pushed", "{got:?}");
        }
    };
    let reconcile = |e: &Env, key: &str, pr, branch: &str, head: &str, status: Option<u16>| {
        std::thread::scope(|scope| {
            let send = scope.spawn(|| {
                e.post(
                    "judge",
                    "/v0/coordinator/github/reconcile",
                    &json!({"repo_id":"repo-a","request_id":key}),
                )
            });
            pull(pr, branch, head);
            if let Some(status) = status {
                reply(
                    "/git/ref/heads/p07",
                    json!({"ref":"refs/heads/p07","object":{"sha":head}}),
                    status,
                );
            }
            send.join().unwrap()
        })
    };
    if second.is_none() {
        assert_eq!(r16_queue(&e, "before-push", 0, &a).0, 202);
    }
    if let PushCase::ObservedBeforePush(returned) = scenario {
        // B is the candidate. A is its ancestor. Exercise an actual
        // fast-forward back to B as well as a no-change control.
        if returned {
            fixture_git(
                &repo,
                &[
                    "push",
                    "--force",
                    remote.to_str().unwrap(),
                    &format!("{a}:refs/heads/p07"),
                ],
            );
        }
        let old = r10_claim("early-push", "G1", 0, &b, 1, false);
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &old).1["counts_for_current_judgment"],
            true
        );
        push(
            &e,
            "back-to-candidate",
            0,
            if returned { &a } else { &b },
            &b,
            false,
        );
        e.reopen_github_server(config);
        let submit = e.post(
            "assigner",
            REVIEW,
            &r10_event("push-submit", "submit", &b, 0),
        );
        let receipt = e.post("gr-a", "/v0/agent/reports", &old);
        println!(
            "P07 R20-2 returned={returned} submit={} current={}",
            submit.0, receipt.1["counts_for_current_judgment"]
        );
        assert_eq!(receipt.1["counts_for_current_judgment"], !returned);
        let mut approval = r10_event("push-approve", "approve", &b, 0);
        approval["report_id"] = json!("early-push");
        approval["report_revision"] = json!(1);
        let decision = e.post("assigner", REVIEW, &approval);
        if returned {
            r19_mismatch(submit);
            assert_eq!(decision.0, 409, "{decision:?}");
            assert_eq!(r19_guard(&e, 1, &b).0, 201);
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("new-guard", "submit", &b, 1))
                    .0,
                201
            );
            assert_eq!(
                r10_verdict(&e, "only-new", &b, 1, false)["phase"],
                "Approved"
            );
        } else {
            assert_eq!(submit.0, 201, "{submit:?}");
            assert_eq!(decision.1["phase"], "Approved");
        }
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM github_write_intents WHERE result->>'outcome'='pushed'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
        return;
    }
    if let PushCase::FirstRefused(confirm_push) = scenario {
        // The PR GET succeeded but the candidate is absent from the bundle.
        let missing = commit("not in bundle");
        let got = std::thread::scope(|scope| {
            let send=scope.spawn(||e.post_k("dev-a","/v0/coordinator/github/push","first-refusal",
                &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":missing,
                    "pull_request":7,"assignment_id":"D1","generation":0})));
            pull(7, "p07", &a);
            send.join().unwrap()
        });
        assert_eq!(got.0, 409, "{got:?}");
        assert_eq!(got.1["reason"], "candidate_bundle_unavailable");
        assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), a);
        assert_eq!(e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",&[]).unwrap().get::<_,i64>(0),0);
        r11_develop(&e, 1, &missing);
        e.reopen_github_server(config.clone());
        let guard = r19_guard(&e, 1, &missing);
        println!(
            "P07 R19-4 refused=409 confirm_push={confirm_push} stale={}",
            guard.0
        );
        r19_mismatch(guard);
        assert_eq!(
            e.post(
                "assigner",
                REVIEW,
                &r10_event("early", "submit", &missing, 1)
            )
            .0,
            409
        );
        if confirm_push {
            fixture_git(
                &repo,
                &["bundle", "create", bundle.to_str().unwrap(), "HEAD"],
            );
            push(&e, "confirmed", 1, &a, &missing, false);
        } else {
            fixture_git(
                &repo,
                &["push", remote.to_str().unwrap(), "HEAD:refs/heads/p07"],
            );
            r19_branch(&e, "observed-b", &missing);
        }
        e.reopen_github_server(config);
        assert_eq!(r19_guard(&e, 1, &missing).0, 201);
        let next = e.post(
            "assigner",
            REVIEW,
            &r10_event("current", "submit", &missing, 1),
        );
        assert_eq!(next.0, 201, "{next:?}");
        assert_eq!(next.1["unauthorized_head_change"], false);
        return;
    }
    push(&e, "push-first", 0, &a, &b, second.is_none());

    if let PushCase::BeforeSubmit(preissued) = scenario {
        e.reopen_github_server(config);
        let stale = if preissued {
            e.post("assigner", REVIEW, &r10_event("stale-a", "submit", &a, 0))
        } else {
            assign(&e, "guardrail", "G1", 0, "01-01", &a, json!(null))
        };
        assert_eq!(stale.0, 409, "{stale:?}");
        assert_eq!(code(&stale.1), "REVIEW_HEAD_MISMATCH");
        if preissued {
            assert_eq!(r16_queue(&e, "before-submit-old", 0, &a).0, 409);
            let late = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("stale", "G1", 0, &a, 1, false),
            );
            assert_eq!(late.1["disposition"], "preserved_late", "{late:?}");
        }
        r11_develop(&e, 1, &b);
        let prev = if preissued {
            json!({"assignment_id":"G1","generation":0})
        } else {
            json!(null)
        };
        let n = u64::from(preissued);
        let issued = assign(&e, "guardrail", "G1", n, "01-01", &b, prev);
        assert_eq!(issued.0, 201, "{issued:?}");
        let current = e.post("assigner", REVIEW, &r10_event("current-b", "submit", &b, n));
        assert_eq!(current.0, 201, "{current:?}");
        assert_eq!(current.1["unauthorized_head_change"], false);
        assert_eq!(r16_queue(&e, "after-submit-current", n, &b).0, 202);
        println!("P07 R18-3 issued_before_push={preissued} old=409 current=201 repro=202");
        return;
    }
    let Some(lose) = second else {
        e.reopen_github_server(config.clone());
        for (pr, branch, head) in [(8, "p07", &b), (7, "other", &b), (7, "p07", &a)] {
            assert_eq!(reconcile(&e, "push-first", pr, branch, head, None).0, 202);
            assert_eq!(e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",&[]).unwrap().get::<_,i64>(0),0);
        }
        let unknown = reconcile(&e, "push-first", 7, "p07", &b, Some(503));
        assert_eq!(unknown.0, 202);
        assert_eq!(unknown.1["outcome"], "unknown");
        e.reopen_github_server(config);
        r16_verify_push(&e, &a, &b, true);
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM github_write_intents WHERE result IS NULL",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
        println!("P07 R17-3 unrelated=ignored ref=503 unknown=202 old=409 runs=0");
        return;
    };
    r11_develop(&e, 1, &b);
    let guard = |e: &Env, n: u64, sha: &str| {
        assign(
            e,
            "guardrail",
            "G1",
            n,
            "01-01",
            sha,
            json!({"assignment_id":"G1","generation":n-1}),
        )
    };
    assert_eq!(guard(&e, 1, &b).0, 201);
    if matches!(scenario, PushCase::Refused) {
        // The upstream writer moves the mock ref to C independently of D.
        fixture_git(
            &repo,
            &["push", remote.to_str().unwrap(), "HEAD:refs/heads/p07"],
        );
        let missing = commit("not in bundle");
        for (pr, branch, key) in [
            (8, "p07", "different-pr"),
            (7, "other", "different-ref"),
            (7, "p07", "refused"),
        ] {
            let got = std::thread::scope(|scope| {
                let send=scope.spawn(||e.post_k("dev-a","/v0/coordinator/github/push",key,
                    &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":missing,
                        "pull_request":7,"assignment_id":"D1","generation":1})));
                pull(pr, branch, &c);
                send.join().unwrap()
            });
            assert_eq!(got.0, 409, "{got:?}");
            if key == "refused" {
                assert_eq!(got.1["reason"], "candidate_bundle_unavailable");
            } else {
                assert_eq!(got.1["reason"], "pull_request_binding_mismatch");
                assert!(!e.db().query_one("SELECT EXISTS(SELECT FROM history WHERE action='review.push_observed' AND subject->>'head_sha'=$1)",&[&c]).unwrap().get::<_,bool>(0));
            }
        }
        assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), c);
    } else {
        push(&e, "push-second", 1, &b, &c, lose);
    }
    if lose {
        e.reopen_github_server(config.clone());
        assert_eq!(
            reconcile(&e, "push-second", 7, "p07", &c, Some(200)).1["outcome"],
            "pushed"
        );
    }
    e.reopen_github_server(config);
    let stale = e.post("assigner", REVIEW, &r10_event("stale", "submit", &b, 1));
    assert_eq!(stale.0, 409, "{stale:?}");
    assert!(stale.1.to_string().contains("REVIEW_HEAD_MISMATCH"));
    assert_eq!(guard(&e, 2, &b).0, 409);
    r11_develop(&e, 2, &c);
    assert_eq!(guard(&e, 2, &c).0, 201);
    let current = e.post("assigner", REVIEW, &r10_event("current", "submit", &c, 2));
    assert_eq!(current.0, 201, "{current:?}");
    assert_eq!(current.1["unauthorized_head_change"], false);
    if matches!(scenario, PushCase::Refused) {
        println!("P07 R18-4 refused=409 B=409 C=201 violation=false");
    } else {
        println!("P07 R17-2 second_recovered={lose} B=409 C=201 violation=false");
    }
}

// R18 exercises G1 through the ordinary coordinator assignment endpoint.
fn r18_review(e: &Env, id: &str, sha: &str, state: &str, pr: bool) {
    let mut body =
        json!({"sha":sha,"reviewer":"peer","author":"dev","state":state,"source_ref":"fixture"});
    if pr {
        body["pull_request"] = json!(7);
    }
    let got = evidence(e, id, "review", body);
    assert_eq!(got.0, 201, "{got:?}");
}

fn r18_plan(e: &Env, recorded: bool) {
    r18_register(e, recorded);
    r11_develop(e, 0, SHA1);
}

fn r18_register(e: &Env, recorded: bool) {
    let mut s = spec("repo-a", 5, 4);
    s["tasks"][2]["prerequisites"] = json!([]);
    if recorded {
        s["tasks"][1]["prerequisites"][0]["required_state"] = json!("result_recorded");
    }
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    let reg = e.post_k("alice", "/v0/sprints?mode=executable", "r18-register", &s);
    assert_eq!(reg.0, 201, "{reg:?}");
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
}

#[test]
fn p07_r18_external_acceptance_requires_latest_development_sha() {
    for recorded in [false, true] {
        let Some(mut e) = start() else { return };
        r18_plan(&e, recorded);
        full_evidence(&e, SHA1, "a");
        r18_review(&e, "approve-a", SHA1, "approved", false);
        assert_eq!(judge(&e, "verdict-a", "01-01").1["outcome"], "accepted");
        r11_develop(&e, 1, SHA2);
        r18_review(&e, "reject-b", SHA2, "changes_requested", false);
        let next = |e: &Env| {
            assign(
                e,
                "development",
                "D2",
                0,
                "01-02",
                SHA3,
                json!({"assignment_id":"D1","generation":1}),
            )
        };
        e.reopen_server(None);
        if !recorded {
            r17_prerequisite_denied(next(&e));
            assert!(
                e.db()
                    .query_one(
                        "SELECT NOT EXISTS (SELECT FROM task_attempts WHERE task_id='01-02')
                  AND (SELECT generation FROM assignment_heads WHERE role='development')=1",
                        &[]
                    )
                    .unwrap()
                    .get::<_, bool>(0)
            );
            full_evidence(&e, SHA2, "b");
            r18_review(&e, "approve-b", SHA2, "approved", false);
            r17_prerequisite_denied(next(&e));
            assert_eq!(judge(&e, "verdict-b", "01-01").1["outcome"], "accepted");
        }
        let got = next(&e);
        assert_eq!(got.0, 201, "{got:?}");
        println!("P07 R18-1 result_recorded={recorded} new_assignment=201");
    }
}

#[test]
fn p07_r18_historical_rejection_cannot_overrule_new_external_acceptance() {
    for reject_before in [true, false] {
        let Some(mut e) = start() else { return };
        r18_plan(&e, false);
        assert_eq!(
            assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
            201
        );
        let reject = || {
            let got = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("reject", "G1", 0, SHA1, 1, true),
            );
            assert_eq!(got.1["disposition"], "current", "{got:?}");
        };
        let handoff = || {
            assert_eq!(
                assign(
                    &e,
                    "guardrail",
                    "G2",
                    0,
                    "01-03",
                    SHA3,
                    json!({"assignment_id":"G1","generation":0})
                )
                .0,
                201
            )
        };
        if reject_before {
            reject();
            handoff();
        }
        full_evidence(&e, SHA1, "external");
        r18_review(&e, "approve", SHA1, "approved", false);
        let decision = judge(&e, "external", "01-01");
        assert_eq!(decision.1["outcome"], "accepted", "{decision:?}");
        if !reject_before {
            reject();
            r17_prerequisite_denied(r13_next(&e, false));
            handoff();
        }
        e.reopen_server(None);
        let got = r13_next(&e, false);
        if reject_before {
            assert_eq!(got.0, 201, "{got:?}");
        } else {
            r17_prerequisite_denied(got);
        }
        println!("P07 R18-6 earlier_rejection={reject_before} after_restart=checked");
    }
}

// Freeze Y between the Guardrail claim and the external reviews in X.
// Neither before nor after the ordered writes can both reviews support G1.
#[test]
fn p07_r18_cross_repo_prerequisite_reads_one_review_state() {
    use std::time::{Duration, Instant};
    let Some(mut e) = start() else { return };
    r10_start(&e, 3);
    r10_verdict(&e, "accepted", SHA1, 0, false);
    r11_evidence(&e, SHA1, "a");
    assert_eq!(judge(&e, "pass", "01-01").1["outcome"], "accepted");
    let mut s = spec("repo-b", 1, 3);
    s["sprint_id"] = json!("P06-B");
    s["tasks"] = json!([s["tasks"][1]]);
    s["tasks"][0]["task_id"] = json!("00-02");
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    let reg = e.post_k("carol", "/v0/sprints?mode=executable", "r18-b-register", &s);
    assert_eq!(reg.0, 201, "{reg:?}");
    assert_eq!(
        e.post(
            "p06-reviewer-b",
            "/v0/sprints/P06-B/revisions/1/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
    let next = |e: &Env| {
        e.post("assigner","/v0/coordinator/assignments",
            &json!({"repo_id":"repo-b","role":"development","assignment_id":"B1","generation":0,
                "sprint_id":"P06-B","sprint_revision":1,"task_id":"00-02","target_sha":SHA3,"expected_current":null}))
    };
    r18_review(&e, "external-reject", SHA1, "changes_requested", true);
    r17_prerequisite_denied(next(&e));
    let mut barrier = e.db();
    barrier.batch_execute("ALTER TABLE review_transitions RENAME TO r18_rows;
    CREATE FUNCTION r18_gate() RETURNS boolean LANGUAGE plpgsql VOLATILE AS $$
        BEGIN PERFORM pg_advisory_xact_lock(180002); RETURN true; END $$;
    CREATE VIEW review_transitions AS SELECT * FROM r18_rows
      WHERE CASE WHEN current_query() LIKE 'SELECT (request->>%pull_request%' THEN r18_gate() ELSE true END;
    SELECT pg_advisory_lock(180002);").unwrap();
    let (got, blocked) = std::thread::scope(|scope| {
        let reader = scope.spawn(|| next(&e));
        let start = Instant::now();
        let mut waits = |gate: bool| {
            barrier.query_one(
            "SELECT EXISTS(SELECT FROM pg_locks WHERE database=(SELECT oid FROM pg_database WHERE datname=current_database())
               AND locktype='advisory' AND NOT granted AND (objid=180002)=$1)",&[&gate]).unwrap().get::<_,bool>(0)
        };
        while !waits(true) && !reader.is_finished() && start.elapsed() < Duration::from_secs(8) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let reached = waits(true);
        let writer = scope.spawn(|| {
            let sent = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("claim-accepted", "G1", 0, SHA1, 2, true),
            );
            assert_eq!(sent.0, 202, "{sent:?}");
            r18_review(&e, "external-dismiss", SHA1, "dismissed", true);
        });
        while !writer.is_finished() && !waits(false) && start.elapsed() < Duration::from_secs(12) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let blocked = waits(false);
        barrier
            .batch_execute("SELECT pg_advisory_unlock(180002)")
            .unwrap();
        let result = reader.join().unwrap();
        writer.join().unwrap();
        assert!(reached, "no PR read barrier: {result:?}");
        (result, blocked)
    });
    println!("P07 R18-2 blocked={blocked} concurrent={}", got.0);
    r17_prerequisite_denied(got);
    assert!(blocked);
    barrier.batch_execute("DROP VIEW review_transitions; ALTER TABLE r18_rows RENAME TO review_transitions; DROP FUNCTION r18_gate()").unwrap();
    e.reopen_server(None);
    r17_prerequisite_denied(next(&e));
    assert!(
        e.db()
            .query_one(
                "SELECT NOT EXISTS(SELECT FROM assignments WHERE repo_id='repo-b')
             AND NOT EXISTS(SELECT FROM task_attempts WHERE task_id='00-02')",
                &[]
            )
            .unwrap()
            .get::<_, bool>(0)
    );
    let approve = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("claim-accepted", "G1", 0, SHA1, 3, false),
    );
    assert_eq!(approve.0, 202);
    assert_eq!(judge(&e, "refreshed", "01-01").1["outcome"], "accepted");
    // No lock inversion when X already owns a scope and may need registry.
    for role in ["development", "guardrail"] {
        let mut held = barrier.transaction().unwrap();
        held.query_one(
            "SELECT pg_advisory_xact_lock(hashtextextended($1,0))",
            &[&format!("scope:repo-a:{role}")],
        )
        .unwrap();
        r17_prerequisite_denied(next(&e));
        held.rollback().unwrap();
    }
    assert_eq!(next(&e).0, 201);
    assert_eq!(next(&e).0, 200);
}

#[test]
fn p07_r18_unclaimed_replacement_retains_last_closed_checkpoint() {
    for control in ["unclosed", "unknown", "accepted", "none", "not_accepted"] {
        let Some(mut e) = start() else { return };
        let digest = r13_two_tasks(&e);
        assert_eq!(r17_checkpoint(&e, &digest, 0, SHA1, false, 1).0, 201);
        if control != "unclosed" {
            assert_eq!(r17_checkpoint(&e, &digest, 0, SHA1, true, 1).0, 201);
        }
        let expire = |n| {
            age_all_reviews(&e);
            e.post(
                "assigner",
                REVIEW,
                &r10_event(&format!("expire-{n}"), "timeout", SHA1, n),
            )
        };
        assert_eq!(expire(0).1["replacement_candidate"], true);
        let replacement = assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
        assert_eq!(replacement.0, 201, "{replacement:?}");
        if matches!(control, "unknown" | "accepted" | "not_accepted") {
            let raw = checkpoint(
                3,
                1,
                &digest,
                json!({"role":"guardrail","assignment_id":"G1","phase":"takeover",
                "session_id":"no-takeover","delivery_id":"D-t-unclaimed","target_sha":SHA1}),
            );
            ensure_delivery(&e, raw.as_bytes());
            e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-unclaimed',1,'[]',$1)",&[&control]).unwrap();
        }
        let stop = expire(1);
        if control == "unknown" {
            assert_eq!(stop.0, 409, "{stop:?}");
            assert_eq!(
                assign(
                    &e,
                    "guardrail",
                    "G2",
                    0,
                    "01-02",
                    SHA2,
                    json!({"assignment_id":"G1","generation":1})
                )
                .0,
                409
            );
            continue;
        }
        assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
        assert!(stop.1["decision_event_id"].is_string());
        e.reopen_server(None);
        assert_eq!(
            assign(&e, "guardrail", "G1", 2, "01-01", SHA1, json!(null)).0,
            409
        );
        let got = r16_next(&e, true, true);
        println!("P07 R18-5 replacement={control} next={}", got.0);
        if matches!(control, "accepted" | "unclosed") {
            assert_eq!(got.0, 409, "{got:?}");
            continue;
        }
        assert_eq!(got.0, 201, "{got:?}");
        assert_eq!(r16_next(&e, true, true).0, 200);
        assert_eq!(r13_next(&e, false).0, 201);
        let mut second = r10_event("next", "submit", SHA2, 0);
        second["assignment_id"] = json!("G2");
        second["task_id"] = json!("01-02");
        second["pull_request"] = json!(8);
        assert_eq!(e.post("assigner", REVIEW, &second).0, 201);
        assert_eq!(r13_takeover(&e, &digest, 3, "G2", SHA2, "takeover").0, 201);
        assert_eq!(r13_takeover(&e, &digest, 4, "G2", SHA2, "after_run").0, 201);
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM history WHERE action='guardrail.handoff'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
    }
}

fn r19_guard(e: &Env, n: u64, head: &str) -> (u16, serde_json::Value) {
    let prev = if n == 0 {
        json!(null)
    } else {
        json!({"assignment_id":"G1","generation":n-1})
    };
    assign(e, "guardrail", "G1", n, "01-01", head, prev)
}
fn r19_branch(e: &Env, id: &str, sha: &str) {
    let got = evidence(
        e,
        id,
        "branch_head",
        json!({"sha":sha,"ref":"refs/heads/p07","source_ref":id}),
    );
    assert_eq!(got.0, 201, "{got:?}");
}
fn r19_open(e: &Env) {
    let mut open = r10_event("open", "open", SHA1, 0);
    open["assignment_id"] = json!("D1");
    let got = e.post("assigner", REVIEW, &open);
    assert_eq!(got.0, 201, "{got:?}");
}
fn r19_mismatch(got: (u16, serde_json::Value)) {
    assert_eq!(got.0, 409, "{got:?}");
    assert_eq!(code(&got.1), "REVIEW_HEAD_MISMATCH", "{got:?}");
}

#[test]
fn p07_r19_approval_must_predate_judgment_even_when_event_id_matches() {
    for (generation, id, refresh) in [
        (1, "original", false),
        (1, "distinct", false),
        (0, "original", false),
        (1, "original", true),
        (1, "distinct", true),
    ] {
        let Some(mut e) = start() else { return };
        r18_plan(&e, false);
        full_evidence(&e, SHA1, "a");
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        let claim = |id, n, r, reject| {
            let sent = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim(id, "G1", n, SHA1, r, reject),
            );
            assert_eq!(sent.0, 202, "{sent:?}");
            assert_eq!(sent.1["disposition"], "current");
        };
        claim("original", 0, 1, false);
        assert_eq!(
            judge(&e, "original-verdict", "01-01").1["outcome"],
            "accepted"
        );
        claim("original", 0, 2, true);
        if generation != 0 {
            assert_eq!(r19_guard(&e, generation, SHA1).0, 201);
        }
        claim(id, generation, 3, false);
        if refresh {
            assert_eq!(judge(&e, "new-verdict", "01-01").1["outcome"], "accepted");
        }
        let moved = assign(
            &e,
            "guardrail",
            "G2",
            0,
            "01-03",
            SHA3,
            json!({"assignment_id":"G1","generation":generation}),
        );
        assert_eq!(moved.0, 201, "{moved:?}");
        e.reopen_server(None);
        let got = r13_next(&e, false);
        println!(
            "P07 R19-1 generation={generation} event={id} refresh={refresh} next={}",
            got.0
        );
        if refresh {
            assert_eq!(got.0, 201, "{got:?}");
            assert_eq!(r13_next(&e, false).0, 200);
        } else {
            r17_prerequisite_denied(got);
            assert_eq!(
                e.db()
                    .query_one(
                        "SELECT count(*) FROM assignments WHERE assignment_id='D2'",
                        &[]
                    )
                    .unwrap()
                    .get::<_, i64>(0),
                0
            );
        }
    }
}

#[test]
fn p07_r19_first_review_cannot_resurrect_predeparture_claim() {
    for before_open in [false, true] {
        let Some((mut e, config, _dir, receiver)) = github_before_submit() else {
            return;
        };
        full_evidence(&e, SHA1, "original");
        assert_eq!(evidence(&e,"pr-ci","ci_run",json!({"sha":SHA1,"source_ref":"fixture/check","conclusion":"success","pull_request":7})).0,201);
        let claim = r10_claim("early", "G1", 0, SHA1, 1, false);
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &claim).1["counts_for_current_judgment"],
            true
        );
        if !before_open {
            r19_open(&e);
        }
        r19_branch(&e, "away", SHA2);
        r19_branch(&e, "return", SHA1);
        if before_open {
            r19_open(&e);
        }
        e.reopen_github_server(config);
        let old = e.post(
            "assigner",
            REVIEW,
            &r10_event("old-submit", "submit", SHA1, 0),
        );
        let mut approval = r10_event("old-approval", "approve", SHA1, 0);
        approval["report_id"] = json!("early");
        approval["report_revision"] = json!(1);
        let decision = e.post("assigner", REVIEW, &approval);
        let receipt = e.post("gr-a", "/v0/agent/reports", &claim);
        println!(
            "P07 R19-2 before_open={before_open} submit={} decision={} current={}",
            old.0, decision.1["phase"], receipt.1["counts_for_current_judgment"]
        );
        r19_mismatch(old);
        r11_denied(&e, "predeparture-merge", true, 0);
        assert!(receiver.try_recv().unwrap().is_none());
        println!("P07 R19-2 merge=409 intents=0 requests=0");
        assert!(
            decision.0 == 409 || decision.1["outcome"] == "preserved_late",
            "{decision:?}"
        );
        assert_eq!(receipt.1["counts_for_current_judgment"], false);
        assert_eq!(
            e.get("alice", "/v0/sprints/POC-01/state").1["latest_claims"],
            json!([])
        );
        assert_eq!(r16_queue(&e, "old-generation", 0, SHA1).0, 409);
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM review_transitions WHERE response->>'phase'='Approved'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            0
        );
        assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("fresh", "submit", SHA1, 1))
                .0,
            201
        );
        assert_eq!(
            e.get("alice", "/v0/sprints/POC-01/state").1["latest_claims"],
            json!([])
        );
        assert_eq!(
            r10_verdict(&e, "new-approval", SHA1, 1, false)["phase"],
            "Approved"
        );
    }
}

#[test]
fn p07_r19_first_review_rechecks_branch_on_both_sides_of_open() {
    for (preissued, before_open) in [(false, true), (true, true), (false, false), (true, false)] {
        let Some(mut e) = start() else { return };
        ready_sprint(&e, 4);
        r11_develop(&e, 0, SHA1);
        if preissued {
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        }
        if !before_open {
            r19_open(&e);
        }
        r19_branch(&e, "away", SHA2);
        if before_open {
            r19_open(&e);
        }
        e.reopen_server(None);
        let stale = if preissued {
            e.post("assigner", REVIEW, &r10_event("stale", "submit", SHA1, 0))
        } else {
            r19_guard(&e, 0, SHA1)
        };
        println!(
            "P07 R19-3 before_open={before_open} preissued={preissued} stale={}",
            stale.0
        );
        r19_mismatch(stale);
        r11_develop(&e, 1, SHA2);
        let n = u64::from(preissued);
        assert_eq!(r19_guard(&e, n, SHA2).0, 201);
        let fresh = e.post("assigner", REVIEW, &r10_event("fresh", "submit", SHA2, n));
        assert_eq!(fresh.0, 201, "{fresh:?}");
        assert_eq!(fresh.1["unauthorized_head_change"], false);
    }
}

#[test]
fn p07_r19_refused_first_correction_pins_unchanged_remote() {
    for confirm_push in [true, false] {
        push_sequence(PushCase::FirstRefused(confirm_push));
    }
}

#[test]
fn p07_r19_handoff_after_both_successor_generations_expire() {
    for (control, generation) in [
        ("none", 0),
        ("tamper", 0),
        ("unknown", 0),
        ("accepted", 0),
        ("missing", 1),
        ("accepted", 1),
        ("not_accepted", 1),
    ] {
        let Some(mut e) = start() else { return };
        let digest = handoff_plan(&e, 3, true);
        assert_eq!(r13_takeover(&e, &digest, 1, "G1", SHA1, "takeover").0, 201);
        r10_verdict(&e, "approved", SHA1, 0, false);
        r11_evidence(&e, SHA1, "first");
        assert_eq!(
            judge(&e, "accepted-first", "01-01").1["outcome"],
            "accepted"
        );
        assert_eq!(r13_takeover(&e, &digest, 2, "G1", SHA1, "after_run").0, 201);
        assert_eq!(r13_next(&e, false).0, 201);
        assert_eq!(r13_next(&e, true).0, 201);
        let step = |e: &Env, action: &str, n| {
            let mut event = r10_event(&format!("{action}-{n}"), action, SHA2, n);
            event["assignment_id"] = json!("G2");
            event["task_id"] = json!("01-02");
            event["pull_request"] = json!(8);
            e.post("assigner", REVIEW, &event)
        };
        assert_eq!(step(&e, "submit", 0).0, 201);
        age_all_reviews(&e);
        assert_eq!(step(&e, "timeout", 0).1["replacement_candidate"], true);
        assert_eq!(
            assign(&e, "guardrail", "G2", 1, "01-02", SHA2, json!(null)).0,
            201
        );
        age_all_reviews(&e);
        let stopped = step(&e, "timeout", 1);
        assert_eq!(stopped.1["phase"], "Blocked", "{stopped:?}");
        assert!(stopped.1["decision_event_id"].is_string());
        // Inject an incomplete ledger or a different handoff pin at restore.
        match control {
            "none"=>{},
            "tamper"=>e.db().batch_execute("ALTER TABLE history DISABLE TRIGGER history_append_only;
                UPDATE history SET subject=subject || jsonb_build_object('checkpoint_sha256',repeat('0',64)) WHERE action='guardrail.handoff';
                ALTER TABLE history ENABLE TRIGGER history_append_only;").unwrap(),
            _=>{
                let raw=checkpoint(3,generation,&digest,json!({"role":"guardrail","assignment_id":"G2","phase":"takeover",
                    "session_id":"no-takeover","delivery_id":"D-t-unclaimed","target_sha":SHA2}));
                ensure_delivery(&e,raw.as_bytes());
                if control!="missing" {
                    e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-unclaimed',1,'[]',$1)",&[&control]).unwrap();
                }
            }
        }
        e.reopen_server(None);
        assert_eq!(
            assign(&e, "guardrail", "G2", 2, "01-02", SHA2, json!(null)).0,
            409
        );
        let next = |e: &Env| assign(e, "guardrail", "G3", 0, "01-03", SHA3, json!(null));
        let got = next(&e);
        println!(
            "P07 R19-5 handoff={control} generation={generation} next={}",
            got.0
        );
        if !matches!(control, "none" | "not_accepted") {
            assert_eq!(got.0, 409, "{got:?}");
            continue;
        }
        assert_eq!(got.0, 201, "{got:?}");
        assert_eq!(next(&e).0, 200);
        assert_eq!(e.db().query_one("SELECT count(DISTINCT subject->>'assignment_id') FROM history WHERE action='guardrail.handoff' AND subject->>'seq'='2' AND subject->>'checkpoint_sha256'=(SELECT subject->>'checkpoint_sha256' FROM history WHERE action='guardrail.handoff' AND subject->>'assignment_id'='G2')",&[]).unwrap().get::<_,i64>(0),2);
        assert_eq!(r13_takeover(&e, &digest, 3, "G3", SHA3, "takeover").0, 201);
        assert_eq!(step(&e, "submit", 1).0, 409);
    }
}

// Same observation, real departure, and PR read followed by a write
// must have different effects on the preissued reviewer.
#[test]
fn p07_r20_same_head_does_not_hide_later_rejection() {
    for (before_open, same_event) in [(false, false), (false, true), (true, false), (true, true)] {
        let Some((mut e, config, _dir, receiver)) = github_before_submit() else {
            return;
        };
        r11_evidence(&e, SHA1, "same-head");
        if !before_open {
            r19_open(&e);
        }
        let early = r10_claim("yes", "G1", 0, SHA1, 1, false);
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &early).1["counts_for_current_judgment"],
            true
        );
        r19_branch(&e, "same-head-first", SHA1);
        if before_open {
            r19_open(&e);
        }
        r19_branch(&e, "same-head-repeat", SHA1);
        let (id, r) = if same_event { ("yes", 2) } else { ("no", 1) };
        let later = r10_claim(id, "G1", 0, SHA1, r, true);
        let sent = e.post("gr-a", "/v0/agent/reports", &later);
        assert_eq!(sent.0, 202, "{sent:?}");
        e.reopen_github_server(config);
        let submit = e.post(
            "assigner",
            REVIEW,
            &r10_event("same-submit", "submit", SHA1, 0),
        );
        assert_eq!(submit.0, 201, "{submit:?}");
        let approval = e.post("assigner", REVIEW, &{
            let mut event = r10_event("same-approve", "approve", SHA1, 0);
            event["report_id"] = json!("yes");
            event["report_revision"] = json!(1);
            event
        });
        println!(
            "P07 R20-1 before_open={before_open} same_event={same_event} disposition={} old={}",
            sent.1["disposition"], approval.0
        );
        assert_eq!(approval.0, 409, "{approval:?}");
        assert_eq!(sent.1["disposition"], "current");
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &early).1["counts_for_current_judgment"],
            false
        );
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &later).1["counts_for_current_judgment"],
            true
        );
        assert_eq!(
            e.get("alice", "/v0/sprints/POC-01/state").1["latest_claims"][0]["body"]["verdict"],
            "reject"
        );
        assert_eq!(e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",&[]).unwrap().get::<_,i64>(0),0);
        r11_denied(&e, "same-head-merge", true, 0);
        assert!(receiver.try_recv().unwrap().is_none());
        let mut reject = r10_event("same-reject", "reject", SHA1, 0);
        reject["report_id"] = json!(id);
        reject["report_revision"] = json!(r);
        assert_eq!(e.post("assigner", REVIEW, &reject).1["phase"], "Correction");
    }
}

#[test]
fn p07_r20_bound_read_precedes_successful_push() {
    for returned in [true, false] {
        push_sequence(PushCase::ObservedBeforePush(returned));
    }
}

#[test]
fn p07_r20_review_ref_survives_development_reissue() {
    for (change_ref, depart) in [(false, true), (true, true), (false, false), (true, false)] {
        let Some((mut e, config, _dir, receiver)) = github_review_fixture(false) else {
            return;
        };
        assert_eq!(
            r10_verdict(&e, "approved", SHA1, 0, false)["phase"],
            "Approved"
        );
        let mut issue = json!({"repo_id":"repo-a","role":"development","assignment_id":"D1","generation":1,
            "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
            "expected_current":{"assignment_id":"D1","generation":0}});
        if change_ref {
            issue["branch_ref"] = json!("refs/heads/unrelated");
        }
        let issued = e.post("assigner", "/v0/coordinator/assignments", &issue);
        assert_eq!(issued.0, 201, "{issued:?}");
        e.reopen_github_server(config.clone());
        if depart {
            r19_branch(&e, "bound-away", SHA2);
        } else {
            let alt = evidence(
                &e,
                "elsewhere",
                "branch_head",
                json!({"sha":SHA2,"ref":"refs/heads/unrelated","source_ref":"fixture"}),
            );
            assert_eq!(alt.0, 201);
        }
        r19_branch(&e, "bound-back", SHA1);
        r11_develop(&e, 2, SHA1);
        e.reopen_github_server(config);
        let n:i64=e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get(0);
        println!("P07 R20-3 changed_ref={change_ref} depart={depart} departures={n}");
        assert_eq!(n, i64::from(depart));
        let report = r10_claim("claim-approved", "G1", 0, SHA1, 1, false);
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &report).1["counts_for_current_judgment"],
            !depart
        );
        if depart {
            r11_denied(&e, "reissued-merge", true, 2);
            assert!(receiver.try_recv().unwrap().is_none());
        }
    }
}

fn r20_delivery(
    e: &Env,
    digest: &str,
    id: &str,
    generation: u64,
    seq: u64,
    outcome: &str,
) -> String {
    let delivery = format!("D-t-{id}-{generation}");
    let raw = checkpoint(
        seq,
        generation,
        digest,
        json!({"role":"guardrail","assignment_id":id,
        "phase":"takeover","session_id":format!("session-{id}-{generation}"),"delivery_id":delivery,"target_sha":SHA2}),
    );
    ensure_delivery(e, raw.as_bytes());
    if outcome != "missing" {
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ($1,1,'[]',$2)",&[&delivery,&outcome]).unwrap();
    }
    raw
}

#[test]
fn p07_r20_retired_preissue_can_continue_only_from_the_same_closed_handoff() {
    for control in [
        "none",
        "not_accepted",
        "unknown",
        "missing",
        "accepted",
        "tamper",
        "still-current",
    ] {
        let Some(mut e) = start() else { return };
        let digest = r13_two_tasks(&e);
        assert_eq!(r13_takeover(&e, &digest, 1, "G1", SHA1, "takeover").0, 201);
        r10_verdict(&e, "approved", SHA1, 0, false);
        r11_evidence(&e, SHA1, "first");
        assert_eq!(
            judge(&e, "accepted-first", "01-01").1["outcome"],
            "accepted"
        );
        assert_eq!(r13_takeover(&e, &digest, 2, "G1", SHA1, "after_run").0, 201);
        let dev=e.post("assigner","/v0/coordinator/assignments",&json!({
            "repo_id":"repo-a","role":"development","assignment_id":"D2","generation":0,
            "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-02","target_sha":SHA2,
            "expected_current":{"assignment_id":"D1","generation":0},"branch_ref":"refs/heads/p07"}));
        assert_eq!(dev.0, 201, "{dev:?}");
        assert_eq!(r13_next(&e, true).0, 201);
        let step = |e: &Env, action: &str, n: u64| {
            let mut evt = r10_event(&format!("second-{action}-{n}"), action, SHA2, n);
            evt["assignment_id"] = json!(if action == "open" { "D2" } else { "G2" });
            evt["task_id"] = json!("01-02");
            evt["pull_request"] = json!(8);
            e.post("assigner", REVIEW, &evt)
        };
        assert_eq!(step(&e, "open", 0).0, 201);
        if control != "still-current" {
            r19_branch(&e, "pre-away", SHA3);
            r19_branch(&e, "pre-back", SHA2);
            r19_mismatch(step(&e, "submit", 0));
        }
        if control == "tamper" {
            e.db().batch_execute("ALTER TABLE history DISABLE TRIGGER history_append_only;
                UPDATE history SET subject=subject || jsonb_build_object('checkpoint_sha256',repeat('0',64)) WHERE action='guardrail.handoff';
                ALTER TABLE history ENABLE TRIGGER history_append_only;").unwrap();
        } else if !matches!(control, "none" | "still-current") {
            r20_delivery(&e, &digest, "G2", 0, 3, control);
        }
        e.reopen_server(None);
        let next = |e: &Env| {
            assign(
                e,
                "guardrail",
                "G2",
                1,
                "01-02",
                SHA2,
                json!({"assignment_id":"G2","generation":0}),
            )
        };
        let got = next(&e);
        println!("P07 R20-4 control={control} next={}", got.0);
        if matches!(control, "none" | "not_accepted") {
            assert_eq!(got.0, 201, "{got:?}");
            assert_eq!(next(&e).0, 200);
            assert_eq!(step(&e, "submit", 1).0, 201);
            let raw = r20_delivery(&e, &digest, "G2", 1, 3, "accepted");
            let cp = e.post(
                "sup-gr-a",
                GUARD_CP,
                &json!({"seq":3,"checkpoint_json":raw}),
            );
            assert_eq!(cp.0, 201, "{cp:?}");
        } else {
            assert_eq!(got.0, 409, "{got:?}");
        }
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM history WHERE action='guardrail.handoff'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
    }
}

#[test]
fn p07_r20_correction_and_replacement_can_both_expire_before_takeover() {
    for (generation, control) in [
        (1, "none"),
        (1, "unknown"),
        (1, "accepted"),
        (2, "missing"),
        (2, "accepted"),
        (2, "not_accepted"),
    ] {
        let Some(mut e) = start() else { return };
        let digest = r13_two_tasks(&e);
        assert_eq!(r17_checkpoint(&e, &digest, 0, SHA1, false, 1).0, 201);
        assert_eq!(
            r10_verdict(&e, "correct", SHA1, 0, true)["phase"],
            "Correction"
        );
        assert_eq!(r17_checkpoint(&e, &digest, 0, SHA1, true, 1).0, 201);
        r11_develop(&e, 1, SHA2);
        assert_eq!(r19_guard(&e, 1, SHA2).0, 201);
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("new-b", "submit", SHA2, 1))
                .0,
            201
        );
        let expire = |n| {
            age_all_reviews(&e);
            e.post(
                "assigner",
                REVIEW,
                &r10_event(&format!("expire-{n}"), "timeout", SHA2, n),
            )
        };
        assert_eq!(expire(1).1["replacement_candidate"], true);
        assert_eq!(
            assign(&e, "guardrail", "G1", 2, "01-01", SHA2, json!(null)).0,
            201
        );
        let stopped = expire(2);
        assert_eq!(stopped.1["phase"], "Blocked", "{stopped:?}");
        assert!(stopped.1["decision_event_id"].is_string());
        if control != "none" {
            r20_delivery(&e, &digest, "G1", generation, 3, control);
        }
        e.reopen_server(None);
        assert_eq!(
            assign(&e, "guardrail", "G1", 3, "01-01", SHA2, json!(null)).0,
            409
        );
        let got = r16_next(&e, true, true);
        println!(
            "P07 R20-5 generation={generation} control={control} next={}",
            got.0
        );
        if matches!(control, "none" | "not_accepted") {
            assert_eq!(got.0, 201, "{got:?}");
            assert_eq!(r16_next(&e, true, true).0, 200);
            let dev = assign(
                &e,
                "development",
                "D2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"D1","generation":1}),
            );
            assert_eq!(dev.0, 201, "{dev:?}");
            let mut submit = r10_event("independent", "submit", SHA2, 0);
            submit["task_id"] = json!("01-02");
            submit["assignment_id"] = json!("G2");
            submit["pull_request"] = json!(8);
            assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
            assert_eq!(r13_takeover(&e, &digest, 3, "G2", SHA2, "takeover").0, 201);
        } else {
            assert_eq!(got.0, 409, "{got:?}");
        }
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
    }
}

#[test]
fn p07_r20_rejections_match_the_three_http_contracts() {
    let Some(e) = start() else { return };
    let digest = ready_sprint(&e, 4)["digest"].as_str().unwrap().to_owned();
    r11_develop(&e, 0, SHA1);
    r19_open(&e);
    assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
    r19_branch(&e, "new-head", SHA2);
    let issue = r19_guard(&e, 1, SHA1);
    let repro = r16_queue(&e, "contract-repro", 0, SHA1);
    let takeover = r17_checkpoint(&e, &digest, 0, SHA1, false, 1);
    for (route, result) in [
        ("assignments", &issue),
        ("repro-requests", &repro),
        ("checkpoints", &takeover),
    ] {
        assert_eq!(result.0, 409, "{result:?}");
        println!("P07 R20-6 {route} {}", result.1);
    }
    for (result, reason) in [
        (issue, "REVIEW_HEAD_MISMATCH"),
        (repro, "STALE_ASSIGNMENT"),
        (takeover, "STALE_ASSIGNMENT"),
    ] {
        let body = result.1;
        assert_eq!(body.as_object().unwrap().len(), 1, "{body}");
        let errors = body["rejections"].as_array().unwrap();
        assert_eq!(errors.len(), 1);
        let error = &errors[0];
        assert_eq!(error.as_object().unwrap().len(), 5);
        assert_eq!(error["code"], reason);
        for key in ["field", "message", "correction"] {
            assert!(error[key].as_str().is_some_and(|s| !s.is_empty()));
        }
        assert!(error["retryable_after_edit"].is_boolean());
    }
    assert_eq!(e.db().query_one("SELECT (SELECT count(*) FROM repro_requests)+(SELECT count(*) FROM role_takeovers)+(SELECT count(*) FROM assignments WHERE role='guardrail' AND generation>0)",&[]).unwrap().get::<_,i64>(0),0);
}

// Make the new candidate's claims straddle the original candidate's
// departure. The two events may also be revisions of the same report.
#[test]
fn p07_r21_correction_claims_belong_to_the_new_authority() {
    for (dev_first, revision, reject) in [
        (false, false, true),
        (false, true, true),
        (true, false, true),
        (false, false, false),
    ] {
        let Some((mut e, config, _dir, receiver)) = github_before_submit() else {
            return;
        };
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("initial", "submit", SHA1, 0))
                .0,
            201
        );
        assert_eq!(
            r10_verdict(&e, "correction", SHA1, 0, true)["phase"],
            "Correction"
        );
        if dev_first {
            r11_develop(&e, 1, SHA2);
        }
        assert_eq!(r19_guard(&e, 1, SHA2).0, 201);
        let x = r10_claim("early", "G1", 1, SHA2, 1, false);
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &x).0, 202);
        if !dev_first {
            r11_develop(&e, 1, SHA2);
        }
        let (id, rev) = if revision { ("early", 2) } else { ("later", 1) };
        let y = r10_claim(id, "G1", 1, SHA2, rev, reject);
        let receipt = e.post("gr-a", "/v0/agent/reports", &y);
        assert_eq!(receipt.0, 202);
        e.reopen_github_server(config);
        assert_eq!(
            e.post(
                "assigner",
                REVIEW,
                &r10_event("submit-b", "submit", SHA2, 1)
            )
            .0,
            201
        );
        let mut action = r10_event("old", "approve", SHA2, 1);
        action["report_id"] = json!("early");
        action["report_revision"] = json!(1);
        let old = e.post("assigner", REVIEW, &action);
        println!(
            "P07 R21-1 dev_first={dev_first} revision={revision} reject={reject} disposition={} old={}",
            receipt.1["disposition"], old.0
        );
        assert_eq!(old.0, 409, "{old:?}");
        assert_eq!(receipt.1["disposition"], "current");
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &x).1["counts_for_current_judgment"],
            false
        );
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &y).1["counts_for_current_judgment"],
            true
        );
        action["event_id"] = json!("new");
        action["action"] = json!(if reject { "reject" } else { "approve" });
        action["report_id"] = json!(id);
        action["report_revision"] = json!(rev);
        let current = e.post("assigner", REVIEW, &action);
        assert_eq!(
            current.1["phase"],
            if reject { "Correction" } else { "Approved" },
            "{current:?}"
        );
        if reject {
            assert_eq!(evidence(&e,"green-b","ci_run",json!({"sha":SHA2,"source_ref":"fixture/check","conclusion":"success","pull_request":7})).0,201);
            let denied = e.post_k(
                "judge",
                "/v0/coordinator/github/merge",
                "merge-rejected-b",
                &json!({
                "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":SHA2,
                "pull_request":7,"assignment_id":"D1","generation":1}),
            );
            assert_eq!(
                (denied.0, code(&denied.1)),
                (409, "GITHUB_MERGE_DENIED".into()),
                "{denied:?}"
            );
            assert_eq!(
                e.db()
                    .query_one("SELECT count(*) FROM github_write_intents", &[])
                    .unwrap()
                    .get::<_, i64>(0),
                0
            );
            assert!(receiver.try_recv().unwrap().is_none());
            println!("P07 R21-1 reject=recorded merge=409 intents=0 requests=0");
        }
    }
}

#[test]
fn p07_r21_assignment_departure_before_submit_requires_new_authority() {
    for (opened, moved) in [(true, true), (false, true), (true, false), (false, false)] {
        let Some((mut e, config, _dir, _receiver)) = github_before_submit() else {
            return;
        };
        if opened {
            r19_open(&e);
        }
        let old = r10_claim("initial", "G1", 0, SHA1, 1, false);
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &old).1["counts_for_current_judgment"],
            true
        );
        r11_develop(&e, 1, if moved { SHA2 } else { SHA1 });
        r11_develop(&e, 2, SHA1);
        e.reopen_github_server(config);
        let submit = e.post(
            "assigner",
            REVIEW,
            &r10_event("original", "submit", SHA1, 0),
        );
        let counts =
            e.post("gr-a", "/v0/agent/reports", &old).1["counts_for_current_judgment"].clone();
        println!(
            "P07 R21-2 opened={opened} moved={moved} submit={} counts={counts}",
            submit.0
        );
        assert_eq!(counts, !moved);
        if moved {
            r19_mismatch(submit);
            assert_eq!(r16_queue(&e, "retired-guard", 0, SHA1).0, 409);
            assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("fresh", "submit", SHA1, 1))
                    .0,
                201
            );
        } else {
            assert_eq!(submit.0, 201);
        }
        assert_eq!(
            r10_verdict(&e, "only-fresh", SHA1, u64::from(moved), false)["approved_head"],
            SHA1
        );
    }
}

// The isolated upgrade run provides a disposable DB seeded through the
// previous main binary. CI also exercises the legacy journal shape locally.
#[test]
fn p07_r21_upgrade_keeps_the_pr_branch_before_first_reissue() {
    for (omit, depart) in [(true, true), (false, true), (true, false)] {
        let Some((mut e, config, _dir, receiver)) = github_before_submit() else {
            return;
        };
        drop(e.http_server.take());
        let live = if let Ok(template) = std::env::var("IEO_TEST_P07_LEGACY_TEMPLATE") {
            clone_legacy(&mut e, &template);
            true
        } else {
            // Reproduce the previous journal without altering recorded rows.
            e.db().batch_execute("CREATE FUNCTION fixture_pre_binding() RETURNS trigger LANGUAGE plpgsql AS $$
              BEGIN IF NEW.action='review.branch_bound' THEN RETURN NULL; END IF; RETURN NEW; END $$;
              CREATE TRIGGER legacy_history BEFORE INSERT ON history FOR EACH ROW EXECUTE FUNCTION fixture_pre_binding()").unwrap();
            e.reopen_github_server(config.clone());
            assert_eq!(
                e.post(
                    "assigner",
                    REVIEW,
                    &r10_event("submitted", "submit", SHA1, 0)
                )
                .0,
                201
            );
            assert_eq!(
                r10_verdict(&e, "legacy", SHA1, 0, false)["approved_head"],
                SHA1
            );
            drop(e.http_server.take());
            e.db()
                .batch_execute(
                    "DROP TRIGGER legacy_history ON history; DROP FUNCTION fixture_pre_binding()",
                )
                .unwrap();
            false
        };
        let pins = |e: &Env| {
            e.db()
                .query_one(
                    "SELECT count(*) FROM history WHERE action='review.branch_bound'",
                    &[],
                )
                .unwrap()
                .get::<_, i64>(0)
        };
        assert_eq!(pins(&e), 0);
        assert_eq!(e.db().query_one("SELECT response->>'approved_head' FROM review_transitions ORDER BY seq DESC LIMIT 1",&[]).unwrap().get::<_,String>(0),SHA1);
        ieo_coord::api::migrate(&mut e.db()).unwrap();
        e.reopen_github_server(config.clone());
        let mut issue = json!({"repo_id":"repo-a","role":"development","assignment_id":"D1","generation":1,
            "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
            "expected_current":{"assignment_id":"D1","generation":0}});
        if !omit {
            issue["branch_ref"] = json!("refs/heads/other");
        }
        assert_eq!(
            e.post("assigner", "/v0/coordinator/assignments", &issue).0,
            201
        );
        if depart {
            r19_branch(&e, "legacy-away", SHA2);
        }
        r19_branch(&e, "legacy-back", SHA1);
        r11_develop(&e, 2, SHA1);
        ieo_coord::api::migrate(&mut e.db()).unwrap();
        e.reopen_github_server(config);
        let count=e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get::<_,i64>(0);
        println!(
            "P07 R21-3 main_seed={live} omit={omit} depart={depart} departures={count} pins={}",
            pins(&e)
        );
        assert_eq!(count, i64::from(depart));
        assert_eq!(pins(&e), 1);
        assert_eq!(
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("claim-legacy", "G1", 0, SHA1, 1, false)
            )
            .1["counts_for_current_judgment"],
            !depart
        );
        if depart {
            r11_evidence(&e, SHA1, "legacy");
            r11_denied(&e, "legacy-merge", true, 2);
            assert!(receiver.try_recv().unwrap().is_none());
        }
    }
}

#[test]
fn p07_r21_last_unclaimed_regular_timeout_yields_only_to_independent_task() {
    for control in [
        "none",
        "not_accepted",
        "accepted",
        "unknown",
        "missing",
        "tamper",
    ] {
        let Some(mut e) = start() else { return };
        let digest = two_task_review(&e, 4);
        for (n, sha) in [SHA1, SHA2, SHA3, R16_LAST].into_iter().enumerate() {
            let n = n as u64;
            if n > 0 {
                r11_develop(&e, n, sha);
                assert_eq!(r19_guard(&e, n, sha).0, 201);
                assert_eq!(
                    e.post(
                        "assigner",
                        REVIEW,
                        &r10_event(&format!("start-{n}"), "submit", sha, n)
                    )
                    .0,
                    201
                );
            }
            if n < 3 {
                assert_eq!(r16_checkpoint(&e, &digest, n, sha, false).0, 201);
                assert_eq!(
                    r10_verdict(&e, &format!("change-{n}"), sha, n, true)["phase"],
                    "Correction"
                );
                assert_eq!(r16_checkpoint(&e, &digest, n, sha, true).0, 201);
            }
        }
        age_all_reviews(&e);
        let timeout = r10_event("final-expiry", "timeout", R16_LAST, 3);
        let stop = e.post("assigner", REVIEW, &timeout);
        assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
        assert!(stop.1["decision_event_id"].is_string());
        if control == "tamper" {
            e.db().batch_execute("INSERT INTO role_tamper_events(repo_id,role,new_session_id,old_session_id,checkpoint_digest,observed_digest,seq,reported_by) SELECT repo_id,role,'tampered',session_id,checkpoint_sha256,repeat('0',64),seq,'fixture' FROM role_checkpoints WHERE role='guardrail' AND seq=6").unwrap();
        } else if control != "none" {
            r20_delivery(&e, &digest, "G1", 3, 7, control);
        }
        e.reopen_server(None);
        let next = r16_next(&e, true, true);
        println!("P07 R21-5 control={control} next={}", next.0);
        if matches!(control, "none" | "not_accepted") {
            assert_eq!(next.0, 201, "{next:?}");
            assert_eq!(r16_next(&e, true, true).0, 200);
            assert_eq!(r16_next(&e, false, false).0, 201);
            let mut submit = r10_event("independent", "submit", SHA2, 0);
            submit["task_id"] = json!("01-02");
            submit["assignment_id"] = json!("G2");
            submit["pull_request"] = json!(8);
            assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
            assert_eq!(r13_takeover(&e, &digest, 7, "G2", SHA2, "takeover").0, 201);
        } else {
            assert_eq!(next.0, 409, "{next:?}");
        }
        assert_eq!(e.post("assigner", REVIEW, &timeout), (200, stop.1));
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            0
        );
    }
}

#[test]
fn p07_r21_replacement_conflicts_are_atomic_contract_rejections() {
    let mut responses = Vec::new();
    for return_to_a in [false, true] {
        let Some(mut e) = start() else { return };
        r10_start(&e, 4);
        age_all_reviews(&e);
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0))
                .1["phase"],
            "TimedOut"
        );
        r11_develop(&e, 1, SHA2);
        if return_to_a {
            r11_develop(&e, 2, SHA1);
        }
        e.reopen_server(None);
        for _ in 0..2 {
            let result = assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
            assert_eq!(result.0, 409, "{result:?}");
            let row = e
                .db()
                .query_one(
                    "SELECT (SELECT count(*) FROM assignments WHERE role='guardrail'),
                (SELECT issued FROM task_attempts WHERE role='guardrail'),
                (SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'),
                (SELECT count(*) FROM assignment_heads WHERE role='guardrail')",
                    &[],
                )
                .unwrap();
            assert_eq!(
                (
                    row.get::<_, i64>(0),
                    row.get::<_, i64>(1),
                    row.get::<_, i64>(2),
                    row.get::<_, i64>(3)
                ),
                (1, 1, 0, 0)
            );
            println!("P07 R21-6 return_to_a={return_to_a} {}", result.1);
            responses.push(result.1);
            e.reopen_server(None);
        }
    }
    for body in responses {
        assert_eq!(body.as_object().unwrap().len(), 1, "{body}");
        let errors = body["rejections"].as_array().unwrap();
        assert_eq!(errors.len(), 1);
        let error = &errors[0];
        assert_eq!(error.as_object().unwrap().len(), 5);
        assert_eq!(error["code"], "REVIEW_HEAD_MISMATCH");
        for field in ["field", "message", "correction"] {
            assert!(error[field].as_str().is_some_and(|x| !x.is_empty()));
        }
        assert!(error["retryable_after_edit"].is_boolean());
    }
}

fn clone_legacy(e: &mut Env, template: &str) {
    assert!(
        template.starts_with("ieo_t_")
            && template.len() < 48
            && template[6..]
                .bytes()
                .all(|c| c.is_ascii_digit() || c == b'_')
    );
    let mut admin = e.base.as_ref().unwrap().connect(postgres::NoTls).unwrap();
    let name = format!("{}_upgrade", e.dbname);
    admin
        .batch_execute(&format!("CREATE DATABASE {name} TEMPLATE {template}"))
        .unwrap();
    // Only the two randomly named test databases belong to this fixture.
    admin
        .batch_execute(&format!("DROP DATABASE {}", e.dbname))
        .unwrap();
    e.cfg.dbname(&name);
    e.dbname = name;
}

#[test]
fn p07_r22_before_open_keeps_ref_during_unlabelled_issuance() {
    for (other, depart) in [(false, true), (true, true), (false, false), (true, false)] {
        let Some((mut e, config, _dir, receiver)) = github_before_submit() else {
            return;
        };
        let claim = r10_claim("early", "G1", 0, SHA1, 1, false);
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &claim).1["counts_for_current_judgment"],
            true
        );
        r22_reissue(&e, 1, other);
        e.reopen_github_server(config.clone());
        r19_branch(&e, "during-gap", if depart { SHA2 } else { SHA1 });
        r11_develop(&e, 2, SHA1);
        r19_branch(&e, "returned", SHA1);
        e.reopen_github_server(config);
        let submit = e.post("assigner", REVIEW, &r10_event("submit", "submit", SHA1, 0));
        let current =
            e.post("gr-a", "/v0/agent/reports", &claim).1["counts_for_current_judgment"].clone();
        println!(
            "P07 R22-1 other={other} depart={depart} submit={} current={current}",
            submit.0
        );
        assert_eq!(current, !depart);
        if depart {
            r19_mismatch(submit);
            // The refused submit did not open the PR. Bind it explicitly
            // to exercise the merge gate rather than a missing-PR error.
            let mut open = r10_event("bind", "open", SHA1, 2);
            open["assignment_id"] = json!("D1");
            assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
            r11_evidence(&e, SHA1, "restored");
            r11_denied(&e, "gap-merge", true, 2);
            assert!(receiver.try_recv().unwrap().is_none());
            assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
            assert_eq!(
                e.post(
                    "assigner",
                    REVIEW,
                    &r10_event("resubmit", "submit", SHA1, 1)
                )
                .0,
                201
            );
        } else {
            assert_eq!(submit.0, 201, "{submit:?}");
        }
        assert_eq!(
            r10_verdict(&e, "fresh", SHA1, u64::from(depart), false)["phase"],
            "Approved"
        );
    }
    // A successor observes the explicit ref at its own issuance and
    // later refs. Omitting it cannot conceal an outstanding observation.
    for other in [true, false] {
        let Some((mut e, config, _dir, _receiver)) = github_before_submit() else {
            return;
        };
        r22_reissue(&e, 1, other);
        assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
        r19_branch(&e, "changed", SHA2);
        e.reopen_github_server(config);
        let got = e.post(
            "assigner",
            REVIEW,
            &r10_event("successor", "submit", SHA1, 1),
        );
        println!("P07 R22-1 successor other={other} submit={}", got.0);
        if other {
            assert_eq!(got.0, 201, "{got:?}");
        } else {
            r19_mismatch(got);
            assert_eq!(r19_guard(&e, 2, SHA1).0, 201);
            let next = r10_event("retry-new", "submit", SHA1, 2);
            r19_mismatch(e.post("assigner", REVIEW, &next));
            r19_branch(&e, "verified-return", SHA1);
            assert_eq!(e.post("assigner", REVIEW, &next).0, 201);
        }
    }
}

fn r22_reissue(e: &Env, n: u64, other: bool) {
    let mut issue = json!({"repo_id":"repo-a","role":"development","assignment_id":"D1","generation":n,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
        "expected_current":{"assignment_id":"D1","generation":n-1}});
    if other {
        issue["branch_ref"] = json!("refs/heads/other");
    }
    let got = e.post("assigner", "/v0/coordinator/assignments", &issue);
    assert_eq!(got.0, 201, "{got:?}");
}

#[test]
fn p07_r22_upgrade_finds_first_explicit_ref_after_unbound_open() {
    for depart in [true, false] {
        r22_upgrade("LATE", depart);
    }
}

#[test]
fn p07_r22_upgrade_replays_only_departures_during_the_review() {
    for mode in ["AFTER", "RETURN", "BEFORE"] {
        r22_upgrade(mode, mode != "BEFORE");
    }
}

fn r22_upgrade(mode: &str, depart: bool) {
    let Some((initial, config, _dir, receiver)) = github_before_submit() else {
        return;
    };
    drop(initial);
    let mut e = start_with_github(Some(config.clone())).unwrap();
    drop(e.http_server.take());
    let late = mode == "LATE";
    let live = if let Ok(template) = std::env::var(format!("IEO_TEST_P07_LEGACY_{mode}")) {
        clone_legacy(&mut e, &template);
        true
    } else {
        // CI has only this checkout. Keep the same original HTTP calls,
        // suppress the new pin and insert the legacy observations directly.
        e.db().batch_execute("CREATE FUNCTION legacy_no_pin() RETURNS trigger LANGUAGE plpgsql AS $$
              BEGIN IF NEW.action='review.branch_bound' THEN RETURN NULL; END IF; RETURN NEW; END $$;
              CREATE TRIGGER legacy_history BEFORE INSERT ON history FOR EACH ROW EXECUTE FUNCTION legacy_no_pin()").unwrap();
        e.reopen_github_server(config.clone());
        ready_sprint(&e, 4);
        if late {
            assert_eq!(
                assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
                201
            );
            r19_open(&e);
        }
        r11_develop(&e, u64::from(late), SHA1);
        if mode == "BEFORE" {
            r19_branch(&e, "old", SHA2);
            r19_branch(&e, "current", SHA1);
        }
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        assert_eq!(
            e.post(
                "assigner",
                REVIEW,
                &r10_event("submitted", "submit", SHA1, 0)
            )
            .0,
            201
        );
        assert_eq!(
            r10_verdict(&e, "legacy", SHA1, 0, false)["approved_head"],
            SHA1
        );
        drop(e.http_server.take());
        e.db()
            .batch_execute("DROP TRIGGER legacy_history ON history; DROP FUNCTION legacy_no_pin()")
            .unwrap();
        if matches!(mode, "AFTER" | "RETURN") {
            for (id, sha) in [("legacy-away", SHA2), ("returned", SHA1)] {
                if id == "returned" && mode != "RETURN" {
                    continue;
                }
                let body = json!({"repo_id":"repo-a","evidence_id":id,"kind":"branch_head","sha":sha,"ref":"refs/heads/p07","source_ref":id});
                e.db().execute("INSERT INTO evidence(repo_id,evidence_id,kind,sha,body,ingested_by) VALUES('repo-a',$1,'branch_head',$2,$3,'fixture')",&[&id,&sha,&body]).unwrap();
            }
        }
        false
    };
    let approved = |e: &Env| {
        e.db()
            .query_one(
                "SELECT response FROM review_transitions WHERE request->>'action'='approve'",
                &[],
            )
            .unwrap()
            .get::<_, serde_json::Value>(0)
    };
    let original = approved(&e);
    assert_eq!(original["approved_head"], SHA1);
    ieo_coord::api::migrate(&mut e.db()).unwrap();
    e.reopen_github_server(config.clone());
    let pins = |e: &Env| {
        e.db().query_one("SELECT count(*) FROM history WHERE action='review.branch_bound' AND subject->>'branch_ref'='refs/heads/p07'",&[]).unwrap().get::<_,i64>(0)
    };
    let first = pins(&e);
    let generation = if late {
        r22_reissue(&e, 2, false);
        if depart {
            r19_branch(&e, "gap", SHA2);
        }
        r11_develop(&e, 3, SHA1);
        3
    } else {
        0
    };
    r19_branch(&e, "restored", SHA1);
    ieo_coord::api::migrate(&mut e.db()).unwrap();
    e.reopen_github_server(config);
    let n=e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get::<_,i64>(0);
    let current = e
        .post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("claim-legacy", "G1", 0, SHA1, 1, false),
        )
        .1["counts_for_current_judgment"]
        .clone();
    println!(
        "P07 R22-{} mode={mode} main_seed={live} depart={depart} initial_pins={first} departures={n} current={current}",
        if late { 2 } else { 3 }
    );
    assert_eq!((first, pins(&e), n), (1, 1, i64::from(depart)));
    assert_eq!(current, !depart);
    assert_eq!(original, approved(&e));
    if depart {
        r11_evidence(&e, SHA1, "legacy");
        r11_denied(&e, "legacy-denied", true, generation);
        assert!(receiver.try_recv().unwrap().is_none());
    }
}

#[test]
fn p07_r22_shared_pr_respects_the_other_tasks_review() {
    for phase in ["pending", "approved", "same-ref", "handed-off", "preissued"] {
        push_sequence(PushCase::Shared(phase));
    }
}

// Real HTTP and a real Git bundle against the same local bare ref as the
// correction tests. An allowed pre-open write must retire the other reviewer.
fn r22_shared(
    e: &mut Env,
    phase: &str,
    fixture: (&tiny_http::Server, ieo_coord::github_write::Config),
    remote: &std::path::Path,
    a: &str,
    b: &str,
) {
    let (server, config) = fixture;
    let repeat = phase.ends_with("read-recovery");
    let rejected = phase == "deferred-bind-rejected";
    let switching = phase.starts_with("deferred-bind");
    let opened = switching && !phase.contains("-before");
    let deferred = repeat || phase.starts_with("deferred");
    let preopen = deferred || matches!(phase, "preissued" | "other" | "omitted");
    let late = phase.starts_with("deferred-late");
    let lost = phase.ends_with("-recovery");
    let mut plan = spec("repo-a", 5, 4);
    plan["tasks"][1]["prerequisites"] = json!([]);
    plan["digest"] = json!(ieo_spec::spec_digest(&plan));
    assert_eq!(
        e.post_k(
            "alice",
            "/v0/sprints?mode=executable",
            "r22-register",
            &plan
        )
        .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":plan["digest"]})
        )
        .0,
        201
    );
    if repeat {
        assert_eq!(
            assign(e, "development", "D1", 0, "01-01", b, json!(null)).0,
            201
        );
    } else if late {
        assert_eq!(
            assign(e, "development", "D1", 0, "01-01", a, json!(null)).0,
            201
        );
    } else {
        r11_develop(e, 0, a);
    }
    if !deferred {
        assert_eq!(r19_guard(e, 0, a).0, 201);
    }
    let claim = r10_claim("claim-accepted", "G1", 0, a, 1, false);
    if !preopen {
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("submit-x", "submit", a, 0))
                .0,
            201
        );
        if matches!(phase, "approved" | "handed-off") {
            assert_eq!(r10_verdict(e, "accepted", a, 0, false)["phase"], "Approved");
        }
        if phase == "handed-off" {
            r11_evidence(e, a, "first");
            let got = judge(e, "accept-x", "01-01");
            assert_eq!(got.1["outcome"], "accepted", "{got:?}");
        }
    } else if !deferred {
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    }
    if opened {
        let issue = assign(
            e,
            "development",
            "D1",
            1,
            "01-01",
            a,
            json!({"assignment_id":"D1","generation":0}),
        );
        assert_eq!(issue.0, 201, "{issue:?}");
        let mut x = r10_event("open-x", "open", a, 1);
        x["assignment_id"] = json!("D1");
        assert_eq!(e.post("assigner", REVIEW, &x).0, 201);
    }
    if rejected {
        assert_eq!(r19_guard(e, 0, a).0, 201);
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("submit-x", "submit", a, 0))
                .0,
            201
        );
        assert_eq!(
            r10_verdict(e, "reject-a", a, 0, true)["phase"],
            "Correction"
        );
    }
    let pr = if phase == "same-ref" || switching || repeat {
        8
    } else {
        7
    };
    let dev = json!({"repo_id":"repo-a","role":"development","assignment_id":"D2","generation":0,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-02","target_sha":a,
        "expected_current":{"assignment_id":"D1","generation":u64::from(opened)},"branch_ref":"refs/heads/p07"});
    assert_eq!(
        e.post("assigner", "/v0/coordinator/assignments", &dev).0,
        201
    );
    if phase == "handed-off" {
        assert_eq!(r13_next(e, true).0, 201);
    }
    let mut open = r10_event("open-y", "open", a, 0);
    open["assignment_id"] = json!("D2");
    open["task_id"] = json!("01-02");
    open["pull_request"] = json!(pr);
    let got = e.post("assigner", REVIEW, &open);
    assert_eq!(got.0, 201, "{got:?}");
    if lost {
        e.db().batch_execute("CREATE FUNCTION lose_shared() RETURNS trigger LANGUAGE plpgsql AS
            $$ BEGIN RAISE EXCEPTION 'fixture lost result'; END; $$;
            CREATE TRIGGER drop_receipt BEFORE UPDATE ON github_write_intents FOR EACH ROW EXECUTE FUNCTION lose_shared()").unwrap();
    }
    let mut calls = 0;
    let got =
        std::thread::scope(|scope| {
            let send =
                scope.spawn(|| {
                    e.post_k("dev-a","/v0/coordinator/github/push","shared-branch",
            &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-02","head_sha":b,
               "pull_request":pr,"assignment_id":"D2","generation":0}))
                });
            while !send.is_finished() {
                if let Some(req) = server
                    .recv_timeout(std::time::Duration::from_millis(20))
                    .unwrap()
                {
                    assert_eq!(req.method(), &tiny_http::Method::Get);
                    calls += 1;
                    req.respond(tiny_http::Response::from_string(
                        json!({"number":pr,"state":"open",
                    "head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":a},
                    "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}})
                        .to_string(),
                    ))
                    .unwrap();
                }
            }
            send.join().unwrap()
        });
    let allowed = preopen || phase == "handed-off";
    let changed = fixture_git(remote, &["rev-parse", "refs/heads/p07"]);
    let intents = e
        .db()
        .query_one("SELECT count(*) FROM github_write_intents", &[])
        .unwrap()
        .get::<_, i64>(0);
    println!(
        "P07 R22-4 phase={phase} push={} GET={calls} intents={intents} changed={}",
        got.0,
        changed == b
    );
    assert_eq!(changed, if allowed { b } else { a });
    assert_eq!((calls, intents), (i32::from(allowed), i64::from(allowed)));
    if lost {
        assert_eq!(got.0, 500);
        e.db()
            .batch_execute("DROP TRIGGER drop_receipt ON github_write_intents")
            .unwrap();
        e.reopen_github_server(config);
        if repeat {
            // A lost Git result. Observe the old PR head before issuance,
            // then optionally again after the previously unrelated issuance.
            let read_old = || {
                let got = std::thread::scope(|scope| {
                    let read = scope.spawn(|| {
                        e.post(
                            "judge",
                            "/v0/coordinator/github/reconcile",
                            &json!({"repo_id":"repo-a","request_id":"shared-branch"}),
                        )
                    });
                    let req = server
                        .recv_timeout(std::time::Duration::from_secs(5))
                        .unwrap()
                        .unwrap();
                    assert_eq!(req.method(), &tiny_http::Method::Get);
                    req.respond(tiny_http::Response::from_string(json!({"number":pr,"state":"open","head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":a},"base":{"repo":{"full_name":"example/fixture"},"ref":"main"}}).to_string())).unwrap();
                    read.join().unwrap()
                });
                assert_eq!(got.0, 202, "{got:?}");
            };
            read_old();
            assert_eq!(r19_guard(e, 0, b).0, 201);
            assert_eq!(
                e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("shared-ok", "G1", 0, b, 1, false)
                )
                .0,
                202
            );
            if phase.starts_with("repeat") {
                read_old();
                read_old();
            }
        }
        let recovered = std::thread::scope(|scope| {
            let send = scope.spawn(|| {
                e.post(
                    "judge",
                    "/v0/coordinator/github/reconcile",
                    &json!({"repo_id":"repo-a","request_id":"shared-branch"}),
                )
            });
            for body in [
                json!({"number":pr,"state":"open","head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":b},
                    "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}}),
                json!({"ref":"refs/heads/p07","object":{"sha":b}}),
            ] {
                let req = server
                    .recv_timeout(std::time::Duration::from_secs(6))
                    .unwrap()
                    .unwrap();
                assert_eq!(req.method(), &tiny_http::Method::Get);
                req.respond(tiny_http::Response::from_string(body.to_string()))
                    .unwrap();
            }
            send.join().unwrap()
        });
        assert_eq!(recovered.1["reconciled"], true, "{recovered:?}");
    } else if allowed {
        assert_eq!(got.1["outcome"], "pushed");
    }
    e.reopen_server(None);
    if repeat || rejected {
        let lost = phase.starts_with("repeat");
        let mut back = dev.clone();
        back["task_id"] = json!("01-01");
        back["target_sha"] = json!(b);
        back["assignment_id"] = json!("D3");
        back["expected_current"] = json!({"assignment_id":"D2","generation":0});
        if rejected {
            back["branch_ref"] = json!("refs/heads/other");
        }
        assert_eq!(
            e.post("assigner", "/v0/coordinator/assignments", &back).0,
            201
        );
        if rejected {
            assert_eq!(
                evidence(
                    e,
                    "corrected-other",
                    "branch_head",
                    json!({"sha":b,"ref":"refs/heads/other","source_ref":"other"})
                )
                .0,
                201
            );
        }
        for pass in 0..2 {
            if pass == 1 {
                drop(e.http_server.take());
                ieo_coord::api::migrate(&mut e.db()).unwrap();
                e.reopen_server(None);
            }
            if rejected {
                let issue = r19_guard(e, 1, b);
                println!("P07 R31-5 shared=true pass={pass} issue={}", issue.0);
                let status = if pass == 0 { 201 } else { 200 };
                assert_eq!(issue.0, status, "{issue:?}");
                assert_eq!(
                    e.post("assigner", REVIEW, &r10_event("new", "submit", b, 1))
                        .0,
                    status
                );
            } else {
                let report = e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("shared-ok", "G1", 0, b, 1, false),
                );
                let credit = &report.1["counts_for_current_judgment"];
                let submit = e.post("assigner", REVIEW, &r10_event("check-same", "submit", b, 0));
                let repro = r16_queue(e, "queue-check", 0, b);
                println!(
                    "P07 R31-3 lost={lost} pass={pass} credit={credit} submit={} repro={}",
                    submit.0, repro.0
                );
                assert_eq!(credit, &json!(!lost));
                if lost {
                    assert_eq!((submit.0, repro.0), (409, 409));
                } else {
                    assert_eq!(submit.0, if pass == 0 { 201 } else { 200 });
                    assert!(matches!(repro.0, 200 | 202));
                }
                assert_eq!(e.db().query_one("SELECT count(*) FROM history WHERE action='review.guardrail_retired' AND subject->>'assignment_id'='G1'",&[]).unwrap().get::<_,i64>(0),i64::from(lost));
            }
        }
        if lost {
            assert_eq!(r19_guard(e, 1, b).0, 201);
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("restored", "submit", b, 1))
                    .0,
                201
            );
        }
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM github_write_intents WHERE result->>'outcome'='pushed'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
        assert_eq!(e.db().query_one("SELECT count(*) FROM review_transitions WHERE response->>'unauthorized_head_change'='true'",&[]).unwrap().get::<_,i64>(0),0);
        assert_eq!(fixture_git(remote, &["rev-parse", "refs/heads/p07"]), b);
        return;
    }
    if !allowed {
        assert_eq!((got.0, code(&got.1)), (409, "GITHUB_PUSH_DENIED".into()));
    } else if preopen {
        // The old task has no PR transition yet. The shared push is
        // still newer than its local target, even for a fresh reviewer.
        let mut back = dev.clone();
        back["assignment_id"] = json!("D3");
        back["task_id"] = json!("01-01");
        if phase == "other" || (switching && !phase.ends_with("-same")) {
            back["branch_ref"] = json!("refs/heads/other");
        }
        if phase == "omitted" || late {
            back.as_object_mut().unwrap().remove("branch_ref");
        }
        back["expected_current"] = json!({"assignment_id":"D2","generation":0});
        assert_eq!(
            e.post("assigner", "/v0/coordinator/assignments", &back).0,
            201
        );
        if deferred {
            let mut open = r10_event("open-x", "open", a, 0);
            open["assignment_id"] = json!("D3");
            if !opened {
                assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
            }
            if switching {
                let mismatch = phase.ends_with("-mismatch");
                let same = phase.ends_with("-same");
                if !same {
                    let seen = evidence(
                        e,
                        "switch",
                        "branch_head",
                        json!({"sha":if mismatch{b}else{a},"ref":"refs/heads/other","source_ref":"switch"}),
                    );
                    assert_eq!(seen.0, 201, "{seen:?}");
                }
                for pass in 0..2 {
                    if pass == 1 {
                        drop(e.http_server.take());
                        ieo_coord::api::migrate(&mut e.db()).unwrap();
                        e.reopen_server(None);
                    }
                    let issue = r19_guard(e, 0, a);
                    let expected = if mismatch || same {
                        409
                    } else if pass == 0 {
                        201
                    } else {
                        200
                    };
                    println!("P07 R30-6 phase={phase} pass={pass} issue={}", issue.0);
                    assert_eq!(issue.0, expected, "{issue:?}");
                    if expected != 409 {
                        assert_eq!(
                            e.post(
                                "assigner",
                                REVIEW,
                                &r10_event("submit-bound", "submit", a, 0)
                            )
                            .0,
                            expected
                        );
                    }
                }
                return;
            }
            if late {
                assert_eq!(r19_guard(e, 0, a).0, 201);
                assert_eq!(
                    e.post("assigner", REVIEW, &r10_event("late", "submit", a, 0))
                        .0,
                    201
                );
                assert_eq!(r10_verdict(e, "pass", a, 0, false)["approved_head"], a);
                r11_evidence(e, a, "all");
                back["generation"] = json!(1);
                back["branch_ref"] = json!("refs/heads/p07");
                back["expected_current"] = json!({"assignment_id":"D3","generation":0});
                assert_eq!(
                    e.post("assigner", "/v0/coordinator/assignments", &back).0,
                    201
                );
                r26::r27::verify_binding(e, a, if lost { "recovery" } else { "push" }, false);
                return;
            }
            let stale = r19_guard(e, 0, a);
            println!("P07 R24-3 recovered={lost} stale={}", stale.0);
            r19_mismatch(stale);
            let head = if lost {
                r19_branch(e, "confirmed-return", a);
                a
            } else {
                back["generation"] = json!(1);
                back["expected_current"] = json!({"assignment_id":"D3","generation":0});
                back["target_sha"] = json!(b);
                assert_eq!(
                    e.post("assigner", "/v0/coordinator/assignments", &back).0,
                    201
                );
                b
            };
            assert_eq!(r19_guard(e, 0, head).0, 201);
            assert_eq!(
                e.post(
                    "assigner",
                    REVIEW,
                    &r10_event("submit-x", "submit", head, 0)
                )
                .0,
                201
            );
            return;
        }
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &claim).1["counts_for_current_judgment"],
            false
        );
        assert_eq!(r19_guard(e, 1, a).0, 201);
        let next = r10_event("return-x", "submit", a, 1);
        if phase == "other" {
            assert_eq!(
                evidence(
                    e,
                    "other-head",
                    "branch_head",
                    json!({"ref":"refs/heads/other","sha":a,"source_ref":"other"})
                )
                .0,
                201
            );
            e.reopen_server(None);
            let mut different = next;
            different["pull_request"] = json!(8);
            let fresh = e.post("assigner", REVIEW, &different);
            println!("P07 R24-7 scope=other submit={}", fresh.0);
            assert_eq!(fresh.0, 201, "{fresh:?}");
            // Once pinned, neither a restart nor the old pre-open
            // copy may prevent a correction on the new PR.
            let no = r10_claim("other-review", "G1", 1, a, 1, true);
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &no).0, 202);
            let mut reject = r10_event("other-reject", "reject", a, 1);
            reject["pull_request"] = json!(8);
            reject["report_id"] = json!("other-review");
            reject["report_revision"] = json!(1);
            assert_eq!(e.post("assigner", REVIEW, &reject).1["phase"], "Correction");
            back["generation"] = json!(1);
            back["expected_current"] = json!({"assignment_id":"D3","generation":0});
            back["target_sha"] = json!(b);
            assert_eq!(
                e.post("assigner", "/v0/coordinator/assignments", &back).0,
                201
            );
            assert_eq!(
                evidence(
                    e,
                    "other-b",
                    "branch_head",
                    json!({"ref":"refs/heads/other","sha":b,"source_ref":"other-b"})
                )
                .0,
                201
            );
            ieo_coord::api::migrate(&mut e.db()).unwrap();
            e.reopen_server(None);
            let successor = r19_guard(e, 2, b);
            assert_eq!(successor.0, 201, "{successor:?}");
            let mut retry = r10_event("other-submit", "submit", b, 2);
            retry["pull_request"] = json!(8);
            assert_eq!(e.post("assigner", REVIEW, &retry).0, 201);
            println!("P07 R24-7 scope=other correction=201 restart=true");
            return;
        }
        r19_mismatch(e.post("assigner", REVIEW, &next));
        r19_branch(e, "confirmed-return", a);
        if phase == "omitted" {
            let got = e.post("assigner", REVIEW, &next);
            println!("P07 R24-7 scope=omitted confirmed={}", got.0);
            assert_eq!(got.0, 201, "{got:?}");
            return;
        }
        assert_eq!(e.post("assigner", REVIEW, &next).0, 201);
    } else {
        assert_eq!(e.db().query_one("SELECT count(*) FROM review_transitions WHERE task_id='01-01' AND request->>'action'='development_changed'",&[]).unwrap().get::<_,i64>(0),0);
    }
}

#[test]
fn p07_r22_new_generation_does_not_restore_a_withdrawn_prerequisite() {
    for control in ["silent", "new-approval", "before", "late", "hold"] {
        let Some(mut e) = start() else { return };
        r18_plan(&e, false);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        let mut rejected = r10_claim("objection", "G1", 0, SHA1, 1, control != "hold");
        if control == "hold" {
            rejected["body"]["verdict"] = json!("needs_confirmation");
        }
        if control == "before" {
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &rejected).0, 202);
            assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
        }
        full_evidence(&e, SHA1, "external");
        r18_review(&e, "approve", SHA1, "approved", false);
        assert_eq!(judge(&e, "external", "01-01").1["outcome"], "accepted");
        if control != "before" {
            if control != "late" {
                assert_eq!(
                    e.post("gr-a", "/v0/agent/reports", &rejected).1["disposition"],
                    "current"
                );
                r17_prerequisite_denied(r13_next(&e, false));
            }
            assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
            if control == "late" {
                assert_eq!(
                    e.post("gr-a", "/v0/agent/reports", &rejected).1["disposition"],
                    "preserved_late"
                );
            }
        }
        if control == "new-approval" {
            let new = r10_claim("cleared", "G1", 1, SHA1, 1, false);
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &new).0, 202);
        }
        for restart in [false, true] {
            if restart {
                e.reopen_server(None);
            }
            let got = r13_next(&e, false);
            println!(
                "P07 R22-5 control={control} restart={restart} next={}",
                got.0
            );
            if matches!(control, "late" | "before") {
                assert_eq!(got.0, if restart { 200 } else { 201 });
            } else {
                r17_prerequisite_denied(got);
                assert_eq!(
                    e.db()
                        .query_one(
                            "SELECT count(*) FROM assignments WHERE task_id='01-02'",
                            &[]
                        )
                        .unwrap()
                        .get::<_, i64>(0),
                    0
                );
            }
        }
        if matches!(control, "silent" | "new-approval" | "hold") {
            assert_eq!(judge(&e, "revalidated", "01-01").1["outcome"], "accepted");
            assert_eq!(r13_next(&e, false).0, 201);
        }
    }
}

#[test]
fn p07_r22_fourth_rejection_after_unclaimed_issuance_can_yield() {
    for control in [
        "none",
        "not_accepted",
        "accepted",
        "unknown",
        "missing",
        "tamper",
        "dependent",
    ] {
        let Some(mut e) = start() else { return };
        let digest = review_four_rounds(&e, control == "dependent", 3);
        if control == "tamper" {
            e.db().batch_execute("INSERT INTO role_tamper_events(repo_id,role,new_session_id,old_session_id,checkpoint_digest,observed_digest,seq,reported_by) SELECT repo_id,role,'tampered',session_id,checkpoint_sha256,repeat('0',64),seq,'fixture' FROM role_checkpoints WHERE role='guardrail' AND seq=6").unwrap();
        } else if !matches!(control, "none" | "dependent") {
            r20_delivery(&e, &digest, "G1", 3, 7, control);
        }
        let stopped = r10_verdict(&e, "last-reject", R16_LAST, 3, true);
        assert_eq!(stopped["phase"], "Blocked");
        assert!(stopped["decision_event_id"].is_string());
        e.reopen_server(None);
        let next = r16_next(&e, true, false);
        println!("P07 R22-6 control={control} next={}", next.0);
        if matches!(control, "none" | "not_accepted") {
            assert_eq!(next.0, 201, "{next:?}");
            assert_eq!(r16_next(&e, true, false).0, 200);
            assert_eq!(r16_next(&e, false, false).0, 201);
            let mut submit = r10_event("independent", "submit", SHA2, 0);
            submit["task_id"] = json!("01-02");
            submit["assignment_id"] = json!("G2");
            submit["pull_request"] = json!(8);
            assert_eq!(e.post("assigner", REVIEW, &submit).0, 201);
            e.reopen_server(None);
            assert_eq!(r13_takeover(&e, &digest, 7, "G2", SHA2, "takeover").0, 201);
            assert_eq!(
                e.db()
                    .query_one(
                        "SELECT count(*) FROM history WHERE action='guardrail.handoff'",
                        &[]
                    )
                    .unwrap()
                    .get::<_, i64>(0),
                1
            );
        } else if control == "dependent" {
            r17_prerequisite_denied(next);
        } else {
            assert_eq!(next.0, 409, "{next:?}");
        }
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM review_transitions WHERE response ? 'decision_event_id'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            1
        );
    }
    // With no historical checkpoint there is no pin to transfer, but
    // an accepted or unresolved delivery still prevents reassignment.
    for control in ["none", "accepted", "unknown", "missing"] {
        let Some(mut e) = start() else { return };
        let digest = review_four_rounds(&e, false, 0);
        if control != "none" {
            r20_delivery(&e, &digest, "G1", 3, 1, control);
        }
        assert_eq!(
            r10_verdict(&e, "final", R16_LAST, 3, true)["phase"],
            "Blocked"
        );
        e.reopen_server(None);
        let next = r16_next(&e, true, false);
        println!("P07 R22-6 without_session={control} next={}", next.0);
        assert_eq!(
            next.0,
            if control == "none" { 201 } else { 409 },
            "{next:?}"
        );
    }
}

// The first concrete ref may appear only after approval. A departure
// must affect the very next read, not just replay during service startup.
#[test]
fn p07_r24_1_late_binding_is_effective_in_the_assignment_transaction() {
    for mode in ["return", "away", "before", "same"] {
        let Some((init, config, _dir, receiver)) = github_before_submit() else {
            return;
        };
        drop(init);
        let mut e = start_with_github(Some(config.clone())).unwrap();
        ready_sprint(&e, 4);
        assert_eq!(
            assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
            201
        );
        r19_open(&e);
        if mode == "before" {
            r19_branch(&e, "old", SHA2);
            r19_branch(&e, "back", SHA1);
        }
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("submit", "submit", SHA1, 0))
                .0,
            201
        );
        assert_eq!(
            r10_verdict(&e, "legacy", SHA1, 0, false)["approved_head"],
            SHA1
        );
        let depart = matches!(mode, "return" | "away");
        if depart {
            r19_branch(&e, "away", SHA2);
        }
        if mode != "away" {
            r19_branch(&e, "last", SHA1);
        }
        r11_develop(&e, 1, SHA1);
        r24_departure(&mut e, config, &receiver, 1, depart, mode);
    }
}
fn r24_departure(
    e: &mut Env,
    config: ieo_coord::github_write::Config,
    receiver: &tiny_http::Server,
    generation: u64,
    depart: bool,
    mode: &str,
) {
    if depart {
        r11_evidence(e, SHA1, "legacy");
    }
    for restart in [false, true] {
        if restart {
            ieo_coord::api::migrate(&mut e.db()).unwrap();
            e.reopen_github_server(config.clone());
        }
        let n=e.db().query_one("SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=$1",&[&SHA2]).unwrap().get::<_,i64>(0);
        let current = e
            .post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("claim-legacy", "G1", 0, SHA1, 1, false),
            )
            .1["counts_for_current_judgment"]
            .clone();
        println!(
            "P07 R24-{} mode={mode} restart={restart} departures={n} current={current}",
            if generation == 1 { 1 } else { 2 }
        );
        assert_eq!(n, i64::from(depart));
        assert_eq!(current, !depart);
        if depart {
            r11_denied(e, "stale-merge", true, generation);
            assert!(receiver.try_recv().unwrap().is_none());
        }
    }
}

// CI has one checkout. Reproduce the old data shape there as well as
// cloning the original main HTTP databases in the isolated upgrade run.
fn r24_seed(e: &mut Env, mode: &str) {
    if let Ok(template) = std::env::var(format!("IEO_TEST_P07_LEGACY_{mode}")) {
        drop(e.http_server.take());
        clone_legacy(e, &template);
        println!("P07 R24 seed={mode} main=true");
    } else {
        ready_sprint(e, 4);
        r11_develop(e, 0, SHA1);
        r19_open(e);
        if matches!(mode, "PUSH" | "RECOVERED" | "AMBIGUOUS") {
            // Legacy writes had no ordered push journal.
            for (id, sha) in [("first", SHA2), ("second", SHA3)] {
                if id == "second" && mode != "AMBIGUOUS" {
                    break;
                }
                let request = json!({"branch":"p07","merge":false,"repository":"example/fixture",
                    "candidate":{"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
                        "assignment_id":"D1","generation":0,"pull_request":7,"head_sha":sha}});
                let result =
                    json!({"outcome":"pushed","head_sha":sha,"reconciled":mode=="RECOVERED"});
                e.db()
                    .execute(
                        "INSERT INTO github_write_intents VALUES('repo-a',$1,7,'dev-a',$2,$3)",
                        &[&id, &request, &result],
                    )
                    .unwrap();
            }
        } else {
            if mode == "BEFOREISSUE" {
                r19_branch(e, "away", SHA2);
                r19_branch(e, "back", SHA1);
            }
            assert_eq!(r19_guard(e, 0, SHA1).0, 201);
            if mode == "ASSIGNED" {
                assert_eq!(
                    e.post("assigner", REVIEW, &r10_event("submit", "submit", SHA1, 0))
                        .0,
                    201
                );
                assert_eq!(
                    r10_verdict(e, "legacy", SHA1, 0, false)["phase"],
                    "Approved"
                );
                // As in main, retain the issuances but not the new fence.
                e.db().batch_execute("CREATE FUNCTION omit_departure() RETURNS trigger LANGUAGE plpgsql AS $$
                    BEGIN IF NEW.request->>'action'='development_changed' THEN RETURN NULL; END IF; RETURN NEW; END $$;
                    CREATE TRIGGER legacy_issue BEFORE INSERT ON review_transitions FOR EACH ROW EXECUTE FUNCTION omit_departure()").unwrap();
                r11_develop(e, 1, SHA2);
                r11_develop(e, 2, SHA1);
                e.db().batch_execute("DROP TRIGGER legacy_issue ON review_transitions; DROP FUNCTION omit_departure()").unwrap();
            } else {
                assert_eq!(
                    e.post(
                        "gr-a",
                        "/v0/agent/reports",
                        &r10_claim("claim-legacy", "G1", 0, SHA1, 1, false)
                    )
                    .0,
                    202
                );
                if mode == "PREISSUED" {
                    for (id, sha) in [("away", SHA2), ("back", SHA1)] {
                        let body = json!({"repo_id":"repo-a","evidence_id":id,"kind":"branch_head","sha":sha,"ref":"refs/heads/p07","source_ref":id});
                        e.db().execute("INSERT INTO evidence(repo_id,evidence_id,kind,sha,body,ingested_by) VALUES('repo-a',$1,'branch_head',$2,$3,'fixture')",&[&id,&sha,&body]).unwrap();
                    }
                }
            }
        }
        drop(e.http_server.take());
        println!("P07 R24 seed={mode} main=false");
    }
    ieo_coord::api::migrate(&mut e.db()).unwrap();
}

#[test]
fn p07_r24_2_restore_departure_from_issuances_alone() {
    for (mode, depart) in [("ASSIGNED", true), ("native", true), ("same", false)] {
        let Some((mut e, config, _dir, receiver)) = github_before_submit() else {
            return;
        };
        if mode == "ASSIGNED" {
            drop(e);
            e = start().unwrap();
            r24_seed(&mut e, mode);
            e.reopen_github_server(config.clone());
        } else {
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("submit", "submit", SHA1, 0))
                    .0,
                201
            );
            assert_eq!(
                r10_verdict(&e, "legacy", SHA1, 0, false)["phase"],
                "Approved"
            );
            r11_develop(&e, 1, if depart { SHA2 } else { SHA1 });
            r11_develop(&e, 2, SHA1);
        }
        r24_departure(&mut e, config, &receiver, 2, depart, mode);
    }
}

#[test]
fn p07_r24_5_upgrade_checks_preissued_generation_before_submission() {
    for mode in ["PREISSUED", "BEFOREISSUE", "native", "late-ref"] {
        let Some(mut e) = start() else { return };
        let claim = r10_claim("claim-legacy", "G1", 0, SHA1, 1, false);
        if mode == "late-ref" {
            ready_sprint(&e, 4);
            assert_eq!(
                assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
                201
            );
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
            r19_branch(&e, "away", SHA2);
            r19_branch(&e, "back", SHA1);
            r11_develop(&e, 1, SHA1);
            let old = e.post("assigner", REVIEW, &r10_event("old", "submit", SHA1, 0));
            r19_mismatch(old);
        } else if mode == "native" {
            ready_sprint(&e, 4);
            r11_develop(&e, 0, SHA1);
            r19_open(&e);
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
            r19_branch(&e, "away", SHA2);
            r19_branch(&e, "back", SHA1);
        } else {
            r24_seed(&mut e, mode);
        }
        ieo_coord::api::migrate(&mut e.db()).unwrap();
        e.reopen_server(None);
        let current =
            e.post("gr-a", "/v0/agent/reports", &claim).1["counts_for_current_judgment"].clone();
        let submit = e.post("assigner", REVIEW, &r10_event("submit", "submit", SHA1, 0));
        let n = e
            .db()
            .query_one(
                "SELECT count(*) FROM history WHERE action='review.guardrail_retired'",
                &[],
            )
            .unwrap()
            .get::<_, i64>(0);
        println!(
            "P07 R24-5 mode={mode} retired={n} current={current} submit={}",
            submit.0
        );
        let retired = mode != "BEFOREISSUE";
        assert_eq!(current, !retired);
        assert_eq!(n, i64::from(retired));
        if retired {
            r19_mismatch(submit);
            assert_eq!(r16_queue(&e, "stale-repro", 0, SHA1).0, 409);
            assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("fresh", "submit", SHA1, 1))
                    .0,
                201
            );
        } else {
            assert_eq!(submit.0, 201);
        }
    }
}

#[test]
fn p07_r24_6_honor_legacy_push_and_wait_if_unordered() {
    for mode in ["PUSH", "RECOVERED", "AMBIGUOUS"] {
        let Some(mut e) = start() else { return };
        r24_seed(&mut e, mode);
        ieo_coord::api::migrate(&mut e.db()).unwrap();
        e.reopen_server(None);
        let row=e.db().query_one("SELECT a.target_sha,w.result->>'head_sha' FROM assignments a CROSS JOIN github_write_intents w ORDER BY w.request_id LIMIT 1",&[]).unwrap();
        let (a, b) = (row.get::<_, String>(0), row.get::<_, String>(1));
        let got = r19_guard(&e, 0, &a);
        println!("P07 R24-6 mode={mode} stale={}", got.0);
        r19_mismatch(got);
        r11_develop(&e, 1, &b);
        if mode == "AMBIGUOUS" {
            r19_mismatch(r19_guard(&e, 0, &b));
            r19_branch(&e, "confirmed", &b);
            ieo_coord::api::migrate(&mut e.db()).unwrap();
            e.reopen_server(None);
        }
        let fresh = r19_guard(&e, 0, &b);
        assert_eq!(fresh.0, 201, "{fresh:?}");
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("current", "submit", &b, 0))
                .0,
            201
        );
    }
}

#[test]
fn p07_r24_4_terminal_timeout_without_any_checkpoint_checks_deliveries() {
    for control in ["accepted", "unknown", "missing", "none", "not_accepted"] {
        let Some(mut e) = start() else { return };
        let digest = r13_two_tasks(&e);
        let expire = |n| {
            age_all_reviews(&e);
            e.post(
                "assigner",
                REVIEW,
                &r10_event(&format!("timeout-{n}"), "timeout", SHA1, n),
            )
        };
        assert_eq!(expire(0).1["replacement_candidate"], true);
        assert_eq!(
            assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
            201
        );
        if control != "none" {
            let raw = checkpoint(
                1,
                1,
                &digest,
                json!({"role":"guardrail","assignment_id":"G1","phase":"takeover",
                "session_id":"no-takeover","delivery_id":"D-t-unclaimed","target_sha":SHA1}),
            );
            ensure_delivery(&e, raw.as_bytes());
            if control != "missing" {
                e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-unclaimed',1,'[]',$1)",&[&control]).unwrap();
            }
        }
        let stop = expire(1);
        let unresolved = matches!(control, "unknown" | "missing");
        if unresolved {
            assert_eq!(stop.0, 409, "{stop:?}")
        } else {
            assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
        }
        let allowed = matches!(control, "none" | "not_accepted");
        for restart in [false, true] {
            if restart {
                e.reopen_server(None);
            }
            let next = if unresolved {
                assign(
                    &e,
                    "guardrail",
                    "G2",
                    0,
                    "01-02",
                    SHA2,
                    json!({"assignment_id":"G1","generation":1}),
                )
            } else {
                r16_next(&e, true, true)
            };
            let n = e
                .db()
                .query_one(
                    "SELECT count(*) FROM assignments WHERE assignment_id='G2'",
                    &[],
                )
                .unwrap()
                .get::<_, i64>(0);
            println!(
                "P07 R24-4 result={control} restart={restart} stop={} next={} assignments={n}",
                stop.0, next.0
            );
            assert_eq!(
                next.0,
                if allowed {
                    if restart { 200 } else { 201 }
                } else {
                    409
                },
                "{next:?}"
            );
            assert_eq!(n, i64::from(allowed));
        }
    }
}

#[test]
fn p07_r24_8_only_an_effective_revision_withdraws_acceptance() {
    for hold in [false, true] {
        for late in [true, false] {
            let Some(mut e) = start() else { return };
            r18_plan(&e, false);
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            full_evidence(&e, SHA1, "verified");
            let send = |n| {
                let mut claim = r10_claim("one", "G1", 0, SHA1, n, n == 2 && !hold);
                if hold && n == 2 {
                    claim["body"]["verdict"] = json!("needs_confirmation");
                }
                let got = e.post("gr-a", "/v0/agent/reports", &claim);
                assert_eq!(got.0, 202, "{got:?}");
                assert_eq!(got.1["disposition"], "current");
            };
            send(1);
            if late {
                send(3);
            }
            assert_eq!(judge(&e, "accepted", "01-01").1["outcome"], "accepted");
            send(2);
            if !late {
                send(3);
            }
            for restart in [false, true] {
                if restart {
                    e.reopen_server(None);
                }
                let got = r13_next(&e, false);
                println!(
                    "P07 R24-8 late={late} hold={hold} restart={restart} next={}",
                    got.0
                );
                if late {
                    assert_eq!(got.0, if restart { 200 } else { 201 }, "{got:?}");
                } else {
                    r17_prerequisite_denied(got);
                }
            }
            if !late {
                assert_eq!(judge(&e, "again", "01-01").1["outcome"], "accepted");
                assert_eq!(r13_next(&e, false).0, 201);
            }
        }
    }
}

#[test]
fn p07_r24_3_shared_push_precedes_first_reviewer() {
    for phase in ["deferred", "deferred-recovery"] {
        push_sequence(PushCase::Shared(phase));
    }
}
#[test]
fn p07_r24_7_new_preopen_scope_does_not_inherit_old_ref() {
    for phase in ["other", "omitted"] {
        push_sequence(PushCase::Shared(phase));
    }
}

#[path = "review_lifecycle/r26.rs"]
mod r26;

#[test]
fn p07_r60_1_terminal_timeout_fences_the_same_head_after_invalidation() {
    let Some(mut e) = start() else { return };
    r10_start(&e, 3);
    age_all_reviews(&e);
    let first = r10_event("first", "timeout", SHA1, 0);
    assert_eq!(e.post("assigner", REVIEW, &first).0, 201);
    assert_eq!(
        assign(&e, "guardrail", "G2", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    age_all_reviews(&e);
    let mut last = r10_event("last", "timeout", SHA1, 0);
    last["assignment_id"] = json!("G2");
    let (status, stop) = e.post("assigner", REVIEW, &last);
    assert_eq!(status, 201, "{stop}");
    assert_eq!(stop["phase"], "Blocked");
    let id = stop["decision_event_id"].as_str().unwrap();
    let decision = r10_decision(&e, id);

    let mut invalidate = r10_event("move", "invalidate", SHA2, 0);
    invalidate["assignment_id"] = json!("G2");
    for (generation, sha) in [(1, SHA2), (2, SHA1)] {
        let prior = json!({"assignment_id":"D1","generation":generation-1});
        assert_eq!(
            assign(&e, "development", "D1", generation, "01-01", sha, prior).0,
            201
        );
        if sha == SHA2 {
            assert_eq!(e.post("assigner", REVIEW, &invalidate).0, 201);
        }
    }
    invalidate["head_sha"] = json!(SHA1);
    invalidate["event_id"] = json!("return");
    for restarted in [false, true] {
        if restarted {
            e.reopen_server(None);
        }
        let change = e.post("assigner", REVIEW, &invalidate);
        let issue = assign(&e, "guardrail", "G3", 0, "01-01", SHA1, json!(null));
        println!(
            "P07 R60-1 restart={restarted} invalidate={} issue={}",
            change.0, issue.0
        );
        assert_eq!((change.0, issue.0), (409, 409), "{change:?} {issue:?}");
        assert_eq!(code(&change.1), "REVIEW_TRANSITION_DENIED");
        assert_eq!(code(&issue.1), "OWNERSHIP_CONFLICT");
        assert_eq!(e.post("assigner", REVIEW, &last), (200, stop.clone()));
        assert_eq!(r10_decision(&e, id), decision);
        let row = e.db().query_one(
            "SELECT issued,
             (SELECT count(*) FROM assignment_heads WHERE role='guardrail'),
             (SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'),
             (SELECT count(*) FROM review_transitions WHERE request->>'action'
                IN ('submit','replace','reassign','head_changed') AND response->>'outcome'='recorded'),
             (SELECT count(*) FROM events WHERE report_type='decision_request')
             FROM task_attempts WHERE role='guardrail'", &[]).unwrap();
        assert_eq!(
            (0..5).map(|i| row.get::<_, i64>(i)).collect::<Vec<_>>(),
            [2, 0, 1, 2, 1]
        );
        println!(
            "P07 R60-1 restart={restarted} issued=2 active=0 replace=1 reviews=2 stop=1 outbox=1"
        );
    }
}
