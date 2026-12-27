//! P07 R27. The upgrade matrix uses main's HTTP snapshots when present.
//! Single-checkout runs reconstruct only the unavailable historical rows.
use super::*;
fn swap(e: &Env, change: bool) {
    unbound(e);
    submit(e, 0, SHA1);
    age_all_reviews(e);
    if change {
        turn(e);
    }
    let expired = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
    assert_eq!(expired.1["replacement_candidate"], true, "{expired:?}");
    let issue = assign(e, "guardrail", "G2", 0, "01-01", SHA1, json!(null));
    assert_eq!(issue.0, 201, "{issue:?}");
    let claim = r10_claim("claim-second", "G2", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut event = r10_event("second", "approve", SHA1, 0);
    event["assignment_id"] = json!("G2");
    event["report_id"] = json!("claim-second");
    event["report_revision"] = json!(1);
    let result = e.post("assigner", REVIEW, &event);
    assert_eq!(result.1["approved_head"], SHA1, "{result:?}");
    r11_evidence(e, SHA1, "replacement");
    r11_develop(e, 1, SHA1);
}

fn paired(e: &Env, mode: &str) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    assert_eq!(
        r10_verdict(e, "pass", SHA1, 0, false)["approved_head"],
        SHA1
    );
    r11_evidence(e, SHA1, "all");
    let result = judge(e, "prior-accepted", "01-01");
    assert_eq!(result.1["outcome"], "accepted", "{result:?}");
    for (role, id, next) in [("development", "D1", "D3"), ("guardrail", "G1", "G3")] {
        let got = assign(
            e,
            role,
            next,
            0,
            "01-03",
            SHA3,
            json!({"assignment_id":id,"generation":0}),
        );
        assert_eq!(got.0, 201, "{got:?}");
    }
    if mode == "POSTCLOSE" {
        turn(e);
    }
}

fn stale(e: &Env, returned: bool) {
    ready_sprint(e, 4);
    r19_branch(e, "away", SHA2);
    if returned {
        r19_branch(e, "early-return", SHA1);
    }
    assert_eq!(
        assign(e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    r19_open(e);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    assert_eq!(r10_verdict(e, "ok", SHA1, 0, false)["approved_head"], SHA1);
    r11_develop(e, 1, SHA1);
    r11_evidence(e, SHA1, "all");
}

fn violations(e: &Env) -> i64 {
    count(
        e,
        "SELECT count(*) FROM review_transitions WHERE task_id='01-01' AND response->>'unauthorized_head_change'='true'",
    )
}

#[test]
fn p07_r27_1_timed_out_round_still_counts() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for change in [true, false] {
        for legacy in [false, true] {
            let mut e = start_with_github(Some(cfg.clone())).unwrap();
            if legacy && old(&mut e, if change { "SWAP" } else { "SWAPOK" }) {
                restart(&mut e, Some(&cfg));
            } else {
                swap(&e, change);
            }
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, Some(&cfg));
                }
                let flags = violations(&e);
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'"
                    ),
                    1
                );
                let got = remote(&e, &api, &format!("swap-{pass}"), 1, SHA1, 200);
                println!(
                    "P07 R27-1 change={change} legacy={legacy} pass={pass} flags={flags} merge={got:?}"
                );
                assert_eq!(
                    (flags, got),
                    if change {
                        (1, (409, 0))
                    } else {
                        (0, (200, if pass == 0 { 2 } else { 0 }))
                    }
                );
            }
        }
    }
}

fn clear_old_review_cuts(e: &Env) {
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'evidence_cut' WHERE action='assignment.issued'",
        &[],
    );
}

// Place two observations inside a previous release's interval. The
// timestamp (not the late insertion order) locates pre-cursor evidence.
fn prior_turn(e: &Env, begin: &str) {
    clear_old_review_cuts(e);
    for (k, sha) in [("away", SHA2), ("back", SHA1)] {
        let sql = format!(
            "INSERT INTO evidence(repo_id,evidence_id,kind,sha,body,ingested_by,stored_at)
    SELECT 'repo-a',$1,'branch_head',$2,$3,'fixture',({begin})"
        );
        assert_eq!(
            e.db()
                .execute(
                    &sql,
                    &[
                        &k,
                        &sha,
                        &json!({"ref":"refs/heads/p07","sha":sha,"source_ref":k})
                    ]
                )
                .unwrap(),
            1
        );
    }
}

// Recreate main's OLDREF input in a single checkout. Record the old ref's
// departure and return between reissue and submit, including the ingest
// journal. Stage them until approval so the current live gate cannot
// retire the reviewer while we are still constructing the old database.
fn legacy_old_ref(e: &Env) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    let claim = r10_claim("claim-ok", "G1", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    r22_reissue(e, 1, true);

    let mut db = e.db();
    let mut observations = db.transaction().unwrap();
    for (id, sha) in [("away", SHA2), ("back", SHA1)] {
        let body = json!({"repo_id":"repo-a","evidence_id":id,"kind":"branch_head",
            "sha":sha,"ref":"refs/heads/p07","source_ref":id});
        let subject = json!({"evidence_id":id,"kind":"branch_head","sha":sha});
        observations
            .execute(
                "INSERT INTO evidence(repo_id,evidence_id,kind,sha,body,ingested_by)
                 VALUES ('repo-a',$1,'branch_head',$2,$3,'fixture')",
                &[&id, &sha, &body],
            )
            .unwrap();
        observations
            .execute(
                "INSERT INTO history(actor,action,subject)
                 VALUES ('fixture','evidence.ingested',$1)",
                &[&subject],
            )
            .unwrap();
    }
    submit(e, 0, SHA1);
    let mut event = r10_event("yes", "approve", SHA1, 0);
    event["report_id"] = json!("claim-ok");
    event["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", REVIEW, &event).1["approved_head"], SHA1);
    observations.commit().unwrap();
    r11_evidence(e, SHA1, "all");

    // Main had neither cursors nor a branch binding. Let the actual
    // migration reconstruct the binding instead of keeping today's cut.
    clear_old_review_cuts(e);
    legacy_shape(
        e,
        "history",
        "DELETE FROM history WHERE action='review.branch_bound'",
        &[],
    );
}

fn check_old_ref_interval(e: &Env) {
    // Both main's HTTP snapshot and the CI fixture must exercise the same
    // pre-submission window on p07, with the final pin on other.
    assert_eq!(
        count(e, "SELECT count(*) FROM history
                  WHERE action='review.branch_bound' AND actor='coordinator-migration'
                    AND subject->>'branch_ref'='refs/heads/other' AND NOT (subject ? 'evidence_cut')"),
        1
    );
    let rows = e.db().query(
        "SELECT ev.evidence_id, ev.sha FROM evidence ev
         JOIN history h ON h.seq=review_observation_seq(ev.repo_id,ev.seq,true)
         JOIN history dev ON dev.action='assignment.issued'
           AND dev.subject->>'role'='development' AND dev.subject->>'generation'='1'
         JOIN history guard ON guard.action='assignment.issued' AND guard.subject->>'role'='guardrail'
         JOIN review_transitions t ON t.request->>'action'='submit'
         WHERE ev.body->>'ref'='refs/heads/p07' AND ev.evidence_id IN ('away','back')
           AND guard.seq<dev.seq AND dev.seq<h.seq AND ev.stored_at<=t.recorded_at
           AND t.history_cut IS NULL AND t.evidence_cut IS NULL
           AND NOT (guard.subject ? 'evidence_cut')
         ORDER BY h.seq",
        &[],
    ).unwrap();
    let observed: Vec<_> = rows
        .iter()
        .map(|r| (r.get::<_, &str>(0), r.get::<_, &str>(1)))
        .collect();
    assert_eq!(observed, [("away", SHA2), ("back", SHA1)]);
}

#[test]
fn p07_r27_2_preissue_ref_is_not_the_final_pin() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for retired in [true, false] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if retired {
            if !old(&mut e, "OLDREF") {
                legacy_old_ref(&e);
            }
        } else {
            ready_sprint(&e, 4);
            r11_develop(&e, 0, SHA1);
            r22_reissue(&e, 1, true);
            turn(&e);
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            submit(&e, 0, SHA1);
            r10_verdict(&e, "ok", SHA1, 0, false);
            r11_evidence(&e, SHA1, "all");
        }
        for pass in 1..=2 {
            restart(&mut e, Some(&cfg));
            if retired {
                check_old_ref_interval(&e);
            }
            let current = e
                .post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("claim-ok", "G1", 0, SHA1, 1, false),
                )
                .1["counts_for_current_judgment"]
                .clone();
            let repro = r16_queue(&e, "prior-ref", 0, SHA1).0;
            let merged = remote_on(&e, &api, "old-ref-merge", 1, SHA1, 200, "other");
            let decision = judge(&e, &format!("prior-{pass}"), "01-01").1["outcome"].clone();
            println!(
                "P07 R27-2 retired={retired} pass={pass} current={current} repro={repro} merge={merged:?} decision={decision}"
            );
            assert_eq!(current, !retired);
            if retired {
                assert_eq!(merged, (409, 0));
                assert_eq!(repro, 409);
                assert_eq!(decision, "not_accepted");
            } else {
                assert_eq!(repro, if pass == 1 { 202 } else { 200 });
                assert_eq!(merged, (200, if pass == 1 { 2 } else { 0 }));
                assert_eq!(decision, "accepted");
            }
        }
    }
}

#[test]
fn p07_r27_3_handoff_has_a_cut() {
    for mode in ["PRECLOSE", "POSTCLOSE", "POST409"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, mode) {
            paired(&e, mode);
            if mode == "PRECLOSE" {
                prior_turn(
                    &e,
                    "SELECT recorded_at FROM review_transitions WHERE request->>'action'='approve'",
                );
            }
            if mode == "POST409" {
                legacy_shape(
                    &e,
                    "review_transitions",
                    "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
                    &[],
                );
                let req = json!({"merge":true,"branch":"p07","repository":"example/fixture","candidate":{
             "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":7,
             "head_sha":SHA1,"assignment_id":"D1","generation":0}});
                e.db().execute("INSERT INTO github_write_intents VALUES('repo-a','prior-409',7,'judge',$1,$2)",&[&req,&json!({"outcome":"refused","github_status":409})]).unwrap();
            }
        }
        for pass in 1..=2 {
            restart(&mut e, None);
            let next = assign(
                &e,
                "development",
                "D2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"D3","generation":0}),
            );
            let attempts = count(
                &e,
                "SELECT coalesce(sum(issued),0)::bigint FROM task_attempts WHERE task_id='01-02'",
            );
            let changes = count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
            );
            println!(
                "P07 R27-3 mode={mode} pass={pass} departures={changes} next={} attempts={attempts}",
                next.0
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM judgments WHERE judgment_id='prior-accepted' AND outcome='accepted'"
                ),
                1
            );
            if mode == "POSTCLOSE" {
                assert_eq!(
                    (changes, next.0, attempts),
                    (0, if pass == 1 { 201 } else { 200 }, 1)
                );
            } else {
                r17_prerequisite_denied(next);
                assert_eq!((changes, attempts), (1, 0));
            }
        }
    }
}

pub(crate) fn verify_binding(e: &mut Env, sha: &str, mode: &str, returned: bool) {
    for pass in 0..3 {
        if pass > 0 {
            restart(e, None);
        }
        let result = judge(e, &format!("late-binding-{pass}"), "01-01");
        let outcome = &result.1["outcome"];
        println!("P07 R27-4 mode={mode} pass={pass} verdict={outcome}");
        assert_eq!(result.0, 201, "{result:?}");
        assert_eq!(outcome, if returned { "accepted" } else { "not_accepted" });
        assert_eq!(violations(e), 0);
        if !returned && mode != "push" && mode != "recovery" {
            let got = assign(
                e,
                "development",
                "D2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"D1","generation":1}),
            );
            r17_prerequisite_denied(got);
        }
    }
    if !returned {
        r19_branch(e, "confirmed", sha);
        let got = judge(e, "confirmed-accept", "01-01");
        assert_eq!(got.1["outcome"], "accepted", "{got:?}");
        assert_eq!(violations(e), 0);
    }
}

#[test]
fn p07_r27_4_recheck_latest_prior_observation() {
    for (mode, legacy, returned) in [
        ("live", false, false),
        ("STALE", true, false),
        ("live-back", false, true),
        ("STALERETURN", true, true),
    ] {
        let Some(mut e) = start() else { return };
        if legacy && old(&mut e, mode) {
            restart(&mut e, None);
        } else {
            stale(&e, returned);
        }
        verify_binding(&mut e, SHA1, mode, returned);
    }
    for mode in ["deferred-late", "deferred-late-recovery"] {
        push_sequence(PushCase::Shared(mode));
    }
}

#[test]
fn p07_r27_5_retired_before_the_external_verdict() {
    for hold in [false, true] {
        let Some(mut e) = start() else { return };
        r18_plan(&e, false);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        let mut report = r10_claim("obsolete", "G1", 0, SHA1, 1, !hold);
        if hold {
            report["body"]["verdict"] = json!("needs_confirmation");
        }
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &report).1["disposition"],
            "current"
        );
        r11_develop(&e, 1, SHA2);
        r11_develop(&e, 2, SHA1);
        assert_eq!(
            e.post("gr-a", "/v0/agent/reports", &report).1["counts_for_current_judgment"],
            false
        );
        full_evidence(&e, SHA1, "all");
        r18_review(&e, "outside", SHA1, "approved", false);
        let accepted = judge(&e, "external", "01-01");
        assert_eq!(accepted.1["outcome"], "accepted", "{accepted:?}");
        for pass in 1..=2 {
            restart(&mut e, None);
            let got = assign(
                &e,
                "development",
                "D2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"D1","generation":2}),
            );
            println!("P07 R27-5 hold={hold} pass={pass} next={}", got.0);
            assert_eq!(got.0, if pass == 1 { 201 } else { 200 }, "{got:?}");
        }
    }
}

#[test]
fn p07_r27_6_retired_generation_can_yield_to_fresh_review() {
    for mode in ["live", "PRESUB", "during", "both"] {
        let Some(mut e) = start() else { return };
        if mode == "PRESUB" && old(&mut e, mode) {
            restart(&mut e, None);
        } else {
            pre_submit(&e);
        }
        if mode == "both" {
            turn_after(&e);
        }
        if mode == "during" {
            // A second branch change in the active review cannot be
            // mistaken for the earlier pre-submission retirement.
            r11_develop(&e, 2, SHA2);
            r11_develop(&e, 3, SHA1);
        }
        assert_eq!(r19_guard(&e, 1, SHA1).0, 409);
        let invalidate = e.post(
            "assigner",
            REVIEW,
            &r10_event("invalidate", "invalidate", SHA1, 0),
        );
        assert_eq!(invalidate.0, 201, "{invalidate:?}");
        restart(&mut e, None);
        let issue = assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
        assert_eq!(issue.0, 201, "{issue:?}");
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("new", "reassign", SHA1, 1))
                .0,
            201
        );
        let yes = r10_verdict(&e, "fresh", SHA1, 1, false);
        let changed = matches!(mode, "during" | "both");
        println!(
            "P07 R27-6 mode={mode} approved={} violation={}",
            yes["approved_head"] == SHA1,
            yes["unauthorized_head_change"]
        );
        assert_eq!(yes["unauthorized_head_change"], changed);
        assert_eq!(yes["approved_head"] == SHA1, !changed);
        restart(&mut e, None);
        assert_eq!(
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("early", "G1", 0, SHA1, 1, false)
            )
            .1["counts_for_current_judgment"],
            false
        );
        let verdict = judge(&e, "new-approval", "01-01");
        assert_eq!(
            verdict.1["outcome"],
            if changed { "not_accepted" } else { "accepted" },
            "{verdict:?}"
        );
    }
}

fn turn_after(e: &Env) {
    r19_branch(e, "after-away", SHA2);
    r19_branch(e, "after-back", SHA1);
}

#[test]
fn p07_r27_7_violation_does_not_mask_terminal_rejection() {
    let Some(mut e) = start() else { return };
    if !old(&mut e, "RETIREDSTOP") {
        stopped(&e, false);
        prior_turn(
            &e,
            "SELECT recorded_at FROM review_transitions WHERE request->>'action'='submit' ORDER BY seq LIMIT 1",
        );
    }
    for _ in 0..2 {
        restart(&mut e, None);
    }
    let flags = violations(&e);
    assert_eq!(flags, 1);
    let count_stop = |e: &Env| {
        count(
            e,
            "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE report->'evidence' ? 'review-transition:stop'",
        )
    };
    assert_eq!(count_stop(&e), 1);
    let observed = |outcome: &str, n: i32| {
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-r16-3',$1,'[]',$2)",&[&n,&outcome]).unwrap();
    };
    observed("unknown", 2);
    assert_eq!(r16_next(&e, true, false).0, 409);
    observed("accepted", 3);
    let next = r16_next(&e, true, false);
    println!("P07 R27-7 flags={flags} unresolved=409 next={}", next.0);
    assert_eq!(next.0, 201, "{next:?}");
    restart(&mut e, None);
    assert_eq!(r16_next(&e, true, false).0, 200);
    assert_eq!(count_stop(&e), 1);
    assert_eq!(
        count(
            &e,
            "SELECT count(*) FROM history WHERE action='guardrail.handoff'"
        ),
        1
    );
}

#[test]
fn p07_r27_8_restore_cap_change_once() {
    let Some(mut e) = start() else { return };
    if !old(&mut e, "CAPCHANGE") {
        review_four_rounds(&e, true, 0);
        r11_develop(&e, 4, SHA1);
        let request = r10_event("cap-change", "head_changed", SHA1, 4);
        // In the old schema the fifth assignment was issued but the
        // transition itself was blocked. No fifth review was started.
        e.db().execute("INSERT INTO review_transitions(repo_id,sprint_id,task_id,event_id,principal,request,response)
       VALUES ('repo-a','POC-01','01-01','cap-change','assigner',$1,$2)",&[&request,&json!({"outcome":"blocked","phase":"Blocked","replacement_candidate":false,"pull_request":7,"developer_push_allowed":false,"approved_head":null,"unauthorized_head_change":true})]).unwrap();
    }
    let receipt = |e: &Env| {
        e.db()
            .query_one(
                "SELECT response FROM review_transitions WHERE event_id='cap-change'",
                &[],
            )
            .unwrap()
            .get::<_, Value>(0)
    };
    let original = receipt(&e);
    assert_eq!(original["outcome"], "blocked");
    for pass in 1..=2 {
        restart(&mut e, None);
        let events=e.db().query("SELECT assignment_id,generation,report FROM events JOIN outbox USING(sprint_id,sprint_seq)
     WHERE scope_role='coordinator' AND report->'evidence' ? 'review-transition:cap-change'",&[]).unwrap();
        let links = count(
            &e,
            "SELECT count(*) FROM history WHERE action='review.stop_restored'",
        );
        let rounds = count(
            &e,
            "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('submit','replace','head_changed','reassign') AND response->>'outcome'='recorded'",
        );
        println!(
            "P07 R27-8 pass={pass} links={links} events={} rounds={rounds}",
            events.len()
        );
        assert_eq!((links, events.len(), rounds), (1, 1, 4));
        let event = &events[0];
        assert_eq!(event.get::<_, &str>(0), "G1");
        assert_eq!(event.get::<_, i64>(1), 3);
        let report = event.get::<_, Value>(2);
        let evidence = report["evidence"].as_array().unwrap();
        assert!(evidence.contains(&json!(format!("head:{R16_LAST}"))));
        assert!(evidence.contains(&json!(format!("changed-head:{SHA1}"))));
        assert_eq!(receipt(&e), original);
    }
}
