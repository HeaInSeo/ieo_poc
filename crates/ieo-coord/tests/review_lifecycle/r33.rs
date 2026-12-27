//! R33. Each pair varies a single ordering or upgrade boundary. The
//! dedicated run clones DBs created using main's HTTP endpoints. CI
//! substitutes the pre-upgrade row shapes in its disposable DBs.
use super::*;

fn return_review(e: &Env) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    full_evidence(e, SHA1, "outside");
    r18_review(e, "external", SHA1, "approved", false);
    let j = judge(e, "outside", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
    for (role, id, old) in [("development", "D3", "D1"), ("guardrail", "G3", "G1")] {
        let r = assign(
            e,
            role,
            id,
            0,
            "01-03",
            SHA3,
            json!({"assignment_id":old,"generation":0}),
        );
        assert_eq!(r.0, 201, "{r:?}");
    }
    assert_eq!(count(e, "SELECT count(*) FROM review_transitions"), 0);
    let back=e.post("assigner","/v0/coordinator/assignments",&json!({"repo_id":"repo-a","role":"development","assignment_id":"D4","generation":0,"sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,"branch_ref":"refs/heads/p07","expected_current":{"assignment_id":"D3","generation":0}}));
    assert_eq!(back.0, 201, "{back:?}");
    let g = assign(
        e,
        "guardrail",
        "G4",
        0,
        "01-01",
        SHA1,
        json!({"assignment_id":"G3","generation":0}),
    );
    assert_eq!(g.0, 201, "{g:?}");
    let mut sub = r10_event("back-pr", "submit", SHA1, 0);
    sub["assignment_id"] = json!("G4");
    assert_eq!(e.post("assigner", REVIEW, &sub).0, 201);
    let claim = r10_claim("claim-ok", "G4", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut vote = r10_event("ok", "approve", SHA1, 0);
    vote["assignment_id"] = json!("G4");
    vote["report_revision"] = json!(1);
    vote["report_id"] = json!("claim-ok");
    let approved = e.post("assigner", REVIEW, &vote);
    assert_eq!(approved.1["approved_head"], SHA1, "{approved:?}");
    r11_evidence(e, SHA1, "all");
}
fn prepared_reject(e: &Env) -> Value {
    let mut reject = r10_event("reject", "reject", SHA1, 0);
    assert_eq!(
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("no", "G1", 0, SHA1, 1, true)
        )
        .0,
        202
    );
    reject["report_id"] = json!("no");
    reject["report_revision"] = json!(1);
    reject
}
fn early_report(e: &Env, away: bool) {
    let claim = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("early", "G1", 1, SHA2, 1, false),
    );
    assert_eq!(claim.0, 202, "{claim:?}");
    r11_develop(e, 1, SHA2);
    if away {
        r11_develop(e, 2, SHA3);
        r11_develop(e, 3, SHA2);
    }
}
fn expire(e: &Env) {
    legacy_shape(
        e,
        "assignments",
        "UPDATE assignments SET issued_at=issued_at-interval '61 minutes'",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=at-interval '61 minutes'",
        &[],
    );
    age_all_reviews(e);
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0))
            .1["replacement_candidate"],
        true
    );
}
fn approve_swap(e: &Env) {
    let queued=e.post("gr-a","/v0/agent/repro-requests",&json!({"request_id":"waiting-swap","repo_id":"repo-a","assignment_id":"G2","generation":0,"target_sha":SHA1,"bundle_digest":"a".repeat(64),"command":["fixture"],"expected":"fixture"}));
    assert_eq!(queued.0, 202, "{queued:?}");
    let claim = r10_claim("swap", "G2", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut evt = r10_event("swap-ok", "approve", SHA1, 0);
    evt["assignment_id"] = json!("G2");
    evt["report_id"] = json!("swap");
    evt["report_revision"] = json!(1);
    let vote = e.post("assigner", REVIEW, &evt);
    assert_eq!(vote.1["approved_head"], SHA1, "{vote:?}");
    r11_evidence(e, SHA1, "all");
}

fn replay(e: &Env, claim: Value) -> Value {
    let r = e.post("gr-a", "/v0/agent/reports", &claim);
    assert!(matches!(r.0, 200 | 202), "{r:?}");
    r.1
}

#[test]
fn p07_r33_1_handoff_before_first_submission() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for legacy in [true, false] {
        let mut e = start().unwrap();
        if !legacy || !old(&mut e, "PREHAND") {
            return_review(&e);
            e.reopen_github_server(cfg.clone());
            turn(&e);
            if legacy {
                if changes(&e) > 0 {
                    omit_departure(&e);
                }
                no_old_cursors(&e);
            }
        }
        for pass in 0..=2 {
            if pass == 0 && legacy {
                continue;
            }
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            let now=replay(&e,r10_claim("claim-ok","G4",0,SHA1,1,false))["counts_for_current_judgment"].clone();
            let vote = judge(&e, &format!("again-{pass}"), "01-01").1["outcome"].clone();
            let repro=e.post("gr-a","/v0/agent/repro-requests",&json!({"request_id":"queued-back","repo_id":"repo-a","assignment_id":"G4","generation":0,"target_sha":SHA1,"bundle_digest":"a".repeat(64),"command":["fixture"],"expected":"fixture"})).0;
            let merge = observe_merge(&e, &api, SHA1, 200, "p07", || {
                e.post_k("judge","/v0/coordinator/github/merge","fresh-merge",&json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":SHA1,"pull_request":7,"assignment_id":"D4","generation":0}))
            });
            let (n, v, cut) = (changes(&e), flags(&e), first_cut(&e));
            println!(
                "P07 R33-1 legacy={legacy} pass={pass} cut={cut} changes={n} violations={v} current={now} verdict={vote} repro={repro} merge={merge:?}"
            );
            assert_eq!(
                (n, v, cut, now, vote, repro, merge),
                (1, 1, 0, json!(false), json!("not_accepted"), 409, (409, 0))
            );
            assert_eq!(count(&e, "SELECT count(*) FROM github_write_intents"), 0);
        }
    }
}

fn direct_binding(e: &Env, wait: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    r22_reissue(e, 1, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    r22_reissue(e, 2, true);
    turn(e);
    assert_eq!(r10_verdict(e, "ok", SHA1, 0, false)["approved_head"], SHA1);
    no_old_cursors(e);
    legacy_shape(
        e,
        "assignments",
        "UPDATE assignments SET issued_at=(SELECT recorded_at-interval '1 millisecond' FROM review_transitions WHERE request->>'action'='submit') WHERE assignment_id='D1' AND generation=2",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=(SELECT issued_at FROM assignments WHERE assignment_id='D1' AND generation=2) WHERE action='assignment.issued' AND subject->>'assignment_id'='D1' AND subject->>'generation'='2'",
        &[],
    );
    if wait {
        legacy_shape(
            e,
            "history",
            "UPDATE history SET seq=nextval(pg_get_serial_sequence('history','seq')) WHERE action='assignment.issued' AND subject->>'assignment_id'='D1' AND subject->>'generation'='2'",
            &[],
        );
    }
    r11_evidence(e, SHA1, "all");
}

#[test]
fn p07_r33_2_direct_submit_overlaps_first_binding() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, wait) in [("DIRAFTER", false), ("DIRWAIT", true)] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            direct_binding(&e, wait);
        }
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            let order=e.db().query_one("SELECT count(*),count(*) FILTER(WHERE h.seq>review_observation_seq(ev.repo_id,ev.seq,true)) FROM history h CROSS JOIN review_transitions t CROSS JOIN evidence ev
             WHERE h.action='assignment.issued' AND h.subject->>'assignment_id'='D1' AND h.subject->>'generation'='2' AND t.request->>'action'='submit'
             AND h.at<t.recorded_at AND ev.stored_at>t.recorded_at AND ev.evidence_id IN ('away','back')",&[]).unwrap();
            assert_eq!(
                (order.get::<_, i64>(0), order.get::<_, i64>(1)),
                (2, if wait { 2 } else { 0 })
            );
            let now=replay(&e,r10_claim("claim-ok","G1",0,SHA1,1,false))["counts_for_current_judgment"].clone();
            let outcome = judge(&e, &format!("again-{pass}"), "01-01").1["outcome"].clone();
            let (n, v) = (changes(&e), flags(&e));
            println!(
                "P07 R33-2 tag={tag} pass={pass} changes={n} violations={v} current={now} verdict={outcome}"
            );
            if wait {
                let repro = r16_queue(&e, "queued-bind", 0, SHA1).0;
                let merge = remote_on(&e, &api, "bound", 2, SHA1, 200, "other");
                let intents = count(&e, "SELECT count(*) FROM github_write_intents");
                println!(
                    "P07 R33-2 tag={tag} pass={pass} repro={repro} merge={merge:?} intents={intents}"
                );
                assert_eq!(
                    (n, v, now, outcome, repro, merge, intents),
                    (1, 1, json!(false), json!("not_accepted"), 409, (409, 0), 0)
                );
            } else {
                assert_eq!((n, v, now, outcome), (0, 0, json!(true), json!("accepted")));
            }
        }
    }
}

fn waiting_correction(e: &Env, away: bool) {
    r10_start(e, 4);
    let r = prepared_reject(e);
    assert_eq!(e.post("assigner", REVIEW, &r).1["phase"], "Correction");
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
    early_report(e, away);
    if away {
        legacy_shape(
            e,
            "history",
            "DELETE FROM history WHERE action='review.guardrail_retired' AND subject->>'generation'='1'",
            &[],
        );
    }
    no_old_cursors(e);
    legacy_shape(
        e,
        "assignments",
        "UPDATE assignments SET issued_at=(SELECT recorded_at-interval '1 microsecond' FROM review_transitions WHERE event_id='reject') WHERE assignment_id='G1' AND generation=1",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=(SELECT issued_at FROM assignments WHERE assignment_id='G1' AND generation=1) WHERE action='assignment.issued' AND subject->>'assignment_id'='G1' AND subject->>'generation'='1'",
        &[],
    );
}

#[test]
fn p07_r33_3_waiting_correction_after_recorded_rejection() {
    for (tag, away) in [("REJKEEP", false), ("REJWAIT", true)] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            waiting_correction(&e, away);
        }
        for pass in 0..2 {
            restart(&mut e, None);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM assignments a JOIN review_transitions t ON t.event_id='reject' WHERE a.assignment_id='G1' AND a.generation=1 AND a.issued_at<t.recorded_at AND t.response->>'outcome'='recorded' AND a.issued_at>(SELECT recorded_at FROM review_transitions WHERE request->>'action'='submit' ORDER BY seq LIMIT 1)"
                ),
                1
            );
            let n = count(
                &e,
                "SELECT count(*) FROM history WHERE action='review.guardrail_retired' AND subject->>'assignment_id'='G1' AND subject->>'generation'='1'",
            );
            let v = flags(&e);
            let now=replay(&e,r10_claim("early","G1",1,SHA2,1,false))["counts_for_current_judgment"].clone();
            println!("P07 R33-3 tag={tag} pass={pass} retired={n} violations={v} current={now}");
            if away {
                let sub = e.post("assigner", REVIEW, &r10_event("retry-b", "submit", SHA2, 1));
                let mut stale = r10_event("stale", "approve", SHA2, 1);
                stale["report_id"] = json!("early");
                stale["report_revision"] = json!(1);
                let approved = e.post("assigner", REVIEW, &stale);
                println!(
                    "P07 R33-3 tag={tag} pass={pass} submit={} stale_approved={}",
                    sub.0,
                    approved.1["approved_head"] == SHA2
                );
                assert_eq!(
                    (n, v, now, sub.0, approved.1["approved_head"] == SHA2),
                    (1, 0, json!(false), 409, false)
                );
            } else {
                assert_eq!((n, v), (0, 0));
            }
        }
        if away {
            assert_eq!(r19_guard(&e, 2, SHA2).0, 201);
            submit(&e, 2, SHA2);
            assert_eq!(
                r10_verdict(&e, "fresh", SHA2, 2, false)["approved_head"],
                SHA2
            );
        } else {
            assert_eq!(
                replay(&e, r10_claim("early", "G1", 1, SHA2, 2, false))["disposition"],
                "current"
            );
            submit(&e, 1, SHA2);
            let mut act = r10_event("old", "approve", SHA2, 1);
            act["report_id"] = json!("early");
            act["report_revision"] = json!(1);
            assert_eq!(e.post("assigner", REVIEW, &act).0, 409);
            act["event_id"] = json!("new");
            act["report_revision"] = json!(2);
            let ok = e.post("assigner", REVIEW, &act);
            assert_eq!(ok.1["approved_head"], SHA2, "{ok:?}");
        }
    }
}
fn replacement_order(e: &Env, after: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    expire(e);
    assert_eq!(
        assign(e, "guardrail", "G2", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    approve_swap(e);
    turn(e);
    omit_departure(e);
    no_old_cursors(e);
    legacy_shape(
        e,
        "evidence",
        "UPDATE evidence SET stored_at=(SELECT recorded_at-interval '1 microsecond' FROM review_transitions WHERE request->>'action'='replace') WHERE evidence_id='away'",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=(SELECT stored_at FROM evidence WHERE evidence_id='away') WHERE action='evidence.ingested' AND subject->>'evidence_id'='away'",
        &[],
    );
    if !after {
        legacy_shape(
            e,
            "history",
            "UPDATE history SET seq=nextval(pg_get_serial_sequence('history','seq')) WHERE action='assignment.issued' AND subject->>'assignment_id'='G2'",
            &[],
        );
    }
}
#[test]
fn p07_r33_4_timeout_replacement_owns_its_interval() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, after) in [("SWAPBEFORE", false), ("SWAPAFTER", true)] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            replacement_order(&e, after);
        }
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            let row=e.db().query_one("SELECT review_observation_seq(ev.repo_id,ev.seq,true)>h.seq FROM history h CROSS JOIN review_transitions t CROSS JOIN evidence ev
              WHERE h.action='assignment.issued' AND h.subject->>'assignment_id'='G2' AND t.request->>'action'='replace'
              AND ev.stored_at<t.recorded_at AND ev.evidence_id='away'",&[]).unwrap();
            assert_eq!(row.get::<_, bool>(0), after);
            let now=replay(&e,r10_claim("swap","G2",0,SHA1,1,false))["counts_for_current_judgment"].clone();
            let merge = remote(&e, &api, "replacement", 0, SHA1, 200);
            let v = flags(&e);
            println!(
                "P07 R33-4 tag={tag} pass={pass} current={now} violations={v} merge={merge:?}"
            );
            assert_eq!((v, merge), (1, (409, 0)));
            if after {
                let late =
                    replay(&e, r10_claim("later", "G2", 0, SHA1, 1, false))["disposition"].clone();
                let new = queue_swap(&e, "new-swap", SHA1).0;
                println!("P07 R33-4 tag={tag} pass={pass} late={late} queue={new}");
                assert_eq!(
                    (now, late, new),
                    (json!(false), json!("preserved_late"), 409)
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
                    queue_swap(&e, "waiting-swap", SHA1).1["state"],
                    "rejected_stale_generation"
                );
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM repro_requests WHERE run_key IS NOT NULL"
                    ),
                    0
                );
            } else {
                assert_eq!(now, true);
            }
        }
    }
}
fn two_pushes(e: &Env, key: &str) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    assert_eq!(r16_queue(e, "waiting-a", 0, SHA1).0, 202);
    assert_eq!(r10_verdict(e, "no", SHA1, 0, true)["phase"], "Correction");
    no_old_cursors(e);
    for (id, sha) in [("legacy-push", SHA2), (key, SHA3)] {
        let intent = json!({"repository":"example/fixture","branch":"p07","merge":false,"candidate":{
                "assignment_id":"D1","generation":0,"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":sha}});
        let result = json!({"outcome":"pushed","head_sha":sha});
        e.db()
            .execute(
                "INSERT INTO github_write_intents VALUES ('repo-a',$1,7,'dev-a',$2,$3)",
                &[&id, &intent, &result],
            )
            .unwrap();
    }
}
#[test]
fn p07_r33_5_two_correction_pushes_without_last_sha() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, key) in [("PUSHZA", "a-push"), ("PUSHAZ", "z-push")] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            two_pushes(&e, key);
        }
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            let a: String = e
                .db()
                .query_one(
                    "SELECT target_sha FROM assignments WHERE assignment_id='D1'",
                    &[],
                )
                .unwrap()
                .get(0);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(DISTINCT result->>'head_sha') FROM github_write_intents WHERE result->>'outcome'='pushed'"
                ),
                2
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM history WHERE action='review.remote_head' AND subject->>'source'='legacy_push' AND subject->'head_sha'='null'::jsonb"
                ),
                1
            );
            let now=replay(&e,r10_claim("claim-no","G1",0,&a,1,true))["counts_for_current_judgment"].clone();
            let new = r16_queue(&e, "new-fix-request", 0, &a).0;
            let late = replay(&e, r10_claim("late", "G1", 0, &a, 1, true))["disposition"].clone();
            let (n, v) = (changes(&e), flags(&e));
            let merge = remote(&e, &api, "old-merge", 0, &a, 200);
            let verdict = judge(&e, &format!("again-{pass}"), "01-01").1["outcome"].clone();
            println!(
                "P07 R33-5 tag={tag} pass={pass} current={now} late={late} queue={new} changes={n} violations={v} merge={merge:?} verdict={verdict}"
            );
            assert_eq!(
                (n, v, now, late, new, merge, verdict),
                (
                    1,
                    0,
                    json!(false),
                    json!("preserved_late"),
                    409,
                    (409, 0),
                    json!("not_accepted")
                )
            );
            r16_no_runs(&e, "waiting-a", 0, &a);
        }
    }
}
#[test]
fn p07_r33_6_invalidate_after_proposal_upgrade() {
    proposal_stop(false);
}
fn proposal_stop(changed: bool) {
    proposal_cases(changed, false);
}
fn proposal_cases(changed: bool, revoked: bool) {
    proposal_sequence(changed, revoked, None);
}

fn proposal_sequence(changed: bool, revoked: bool, repeat: Option<bool>) {
    let case = if let Some(reboot) = repeat {
        if reboot {
            "R38-3 reboot=true"
        } else {
            "R38-3 reboot=false"
        }
    } else if revoked {
        "R37-4"
    } else if changed {
        "R34-6"
    } else {
        "R33-6"
    };
    // R32-4 exercises the inverse order (invalidation before upgrade).
    for mode in [
        "active",
        "missing",
        "unknown",
        "accepted",
        "closed",
        "not_accepted",
    ] {
        let Some(mut e) = start() else { return };
        let end = mode != "active";
        let tag = match (revoked, end) {
            (true, true) => "PREVEND",
            (true, false) => "PREVRUN",
            (false, true) => "PREEND",
            (false, false) => "PRERUN",
        };
        if !old(&mut e, tag) {
            if revoked {
                cap_proposal(&e, end, r17_open_fourth(&e, two_task_review(&e, 6), 4));
            } else {
                cap(&e, end);
            }
            legacy_shape(
                &e,
                "review_transitions",
                "DELETE FROM review_transitions WHERE event_id='proposal'",
                &[],
            );
            no_old_cursors(&e);
        }
        if !matches!(mode, "active" | "closed") {
            unclaimed(&e, "G1", 4, SHA1, mode);
        }
        restart(&mut e, None);
        let event = if revoked {
            r11_develop(&e, 5, SHA3);
            r10_event("proposal", "invalidate", SHA3, 3)
        } else if changed {
            r10_event("proposal", "head_changed", SHA1, 4)
        } else {
            r10_event("proposal", "invalidate", SHA1, 3)
        };
        let original = e.post("assigner", REVIEW, &event);
        assert_eq!(original.0, 201, "{original:?}");
        assert!(original.1["decision_event_id"].is_string(), "{original:?}");
        if revoked {
            assert_eq!(
                original.1["revoked_assignment"]["generation"], 4,
                "{original:?}"
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM assignment_heads WHERE role='guardrail'"
                ),
                0
            );
            restart(&mut e, None);
        }
        let repeated = repeat.map(|reboot| {
            r11_develop(&e, 6, SHA2);
            let again = r10_event("invalidate-again", "invalidate", SHA2, 3);
            let got = e.post("assigner", REVIEW, &again);
            assert_eq!(got.0, 201, "{got:?}");
            assert_eq!(got.1["outcome"], "recorded");
            assert_eq!(got.1["phase"], "Blocked");
            assert!(got.1.get("decision_event_id").is_none());
            if reboot {
                restart(&mut e, None);
            }
            (again, got.1)
        });
        let allow = matches!(mode, "closed" | "not_accepted");
        for pass in 0..2 {
            if pass > 0 {
                restart(&mut e, None);
            }
            if changed {
                let identities = count(
                    &e,
                    "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:proposal' AND report->'evidence' ? ('head:'||repeat('5',40)) AND report->'evidence' ? ('changed-head:'||repeat('1',40))",
                );
                println!("P07 R34-6 mode={mode} pass={pass} actual_decision={identities}");
                assert_eq!(identities, 1);
                assert_eq!(original.1["outcome"], "blocked");
            }
            stopped_once(&e);
            assert_eq!(
                e.post("assigner", REVIEW, &event),
                (200, original.1.clone())
            );
            if let Some((again, body)) = &repeated {
                assert_eq!(e.post("assigner", REVIEW, again), (200, body.clone()));
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM assignment_heads WHERE role='guardrail' AND assignment_id='G1'"
                    ),
                    0
                );
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM review_transitions WHERE response ? 'decision_event_id'"
                    ),
                    1
                );
            }
            let fifth = e.post("assigner", REVIEW, &r10_event("extra", "submit", SHA1, 4));
            assert!(
                fifth.0 == 409 || fifth.1["outcome"] == "blocked",
                "{fifth:?}"
            );
            let next = assign(
                &e,
                "guardrail",
                "G2",
                0,
                "01-02",
                SHA2,
                if revoked {
                    json!(null)
                } else {
                    json!({"assignment_id":"G1","generation":4})
                },
            );
            let pins = handoffs(&e);
            let linked = count(
                &e,
                "SELECT count(*) FROM history WHERE action='guardrail.handoff' AND subject->>'seq'='8' AND subject->>'assignment_id'='G2'",
            );
            if repeat.is_some() {
                assert_eq!(count(&e,"SELECT count(*) FROM history h JOIN role_checkpoints c ON h.subject->>'checkpoint_sha256'=c.checkpoint_sha256
                 WHERE h.action='guardrail.handoff' AND h.subject->>'assignment_id'='G2' AND c.repo_id='repo-a' AND c.role='guardrail' AND c.seq=8
                 AND c.assignment_id='G1' AND c.generation=3"),linked);
            }
            println!(
                "P07 {case} mode={mode} pass={pass} rounds=4 decision=1 replay=200 fifth={} next={} pins={pins} linked={linked}",
                fifth.0, next.0
            );
            assert_eq!(
                (next.0, pins, linked),
                (expected(pass, allow), i64::from(allow), i64::from(allow)),
                "{next:?}"
            );
            issued_once(&e, allow);
            stopped_once(&e);
        }
    }
}

#[path = "r34.rs"]
mod r34;
