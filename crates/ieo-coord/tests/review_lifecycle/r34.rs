//! Review 34. The upgrade run uses databases created by the base HTTP API.
//! Single-checkout runs rebuild only the old receipt shapes in disposable DBs.
use super::*;

fn pre_verdict(e: &Env, pr: bool) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    full_evidence(e, SHA1, "outside");
    let claim = r10_claim("claim-pre", "G1", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let j = judge(e, "outside", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
    if pr {
        submit(e, 0, SHA1);
        let mut vote = r10_event("same-report", "approve", SHA1, 0);
        vote["report_id"] = json!("claim-pre");
        vote["report_revision"] = json!(1);
        let v = e.post("assigner", REVIEW, &vote);
        assert_eq!(v.1["approved_head"], SHA1, "{v:?}");
    }
}

#[test]
fn p07_r34_1_judgment_must_cover_this_review() {
    for mode in ["fresh", "legacy", "outside"] {
        let Some(mut e) = start() else { return };
        let pr = mode != "outside";
        if mode != "legacy" || !old(&mut e, "PRLESS") {
            pre_verdict(&e, pr);
            if mode == "legacy" {
                no_old_cursors(&e);
                legacy_shape(
                    &e,
                    "history",
                    "UPDATE history SET subject=subject-'approval_seq'-'review_cut'-'sprint_id'-'repo_id' WHERE action='verdict.recorded'",
                    &[],
                );
            }
        }
        let dependent = |e: &Env| {
            assign(
                e,
                "development",
                "D2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"D1","generation":0}),
            )
        };
        let separate = |e: &Env| {
            assign(
                e,
                "guardrail",
                "G3",
                0,
                "01-03",
                SHA3,
                json!({"assignment_id":"G1","generation":0}),
            )
        };
        if pr {
            for pass in 0..2 {
                if pass > 0 || mode == "legacy" {
                    restart(&mut e, None);
                }
                let (d, g) = (dependent(&e).0, separate(&e).0);
                let heads = count(
                    &e,
                    "SELECT count(*) FROM assignment_heads WHERE assignment_id IN ('D1','G1') AND generation=0",
                );
                let spent = count(&e, "SELECT sum(issued)::bigint FROM task_attempts");
                println!(
                    "P07 R34-1 mode={mode} pass={pass} dependent={d} guard={g} heads={heads} issued={spent}"
                );
                assert_eq!((d, g, heads, spent), (409, 409, 2, 2));
            }
            assert_eq!(
                judge(&e, "without-pr-proof", "01-01").1["outcome"],
                "not_accepted"
            );
            r11_evidence(&e, SHA1, "now");
            assert_eq!(judge(&e, "with-pr-proof", "01-01").1["outcome"], "accepted");
        }
        for pass in 0..2 {
            if pass > 0 {
                restart(&mut e, None);
            }
            let (d, g) = (dependent(&e).0, separate(&e).0);
            println!("P07 R34-1 mode={mode} pass={pass} accepted dependent={d} guard={g}");
            assert_eq!((d, g), (expected(pass, true), expected(pass, true)));
        }
    }
}

// The old API journaled the transaction start, even if the assignment
// waited for a transition. Keep the actual journal order intact.
fn started_early(e: &Env, action: &str) {
    legacy_shape(
        e,
        "assignments",
        "UPDATE assignments SET issued_at=(SELECT recorded_at-interval '1 microsecond' FROM review_transitions WHERE request->>'action'=$1 ORDER BY seq LIMIT 1) WHERE assignment_id='D1' AND generation=1",
        &[&action],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=(SELECT issued_at FROM assignments WHERE assignment_id='D1' AND generation=1) WHERE action='assignment.issued' AND subject->>'assignment_id'='D1' AND subject->>'generation'='1'",
        &[],
    );
}

fn direct(e: &Env, unlabelled: bool) {
    ready_sprint(e, 4);
    if unlabelled {
        assert_eq!(
            assign(e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
            201
        );
    } else {
        r11_develop(e, 0, SHA1);
    }
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
}

fn roundtrip(e: &Env, wait: bool) {
    direct(e, false);
    submit(e, 0, SHA1);
    r11_develop(e, 1, SHA2);
    r11_develop(e, 2, SHA1);
    omit_departure(e);
    if !wait {
        legacy_shape(
            e,
            "review_transitions",
            "UPDATE review_transitions SET recorded_at=clock_timestamp() WHERE request->>'action'='submit'",
            &[],
        );
    }
    assert_eq!(r10_verdict(e, "ok", SHA1, 0, false)["approved_head"], SHA1);
    r11_evidence(e, SHA1, "all");
    no_old_cursors(e);
    if wait {
        started_early(e, "submit");
    }
}

#[test]
fn p07_r34_2_direct_submit_waiting_developer() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, wait) in [("DEVWAIT", true), ("DEVFIRST", false)] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            roundtrip(&e, wait);
        }
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            let after = count(
                &e,
                "SELECT count(*) FROM assignments b JOIN assignments a USING(assignment_id) CROSS JOIN review_transitions t WHERE t.request->>'action'='submit' AND b.assignment_id='D1' AND b.generation=1 AND a.generation=2 AND b.issued_at<t.recorded_at AND a.issued_at>t.recorded_at",
            );
            let (n, v, pre) = (
                changes(&e),
                flags(&e),
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'pre_submission'='true'",
                ),
            );
            println!(
                "P07 R34-2 tag={tag} pass={pass} return_after={after} changes={n} violations={v} pre={pre}"
            );
            assert_eq!(
                (after, n, v, pre),
                (i64::from(wait), 1, i64::from(wait), i64::from(!wait))
            );
        }
        assert_eq!(
            e.post(
                "assigner",
                REVIEW,
                &r10_event("invalidate", "invalidate", SHA1, 0)
            )
            .0,
            201
        );
        restart(&mut e, Some(&cfg));
        assert_eq!(
            assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
            201
        );
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("again", "reassign", SHA1, 1))
                .0,
            201
        );
        let accepted = r10_verdict(&e, "fresh", SHA1, 1, false)["approved_head"] == SHA1;
        restart(&mut e, Some(&cfg));
        let verdict = judge(&e, "new-review", "01-01").1["outcome"].clone();
        let merge = remote(&e, &api, "fresh-merge", 2, SHA1, 200);
        let intents = count(&e, "SELECT count(*) FROM github_write_intents");
        println!(
            "P07 R34-2 tag={tag} accepted={accepted} verdict={verdict} merge={merge:?} intents={intents}"
        );
        assert_eq!(
            (accepted, verdict, merge, intents),
            if wait {
                (false, json!("not_accepted"), (409, 0), 0)
            } else {
                (true, json!("accepted"), (200, 2), 1)
            }
        );
    }
}

fn later_issue(e: &Env, action: &str) {
    let proved=e.db().query_one("SELECT count(*) FROM history h CROSS JOIN review_transitions t CROSS JOIN evidence ev WHERE h.action='assignment.issued' AND h.subject->>'assignment_id'='D1' AND h.subject->>'generation'='1' AND t.request->>'action'=$1 AND h.at<t.recorded_at AND ev.stored_at>t.recorded_at AND ev.evidence_id='ordered-a' AND h.seq>review_observation_seq(ev.repo_id,ev.seq,true)",&[&action]).unwrap().get::<_,i64>(0);
    assert_eq!(proved, 1);
}

#[test]
fn p07_r34_3_direct_submit_preserves_first_named_ref() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, named) in [("REFWAIT", true), ("NOPIN", false)] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            direct(&e, !named);
            submit(&e, 0, SHA1);
            r19_branch(&e, "ordered-a", SHA1);
            r22_reissue(&e, 1, true);
            assert_eq!(r10_verdict(&e, "ok", SHA1, 0, false)["approved_head"], SHA1);
            r11_evidence(&e, SHA1, "all");
            no_old_cursors(&e);
            started_early(&e, "submit");
        }
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            later_issue(&e, "submit");
            let binding: String = e
                .db()
                .query_one(
                    "SELECT subject->>'branch_ref' FROM history WHERE action='review.branch_bound'",
                    &[],
                )
                .unwrap()
                .get(0);
            if pass == 0 {
                turn(&e);
            }
            let current=replay(&e,r10_claim("claim-ok","G1",0,SHA1,1,false))["counts_for_current_judgment"].clone();
            let repro = r16_queue(&e, "queue-ref", 0, SHA1).0;
            let verdict = judge(&e, &format!("ref-{pass}"), "01-01").1["outcome"].clone();
            let (n, v) = (changes(&e), flags(&e));
            println!(
                "P07 R34-3 tag={tag} pass={pass} binding={binding} changes={n} violations={v} current={current} repro={repro} verdict={verdict}"
            );
            if named {
                let m = remote_on(&e, &api, "ref-merge", 1, SHA1, 200, "other");
                println!("P07 R34-3 tag={tag} pass={pass} merge={m:?}");
                assert_eq!(
                    (binding.as_str(), n, v, current, repro, verdict, m),
                    (
                        "refs/heads/p07",
                        1,
                        1,
                        json!(false),
                        409,
                        json!("not_accepted"),
                        (409, 0)
                    )
                );
            } else {
                assert_eq!(
                    (binding.as_str(), n, v, current, verdict),
                    ("refs/heads/other", 0, 0, json!(true), json!("accepted"))
                );
                assert!(matches!(repro, 200 | 202));
            }
        }
    }
}

fn rejected(e: &Env, wait: bool) {
    direct(e, false);
    submit(e, 0, SHA1);
    let no = prepared_reject(e);
    assert_eq!(e.post("assigner", REVIEW, &no).1["phase"], "Correction");
    if wait {
        r19_branch(e, "ordered-a", SHA1);
    }
    r11_develop(e, 1, SHA2);
    if !wait {
        // The old API permitted rejection after a local SHA change.
        // Current HTTP would preserve it as late. Place that older
        // receipt between issuance of B and the first B observation.
        legacy_shape(
            e,
            "review_transitions",
            "UPDATE review_transitions SET recorded_at=clock_timestamp() WHERE event_id='reject'",
            &[],
        );
    }
    r19_branch(e, "ordered-b", SHA2);
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
    submit(e, 1, SHA2);
    assert_eq!(
        r10_verdict(e, "ok-b", SHA2, 1, false)["approved_head"],
        SHA2
    );
    r11_evidence(e, SHA2, "all-b");
    if changes(e) > 0 {
        omit_departure(e);
    }
    no_old_cursors(e);
    if wait {
        started_early(e, "reject");
    }
}

#[test]
fn p07_r34_4_rejection_before_waiting_correction() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, wait) in [("REJDEV", true), ("EARLYDEV", false)] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            rejected(&e, wait);
        }
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            if wait {
                later_issue(&e, "reject");
            }
            let n = flags(&e);
            let verdict = judge(&e, &format!("judge-b-{pass}"), "01-01").1["outcome"].clone();
            let m = remote(&e, &api, "merge-b", 1, SHA2, 200);
            println!(
                "P07 R34-4 tag={tag} pass={pass} violations={n} verdict={verdict} merge={m:?}"
            );
            assert_eq!(
                (n, verdict, m),
                if wait {
                    (0, json!("accepted"), (200, if pass == 0 { 2 } else { 0 }))
                } else {
                    (1, json!("not_accepted"), (409, 0))
                }
            );
        }
    }
}

fn opened_push(e: &Env, tag: &str) {
    direct(e, false);
    r19_open(e);
    submit(e, 0, SHA1);
    assert_eq!(r16_queue(e, "waiting-a", 0, SHA1).0, 202);
    let pending = tag == "OPENPENDING";
    let proved = tag != "ambiguous";
    if pending {
        r11_develop(e, 1, SHA1);
    }
    assert_eq!(r10_verdict(e, "no", SHA1, 0, true)["phase"], "Correction");
    if proved && !pending {
        r11_develop(e, 1, SHA1);
    }
    no_old_cursors(e);
    let intent = json!({
        "repository":"example/fixture", "branch":"p07", "merge":false,
        "candidate":{"assignment_id":"D1","generation":u64::from(proved),"repo_id":"repo-a",
            "sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":SHA2}
    });
    let mut result = json!({"outcome":"pushed","head_sha":SHA2});
    if tag == "OPENLOST" {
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
fn p07_r34_5_open_before_confirmed_correction() {
    for tag in ["OPENPUSH", "OPENLOST", "OPENPENDING", "ambiguous"] {
        let Some(mut e) = start() else { return };
        let proved = tag != "ambiguous";
        if !proved || !old(&mut e, tag) {
            opened_push(&e, tag);
        }
        for pass in 0..2 {
            restart(&mut e, None);
            let receipt = e
                .db()
                .query_one(
                    "SELECT a.target_sha, w.result FROM assignments a JOIN github_write_intents w
                 ON a.assignment_id=w.request->'candidate'->>'assignment_id'
                 AND a.generation::text=w.request->'candidate'->>'generation'
                 WHERE w.result->>'outcome'='pushed' AND w.result->>'head_sha'<>a.target_sha",
                    &[],
                )
                .unwrap();
            let a: String = receipt.get(0);
            assert_eq!(
                receipt.get::<_, Value>(1)["reconciled"] == true,
                tag == "OPENLOST"
            );
            let (n, v) = (changes(&e), flags(&e));
            let claim = r10_claim("claim-no", "G1", 0, &a, 1, true);
            let now = replay(&e, claim)["counts_for_current_judgment"].clone();
            println!("P07 R34-5 tag={tag} pass={pass} changes={n} violations={v} current={now}");
            if proved {
                let new = r16_queue(&e, "new-repro", 0, &a).0;
                let late =
                    replay(&e, r10_claim("late", "G1", 0, &a, 1, true))["disposition"].clone();
                println!("P07 R34-5 tag={tag} pass={pass} queue={new} late={late}");
                assert_eq!(
                    (n, v, now, new, late),
                    (1, 0, json!(false), 409, json!("preserved_late"))
                );
                r16_no_runs(&e, "waiting-a", 0, &a);
            } else {
                assert_eq!((n, v), (0, 0));
            }
        }
    }
}

#[test]
fn p07_r34_6_changed_after_proposal_upgrade() {
    proposal_stop(true);
}

#[path = "r36.rs"]
mod r36;
