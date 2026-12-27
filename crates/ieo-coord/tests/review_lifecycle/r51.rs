//! R50. Histories which add a return, an earlier ref or a late revision.
use super::*;

#[test]
fn p07_r51_1_keep_objection_across_return_and_second_move() {
    let (cfg, _dir, _api) = checks();
    for again in [true, false] {
        for legacy in [false, true] {
            let Some(mut e) = start_with_github(Some(cfg.clone())) else {
                return;
            };
            let a = initial(&e, false);
            opinion(&e, "after", "q", "changes_requested");
            opinion(&e, "clear", "q", "dismissed");
            let step = |id, task, sha, prev: &str| {
                let r = assign(
                    &e,
                    "guardrail",
                    id,
                    0,
                    task,
                    sha,
                    json!({"assignment_id":prev,"generation":0}),
                );
                assert_eq!(r.0, 201, "{r:?}");
            };
            step("G4", "01-01", SHA1, "G3");
            if again {
                step("G6", "01-03", SHA3, "G4");
            }
            if legacy {
                legacy_shape(
                    &e,
                    "history",
                    "UPDATE history SET subject=subject-'review_cut' WHERE action='assignment.issued' AND subject->>'role'='guardrail'",
                    &[],
                );
            }
            let mut held = vec![];
            for boot in 0..2 {
                if boot > 0 {
                    restart(&mut e, Some(&cfg));
                }
                let id = if boot == 0 { "J2" } else { "J2-restart" };
                let b = judge(&e, id, "01-01");
                let next = r13_next(&e, false);
                let n = completed(&e);
                println!(
                    "P07 R51-1 again={again} legacy={legacy} boot={boot} outcome={} completed={n:?} next={}",
                    b.1["outcome"], next.0
                );
                assert_eq!(
                    (b.0, b.1["outcome"].clone(), n, next.0),
                    (201, json!("not_accepted"), (1, 1), 409)
                );
                r17_prerequisite_denied(next);
                issued_once(&e, false);
                held.push((id, b.1));
            }
            opinion(&e, "fresh", "z", "approved");
            r17_prerequisite_denied(r13_next(&e, false));
            let c = judge(&e, "J3", "01-01");
            assert_eq!(c.1["outcome"], "accepted", "{c:?}");
            let used = c.1["facts"]["inputs"].as_array().unwrap();
            assert!(
                used.contains(&json!("evidence:fresh")) && !used.contains(&json!("evidence:yes"))
            );
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, Some(&cfg));
                }
                prior(&e, "J1", &a);
                for (id, b) in &held {
                    prior(&e, id, b);
                }
                prior(&e, "J3", &c.1);
                let r = r13_next(&e, false);
                println!(
                    "P07 R51-1 fresh again={again} legacy={legacy} pass={pass} next={}",
                    r.0
                );
                assert_eq!(r.0, expected(pass, true), "{r:?}");
                issued_once(&e, true);
                assert_eq!(completed(&e), (2, 2));
            }
        }
    }
}

#[test]
fn p07_r51_2_preissue_pr_head_beats_unrelated_old_ref() {
    if base_config().is_none() {
        return;
    }
    live_push_case(
        "PRPASTBEFORE",
        false,
        |_, _| {},
        |e, a| {
            for boot in 0..3 {
                if boot > 0 {
                    restart(e, None);
                }
                let sub = e.post("assigner", REVIEW, &r10_event("first", "submit", a, 0));
                println!(
                    "P07 R51-2 preissue boot={boot} submit={} retired={} flags={}",
                    sub.0,
                    retired(e),
                    flags(e)
                );
                assert_eq!((sub.0, retired(e), flags(e)), (expected(boot, true), 0, 0));
            }
        },
    );
}

#[test]
fn p07_r51_2_watch_pr_ref_and_existing_scope_before_submit() {
    if base_config().is_none() {
        return;
    }
    for mode in ["returned", "same", "old"] {
        for boots in [0, 2] {
            live_push_case(
                "PRPAST",
                true,
                |e, a| {
                    if mode == "returned" {
                        r19_branch(e, "away", SHA3);
                    }
                    r19_branch(e, "back", a);
                    if mode == "old" {
                        for (id, sha) in [("old-away", SHA3), ("old-back", a)] {
                            assert_eq!(
                                evidence(
                                    e,
                                    id,
                                    "branch_head",
                                    json!({"sha":sha,"ref":"refs/heads/other","source_ref":id})
                                )
                                .0,
                                201
                            );
                        }
                    }
                },
                |e, a| {
                    let initial = retired(e);
                    for _ in 0..boots {
                        restart(e, None);
                    }
                    for pass in 0..2 {
                        if pass > 0 {
                            restart(e, None);
                        }
                        let valid=replay(e,r10_claim("early","G1",0,a,1,false))["counts_for_current_judgment"].clone();
                        let q = r16_queue(e, &format!("pre-send-{pass}"), 0, a).0;
                        let sub = e
                            .post("assigner", REVIEW, &r10_event("first", "submit", a, 0))
                            .0;
                        let (r, v) = (retired(e), flags(e));
                        println!(
                            "P07 R51-2 mode={mode} boots={boots} pass={pass} initial={initial} retired={r} violations={v} valid={valid} queue={q} submit={sub}"
                        );
                        assert_eq!(
                            (initial, r, v, valid, q, sub),
                            if mode == "same" {
                                (0, 0, 0, json!(true), 202, if pass == 0 { 201 } else { 200 })
                            } else {
                                (1, 1, 0, json!(false), 409, 409)
                            }
                        );
                    }
                },
            );
        }
    }
}

#[test]
fn p07_r51_2_watch_pr_ref_through_review_and_restore() {
    if base_config().is_none() {
        return;
    }
    for restore in [false, true] {
        live_push_case(
            "PRPAST",
            true,
            |_, _| {},
            |e, a| {
                submit(e, 0, a);
                r19_branch(e, "after-start", SHA3);
                r19_branch(e, "back", a);
                if restore {
                    if flags(e) > 0 {
                        legacy_shape(
                            e,
                            "review_transitions",
                            "DELETE FROM review_transitions WHERE task_id='01-01' AND request->>'action'='development_changed'",
                            &[],
                        );
                    }
                    restart(e, None);
                }
                let mut ok = r10_event("yes", "approve", a, 0);
                ok["report_id"] = json!("early");
                ok["report_revision"] = json!(1);
                let vote = e.post("assigner", REVIEW, &ok);
                r11_evidence(e, a, "checks");
                for pass in 0..3 {
                    if pass > 0 {
                        restart(e, None);
                    }
                    let valid=replay(e,r10_claim("early","G1",0,a,1,false))["counts_for_current_judgment"].clone();
                    let j = judge(e, &format!("after-{pass}"), "01-01");
                    let v = flags(e);
                    println!(
                        "P07 R51-2 after restore={restore} pass={pass} flags={v} valid={valid} outcome={}",
                        j.1["outcome"]
                    );
                    assert_eq!(
                        (
                            v,
                            valid,
                            vote.1["approved_head"] == a,
                            j.1["outcome"].clone()
                        ),
                        (1, json!(false), false, json!("not_accepted"))
                    );
                    assert_eq!(retired(e), 0);
                }
            },
        );
    }
}

#[test]
fn p07_r51_3_late_development_revision_cannot_hide_current() {
    for older in [false, true] {
        let Some(mut e) = start() else { return };
        ready_sprint(&e, 3);
        let dev = |e: &Env, n, sha, prev| {
            assert_eq!(assign(e, "development", "A1", n, "01-01", sha, prev).0, 201)
        };
        dev(&e, 0, SHA1, Value::Null);
        let send = |e: &Env, c: &Value| e.post("dev-a", "/v0/agent/reports", c);
        if older {
            assert_eq!(
                send(&e, &report("development", "dev-0", "A1", 0, "01-01", SHA1)).0,
                202
            );
        }
        let c = report("development", "dev-1", "A1", 0, "01-01", SHA1);
        assert_eq!(send(&e, &c).0, 202);
        dev(&e, 1, SHA2, json!({"assignment_id":"A1","generation":0}));
        let view = |e: &Env, phase: &str, want: &Value| {
            let (status, body) = e.get("alice", "/v0/sprints/POC-01/state");
            let v = &body["latest_claims"];
            println!(
                "P07 R51-3 older={older} phase={phase} event={} revision={} generation={}",
                v[0]["event_id"], v[0]["event_revision"], v[0]["generation"]
            );
            assert_eq!(status, 200);
            assert_eq!(v, &json!([want]));
        };
        view(&e, "start", &c);
        let mut late = c.clone();
        late["event_revision"] = json!(2);
        for (phase, status) in [("late", 202), ("repeat", 200), ("restarted", 200)] {
            if phase == "restarted" {
                restart(&mut e, None);
            }
            let r = send(&e, &late);
            assert_eq!(
                (
                    r.0,
                    r.1["disposition"].clone(),
                    r.1["counts_for_current_judgment"].clone()
                ),
                (status, json!("preserved_late"), json!(false))
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM events WHERE event_id='dev-1' AND event_revision=2 AND disposition='preserved_late'"
                ),
                1
            );
            view(&e, phase, &c);
        }
        let current = report("development", "dev-2", "A1", 1, "01-01", SHA2);
        assert_eq!(send(&e, &current).0, 202);
        view(&e, "new", &current);
    }
}

#[path = "r52.rs"]
mod r52;
