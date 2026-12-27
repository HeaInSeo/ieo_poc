//! Three sequences from the R38 review, using the same HTTP entry points
//! and mock repository as the original positive and negative controls.
use super::*;

#[test]
fn p07_r38_1_departure_before_reassignment() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for mode in ["steady", "live", "restart", "restore", "ref"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        pre_submit(&e);
        let stopped = e.post(
            "assigner",
            REVIEW,
            &r10_event("invalidate", "invalidate", SHA1, 0),
        );
        assert_eq!(stopped.0, 201, "{stopped:?}");
        restart(&mut e, Some(&cfg));
        let successor = assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
        assert_eq!(successor.0, 201, "{successor:?}");
        let early = r10_claim("pre-again", "G1", 1, SHA1, 1, false);
        let report = e.post("gr-a", "/v0/agent/reports", &early);
        assert_eq!(report.1["disposition"], "current", "{report:?}");
        assert_eq!(report.1["counts_for_current_judgment"], false);
        let changed = mode != "steady";
        let generation = if mode == "ref" {
            r19_branch(&e, "again-away", SHA2);
            r19_branch(&e, "again-back", SHA1);
            1
        } else if changed {
            r11_develop(&e, 2, SHA2);
            r11_develop(&e, 3, SHA1);
            3
        } else {
            1
        };
        let retired = "SELECT count(*) FROM history WHERE action='review.guardrail_retired'
            AND subject->>'assignment_id'='G1' AND subject->>'generation'='1'";
        if mode == "restore" && count(&e, retired) > 0 {
            // Upgrade from the pre-fix DB, which lacks this marker.
            legacy_shape(
                &e,
                "history",
                "DELETE FROM history WHERE action='review.guardrail_retired'
                AND subject->>'assignment_id'='G1' AND subject->>'generation'='1'",
                &[],
            );
        }
        if mode == "restart" || mode == "restore" {
            restart(&mut e, Some(&cfg));
        }
        let reassign = e.post("assigner", REVIEW, &r10_event("new", "reassign", SHA1, 1));
        let mut decision = r10_event("old-vote", "approve", SHA1, 1);
        decision["report_id"] = json!("pre-again");
        decision["report_revision"] = json!(1);
        let approval = e.post("assigner", REVIEW, &decision);
        let active =
            e.post("gr-a", "/v0/agent/reports", &early).1["counts_for_current_judgment"].clone();
        let result = judge(&e, "check-pre", "01-01").1["outcome"].clone();
        let merge = remote(&e, &api, "early-merge", generation, SHA1, 200);
        println!(
            "P07 R38-1 mode={mode} reassign={} current={active} approved={} verdict={result} merge={merge:?}",
            reassign.0,
            approval.1["approved_head"] == SHA1
        );
        if !changed {
            assert_eq!((reassign.0, approval.0, merge), (201, 201, (200, 2)));
            assert_eq!(approval.1["approved_head"], SHA1);
            assert_eq!(result, "accepted");
            continue;
        }
        assert_eq!(active, false);
        assert_ne!(approval.1["approved_head"], SHA1);
        assert_eq!(result, "not_accepted");
        assert_eq!(merge, (409, 0));
        assert_eq!(count(&e, "SELECT count(*) FROM github_write_intents"), 0);
        assert_eq!(reassign.0, 409);
        restart(&mut e, Some(&cfg));
        assert_eq!(count(&e, retired), 1);
        let new = r19_guard(&e, 2, SHA1);
        assert_eq!(new.0, 201, "{new:?}");
        let fresh = e.post(
            "assigner",
            REVIEW,
            &r10_event("successor", "reassign", SHA1, 2),
        );
        assert_eq!(fresh.0, 201, "{fresh:?}");
        let pass = r10_verdict(&e, "fresh", SHA1, 2, false);
        assert_eq!(pass["unauthorized_head_change"], false);
        assert_eq!(pass["approved_head"], SHA1);
        assert_eq!(judge(&e, "fresh-verdict", "01-01").1["outcome"], "accepted");
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &early).1["counts_for_current_judgment"],
            false
        );
    }
}

// CI uses the old receipt shape, including absence of a journal position.
// The migration run imports the original API rows from the previous release.
fn head_correction(e: &Env, tag: &str) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    if tag.starts_with("OPEN") {
        r19_open(e);
    }
    submit(e, 0, SHA1);
    r11_develop(e, 1, SHA2);
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
    let second = e.post(
        "assigner",
        REVIEW,
        &r10_event("changed-b", "head_changed", SHA2, 1),
    );
    assert_eq!(second.1["phase"], "Pending", "{second:?}");
    assert_eq!(r16_queue(e, "waiting-b", 1, SHA2).0, 202);
    assert_eq!(r10_verdict(e, "no-b", SHA2, 1, true)["phase"], "Correction");
    no_old_cursors(e);
    let intent = json!({"repository":"example/fixture","branch":"p07","merge":false,
        "candidate":{"assignment_id":"D1","generation":1,"repo_id":"repo-a",
        "sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":SHA3}});
    let mut result = json!({"outcome":"pushed","head_sha":SHA3});
    if tag.ends_with("LOST") {
        result["reconciled"] = json!(true);
    }
    e.db()
        .execute(
            "INSERT INTO github_write_intents VALUES ('repo-a','legacy-push',7,'dev-a',$1,$2)",
            &[&intent, &result],
        )
        .unwrap();
}

#[test]
fn p07_r38_2_correction_after_changed_candidate() {
    check_head_correction(
        &["NEWHEAD", "NEWHEADLOST", "OPENHEAD", "OPENHEADLOST"],
        "R38",
    );
}

fn check_head_correction(tags: &[&str], round: &str) {
    for &tag in tags {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            head_correction(&e, tag);
            if tag.starts_with("OPENWAIT") {
                started_early(&e, "submit");
            }
        }
        if tag.starts_with("OPENWAIT") {
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM assignments a CROSS JOIN review_transitions t
               WHERE a.assignment_id='D1' AND a.generation=1 AND t.request->>'action'='submit'
                 AND a.issued_at<t.recorded_at"
                ),
                1
            );
        }
        let receipt = |e: &Env| {
            e.db()
                .query_one(
                    "SELECT result FROM github_write_intents WHERE request_id='legacy-push'",
                    &[],
                )
                .unwrap()
                .get::<_, Value>(0)
        };
        let original = receipt(&e);
        assert_eq!(original["outcome"], "pushed");
        assert_eq!(original["reconciled"] == true, tag.ends_with("LOST"));
        let head = e
            .db()
            .query_one(
                "SELECT target_sha FROM assignments WHERE assignment_id='D1' AND generation=1",
                &[],
            )
            .unwrap()
            .get::<_, String>(0);
        assert_ne!(original["head_sha"], head.as_str());
        for pass in 0..2 {
            restart(&mut e, None);
            let send = |id| {
                e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim(id, "G1", 1, &head, 1, true),
                )
                .1
            };
            let current = send("claim-no-b")["counts_for_current_judgment"].clone();
            let late = send("new-b")["disposition"].clone();
            let queue = r16_queue(&e, "verify-b", 1, &head);
            let departures=count(&e,"SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'
                AND seq>(SELECT seq FROM review_transitions WHERE event_id='changed-b')");
            println!(
                "P07 {round}-2 tag={tag} pass={pass} departures={departures} current={current} late={late} queue={}",
                queue.0
            );
            assert_eq!(
                (departures, current, late, queue.0),
                (1, json!(false), json!("preserved_late"), 409)
            );
            assert_eq!(code(&queue.1), "STALE_ASSIGNMENT");
            if round == "R40" {
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM review_transitions d
                    JOIN review_transitions r ON d.request->>'review_seq'=r.seq::text
                    WHERE d.request->>'source'='legacy_correction:legacy-push'
                      AND r.event_id='changed-b' AND d.request->>'reviewer_generation'='1'"
                    ),
                    1
                );
            }
            assert_eq!(receipt(&e), original);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('submit','head_changed','replace','reassign') AND response->>'outcome'='recorded'"
                ),
                2
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE event_id='changed-b' AND response->>'unauthorized_head_change'='true'"
                ),
                1
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='prior_violation' AND seq>(SELECT seq FROM review_transitions WHERE event_id='changed-b')"
                ),
                0
            );
            r16_no_runs(&e, "waiting-b", 1, &head);
        }
    }
}

#[test]
fn p07_r38_3_repeated_invalidation_keeps_the_original_stop() {
    for reboot in [false, true] {
        proposal_sequence(false, true, Some(reboot));
    }
}

#[path = "r40.rs"]
mod r40;
