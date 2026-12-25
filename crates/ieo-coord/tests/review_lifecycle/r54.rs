//! R53. Returning guard claims and the actual review that expired.
use super::*;

#[test]
fn p07_r54_1_returned_guard_cannot_replace_external_renewal() {
    let (cfg, _dir, _api) = checks();
    for configured in [false, true] {
        let github = configured.then_some(&cfg);
        for mode in ["live", "legacy", "withdrawn", "undisputed"] {
            let Some(mut e) = start_with_github(github.cloned()) else {
                return;
            };
            let original = initial(&e, false);
            let disputed = mode != "undisputed";
            if disputed {
                opinion(&e, "first-no", "q", "changes_requested");
                opinion(&e, "first-clear", "q", "dismissed");
            }
            let returned = assign(&e, "guardrail", "G4", 0, "01-01", SHA1, previous("G3"));
            assert_eq!(returned.0, 201, "{returned:?}");
            let vote = r10_claim("returned-yes", "G4", 0, SHA1, 1, false);
            let claim = e.post("gr-a", "/v0/agent/reports", &vote);
            assert_eq!(claim.0, 202, "{claim:?}");
            if disputed {
                opinion(&e, "second-no", "q", "changes_requested");
                opinion(&e, "second-clear", "q", "dismissed");
            }
            if mode == "legacy" {
                legacy_shape(
                    &e,
                    "history",
                    "UPDATE history SET subject=subject-'review_cut' WHERE action='assignment.issued' AND subject->>'role'='guardrail'",
                    &[],
                );
                restart(&mut e, github);
            }
            let second = judge(&e, "J2", "01-01");
            let next = r13_next(&e, false);
            let n = completed(&e);
            println!(
                "P07 R54-1 configured={configured} mode={mode} j2={} totals={n:?} next={}",
                second.1["outcome"], next.0
            );
            assert_eq!(second.0, 201);
            let used = second.1["facts"]["inputs"].as_array().unwrap();
            if !disputed {
                assert_eq!(
                    (second.1["outcome"].clone(), n, next.0),
                    (json!("accepted"), (2, 2), 201)
                );
                assert_eq!(used.contains(&json!("claim:returned-yes")), !configured);
                restart(&mut e, github);
                assert_eq!(r13_next(&e, false).0, 200);
                continue;
            }
            assert_eq!(
                (second.1["outcome"].clone(), n, next.0),
                (json!("not_accepted"), (1, 1), 409)
            );
            assert!(!used.contains(&json!("claim:returned-yes")));
            r17_prerequisite_denied(next);
            restart(&mut e, github);
            r17_prerequisite_denied(r13_next(&e, false));
            opinion(&e, "fresh", "z", "approved");
            r17_prerequisite_denied(r13_next(&e, false));
            issued_once(&e, false);
            let third = judge(&e, "J3", "01-01");
            assert_eq!(third.1["outcome"], "accepted", "{third:?}");
            let inputs = third.1["facts"]["inputs"].as_array().unwrap();
            assert!(
                inputs.contains(&json!("evidence:fresh"))
                    && !inputs.contains(&json!("evidence:yes"))
                    && !inputs.contains(&json!("claim:returned-yes"))
            );
            let withdrawn = mode == "withdrawn";
            if withdrawn {
                // Old judgments could also list the returning guard's claim.
                // Keep it in this fixture and remove the only fresh approval.
                if !configured {
                    legacy_shape(
                        &e,
                        "judgments",
                        "UPDATE judgments SET facts=jsonb_insert(facts,'{inputs,0}',to_jsonb('claim:returned-yes'::text)) WHERE judgment_id='J3'",
                        &[],
                    );
                }
                opinion(&e, "remove-fresh", "z", "dismissed");
            }
            for boot in 0..2 {
                if boot > 0 {
                    restart(&mut e, github);
                }
                prior(&e, "J1", &original);
                prior(&e, "J2", &second.1);
                let got = r13_next(&e, false);
                println!(
                    "P07 R54-1 configured={configured} mode={mode} boot={boot} j3=accepted next={}",
                    got.0
                );
                if withdrawn {
                    r17_prerequisite_denied(got);
                } else {
                    prior(&e, "J3", &third.1);
                    assert_eq!(got.0, expected(boot, true));
                }
                issued_once(&e, !withdrawn);
                assert_eq!(completed(&e), (2, 2));
            }
        }
    }
}

#[test]
fn p07_r54_3_first_expiry_is_not_necessarily_the_first_review() {
    let candidates = [SHA1, SHA2, SHA3];
    let mut questions = vec![];
    for ceiling in 0..=2 {
        let Some(mut e) = start() else { return };
        r10_start(&e, ceiling);
        for n in 0..ceiling {
            let id = format!("reject-{n}");
            assert_eq!(
                r10_verdict(&e, &id, candidates[n as usize], n, true)["phase"],
                "Correction"
            );
            let next = candidates[n as usize + 1];
            for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
                let issued = assign(
                    &e,
                    role,
                    id,
                    n + 1,
                    "01-01",
                    next,
                    json!({"assignment_id":id,"generation":n}),
                );
                assert_eq!(issued.0, 201, "{issued:?}");
            }
            assert_eq!(
                e.post(
                    "assigner",
                    REVIEW,
                    &r10_event(&format!("submit-{n}"), "submit", next, n + 1)
                )
                .0,
                201
            );
        }
        let head = candidates[ceiling as usize];
        age_all_reviews(&e);
        let expiry = e.post(
            "assigner",
            REVIEW,
            &r10_event("expire", "timeout", head, ceiling),
        );
        assert_eq!(expiry.1["replacement_candidate"], true, "{expiry:?}");
        let issue = |e: &Env| {
            assign(
                e,
                "guardrail",
                "G1",
                ceiling + 1,
                "01-01",
                head,
                Value::Null,
            )
        };
        let first = issue(&e);
        assert_eq!(first.0, 202, "{first:?}");
        assert_eq!(first.1["attempts_issued"], ceiling + 1);
        e.reopen_server(None);
        assert_eq!(issue(&e).0, 409);
        let id = first.1["decision_event_id"].as_str().unwrap();
        let notice = r10_decision(&e, id);
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM assignment_heads WHERE role='guardrail'"
            ),
            0
        );
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM events WHERE report_type='decision_request'"
            ),
            1
        );
        let question = notice["decision"]["question"].as_str().unwrap();
        assert_eq!(question, notice["body"]["question"]);
        println!(
            "P07 R54-3 round={} status=202 replay=409 heads=0 decision=1 outbox=1 question={question}",
            ceiling + 1
        );
        questions.push(question.to_owned());
    }
    for q in questions {
        assert!(
            q.contains("현재 검토가 만료") && !q.contains("첫 검토"),
            "{q}"
        );
    }
}

#[path = "r55.rs"]
mod r55;
