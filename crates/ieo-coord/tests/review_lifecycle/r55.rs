//! Returning Guardrail approval and migrated departures at delivery.
use super::*;

fn release(e: &Env) -> (u16, Value) {
    assign(e, "guardrail", "G6", 0, "01-03", SHA3, previous("G4"))
}
fn retained(e: &Env) {
    let r = release(e);
    assert_eq!(
        (r.0, code(&r.1)),
        (409, "OWNERSHIP_CONFLICT".into()),
        "{r:?}"
    );
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM assignments WHERE assignment_id='G6'"
        ),
        0
    );
}

#[test]
fn p07_r55_1_returned_pr_requires_both_approvals_and_a_matching_judgment() {
    let (cfg, _dir, _api) = checks();
    let mut failures = Vec::new();
    for configured in [false, true] {
        let github = configured.then_some(&cfg);
        for case in ["renewed", "withdrawn", "revision", "earlier"] {
            let Some(mut e) = start_with_github(github.cloned()) else {
                return;
            };
            let original = initial(&e, false);
            opinion(&e, "no", "q", "changes_requested");
            opinion(&e, "clear", "q", "dismissed");
            let back = assign(&e, "guardrail", "G4", 0, "01-01", SHA1, previous("G3"));
            assert_eq!(back.0, 201, "{back:?}");
            let before = case == "earlier";
            if before {
                opinion(&e, "fresh", "z", "approved");
                assert_eq!(judge(&e, "before-pr", "01-01").1["outcome"], "accepted");
            }
            let mut sub = r10_event("returned-pr", "submit", SHA1, 0);
            sub["assignment_id"] = json!("G4");
            let submitted = e.post("assigner", REVIEW, &sub);
            assert_eq!(submitted.0, 201, "{submitted:?}");
            let claim = r10_claim("returned-yes", "G4", 0, SHA1, 1, false);
            assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
            let mut vote = r10_event("approve-back", "approve", SHA1, 0);
            vote["assignment_id"] = json!("G4");
            vote["report_id"] = json!("returned-yes");
            vote["report_revision"] = json!(1);
            let approved = e.post("assigner", REVIEW, &vote);
            assert_eq!(approved.1["approved_head"], SHA1, "{approved:?}");
            retained(&e);
            if !before {
                let denied = judge(&e, "J2", "01-01");
                assert_eq!(denied.1["outcome"], "not_accepted", "{denied:?}");
                assert_eq!(completed(&e), (1, 1));
                retained(&e);
                opinion(&e, "fresh", "z", "approved");
                retained(&e);
                let accepted = judge(&e, "J3", "01-01");
                assert_eq!(accepted.1["outcome"], "accepted", "{accepted:?}");
                let inputs = accepted.1["facts"]["inputs"].as_array().unwrap();
                assert!(
                    inputs.contains(&json!("evidence:fresh"))
                        && !inputs.contains(&json!("evidence:yes"))
                );
                let bound = inputs.contains(&json!("claim:returned-yes"));
                if !bound {
                    failures.push(format!("{configured}/{case}: missing approval"));
                }
                println!(
                    "P07 R55-1 configured={configured} case={case} pre=409 j2=not_accepted fresh=409 j3=accepted external=true claim={bound}"
                );
                if case == "withdrawn" {
                    opinion(&e, "withdraw", "z", "dismissed");
                } else if case == "revision" {
                    let newer = r10_claim("returned-yes", "G4", 0, SHA1, 2, false);
                    let saved = e.post("gr-a", "/v0/agent/reports", &newer);
                    assert_eq!(saved.0, 202, "{saved:?}");
                }
                prior(&e, "J3", &accepted.1);
            }
            for boot in 0..2 {
                if boot > 0 {
                    restart(&mut e, github);
                }
                prior(&e, "J1", &original);
                let got = release(&e);
                let rows = count(
                    &e,
                    "SELECT count(*) FROM assignments WHERE assignment_id='G6' AND generation=0",
                );
                println!(
                    "P07 R55-1 configured={configured} case={case} boot={boot} handoff={} issued={rows}",
                    got.0
                );
                if case == "renewed" {
                    if (got.0, rows) != (expected(boot, true), 1) {
                        failures.push(format!("{configured}/{boot}: {got:?}, {rows} assignments"));
                    }
                } else {
                    assert_eq!(
                        (got.0, code(&got.1), rows),
                        (409, "OWNERSHIP_CONFLICT".into(), 0),
                        "{got:?}"
                    );
                }
                assert_eq!(completed(&e), (2, 2));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn p07_r55_2_migrated_departure_is_scoped_to_the_delivered_submission() {
    let mut answers = Vec::new();
    for tag in ["FINALFAIL", "BOTHFAIL", "FIRSTFAIL"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            legacy_rejections(&e, tag);
            // The older fixture uses an ambiguous equality at submission.
            // Keep both observations strictly inside the submitted interval.
            legacy_shape(
                &e,
                "evidence",
                "UPDATE evidence SET stored_at=stored_at+CASE WHEN evidence_id LIKE 'away-%'
                     THEN interval '1 microsecond' ELSE interval '2 microseconds' END
                 WHERE evidence_id IN ('away-0','back-0','away-3','back-3')",
                &[],
            );
        }
        let receiver = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let address = receiver.server_addr().to_ip().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("fixture");
        std::fs::write(&file, "fixture").unwrap();
        for boot in 0..2 {
            drop(e.http_server.take());
            ieo_coord::api::migrate(&mut e.db()).unwrap();
            let (mut app, tokens, _) = crate::common::fixture(&e.cfg, "departure");
            app.ctx.roles["repo-a"]["guardrail"] = json!({"url":format!("http://{address}"),"adapter_token_file":file,"quota_group_id":"anthropic-shared-0104","image_digest":"sha256:img","profile_id":"guard-profile","profile_revision":1});
            e.tokens = tokens;
            e.app = std::sync::Arc::new(app);
            let (addr, server) = TestHttpServer::start(e.app.clone(), e.cfg.clone());
            e.addr = addr;
            e.http_server = Some(server);
            let departed = e
                .db()
                .query_one(
                    "SELECT review_head_departed('repo-a','POC-01','01-01')",
                    &[],
                )
                .unwrap()
                .get::<_, bool>(0);
            assert_eq!(departed, tag != "FIRSTFAIL");
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM history WHERE action='review.guardrail_retired'
                  AND subject->>'assignment_id'='G1' AND subject->>'generation'='3'"
                ),
                0
            );
            let linked = count(
                &e,
                "SELECT count(*) FROM review_transitions v JOIN review_transitions s
                  ON v.request->>'review_seq'=s.seq::text
                 WHERE v.request->>'action'='prior_violation' AND s.request->>'action'='submit'
                   AND s.request->>'generation'='3' AND s.request->>'assignment_id'='G1'",
            );
            assert_eq!(linked, i64::from(departed));
            let request = format!("legacy-{tag}-{boot}");
            let existing = count(&e, "SELECT count(*) FROM role_deliveries");
            let got = e.post_k(
                "operator",
                "/v0/repos/repo-a/roles/guardrail/deliveries",
                &request,
                &json!({
                    "assignment_id": "G1", "generation": 3, "attempt_id": request,
                    "session_id": format!("77777777-7777-4777-8777-77777777777{boot}"),
                    "prompt":"synthetic review", "new_session":true
                }),
            );
            let rows = count(&e, "SELECT count(*) FROM role_deliveries") - existing;
            let contacts = usize::from(receiver.try_recv().unwrap().is_some());
            let decisions = count(
                &e,
                "SELECT count(*) FROM events WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:blocked'",
            );
            let outbox = count(
                &e,
                "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:blocked'",
            );
            println!(
                "P07 R55-2 tag={tag} boot={boot} departed={departed} linked={linked} status={} rows={rows} contacts={contacts} decisions={decisions} outbox={outbox} response={}",
                got.0, got.1
            );
            assert_eq!(
                (got.0, rows, contacts, decisions, outbox),
                (409, 0, 0, 1, 1),
                "{got:?}"
            );
            answers.push((departed, got.1));
        }
    }
    for (departed, body) in answers {
        let (message, correction) = if departed {
            (
                "a retired review generation cannot receive work",
                "issue a new review generation before delivery",
            )
        } else {
            (
                "the current review phase does not authorize this delivery",
                "check the review phase and target generation before delivery",
            )
        };
        assert_eq!(
            body,
            json!({"rejections":[{"code":"STALE_ASSIGNMENT","field":"generation","message":message,"correction":correction,"retryable_after_edit":true}]})
        );
    }
}

#[path = "r56.rs"]
mod r56;
