//! Freeze both sides of each event boundary and compare restoration.
use super::*;

#[test]
fn p07_r42_1_departure_before_invalidation() {
    check_invalidation(false, true);
}
fn check_invalidation(combined: bool, departed: bool) {
    let round = if combined { "R43" } else { "R42" };
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for bind_first in [false, true] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(
            &mut e,
            if combined {
                "NOPINPENDING"
            } else {
                "NOPINRETURN"
            },
        ) {
            initial_unbound(&e);
            if combined {
                preissue(&e);
            }
        }
        restart(&mut e, Some(&cfg));
        assert_eq!(flags(&e), 0);
        if departed {
            turn(&e);
        }
        if bind_first {
            r11_develop(&e, 3, SHA1);
        }
        let stop = if combined {
            r10_event("stop", "head_changed", SHA1, 1)
        } else {
            r10_event("stop", "invalidate", SHA1, 0)
        };
        assert_eq!(e.post("assigner", REVIEW, &stop).0, 201);
        if !bind_first {
            r11_develop(&e, 3, SHA1);
        }
        if !combined {
            let next = assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
            assert_eq!(next.0, 201, "{next:?}");
            let reassign = r10_event("next", "reassign", SHA1, 1);
            assert_eq!(e.post("assigner", REVIEW, &reassign).0, 201);
        }
        r11_evidence(&e, SHA1, "checks");
        let vote = r10_claim("independent", "G1", 1, SHA1, 1, false);
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &vote).0, 202);
        let mut approve = r10_event("approve-new", "approve", SHA1, 1);
        approve["report_id"] = json!("independent");
        approve["report_revision"] = json!(1);
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            let got = e.post("assigner", REVIEW, &approve);
            let ok = got.1["approved_head"] == SHA1;
            let j = judge(&e, &format!("judge-{pass}"), "01-01").1["outcome"].clone();
            let m = remote(&e, &api, "late-binding", 3, SHA1, 200);
            let v = flags(&e);
            let writes = count(&e, "SELECT count(*) FROM github_write_intents");
            if !departed {
                println!(
                    "P07 R43-1 control bind_first={bind_first} violations={v} approved={ok} judgment={j} merge={m:?}"
                );
                assert_eq!(
                    (v, ok, j, m, writes),
                    (0, true, json!("accepted"), (200, 2), 1)
                );
                break;
            }
            println!(
                "P07 {round}-1 bind_first={bind_first} pass={pass} violations={v} approved={ok} judgment={j} merge={m:?} intents={writes}"
            );
            assert!(matches!(got.0, 200 | 201 | 409), "{got:?}");
            assert_eq!(
                (v, ok, j, m, writes),
                (1, false, json!("not_accepted"), (409, 0), 0)
            );
        }
    }
}

#[test]
fn p07_r42_2_vote_before_invalidation() {
    check_vote(false);
}
fn check_vote(combined: bool) {
    let (round, action) = if combined {
        ("R43", "head_changed")
    } else {
        ("R42", "reassign")
    };
    for early in [true, false] {
        if combined && !early {
            continue;
        }
        for reboot in [false, true] {
            for reported in [true, false] {
                let Some(mut e) = start() else { return };
                ready_sprint(&e, 4);
                r11_develop(&e, 0, SHA1);
                assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
                submit(&e, 0, SHA1);
                r11_develop(&e, 1, SHA2);
                r19_branch(&e, "current-b", SHA2);
                assert_eq!(r19_guard(&e, 1, SHA2).0, 201);
                let stop = |e: &Env| {
                    assert_eq!(
                        e.post(
                            "assigner",
                            REVIEW,
                            &r10_event("stop", "invalidate", SHA2, 0)
                        )
                        .0,
                        201
                    )
                };
                if !early {
                    stop(&e);
                }
                let vote = r10_claim("early", "G1", 1, SHA2, 1, true);
                let send = |e: &Env| e.post("gr-a", "/v0/agent/reports", &vote);
                if reported {
                    assert_eq!(send(&e).0, 202);
                }
                r19_branch(&e, "away-c", SHA3);
                r19_branch(&e, "back-b", SHA2);
                if !reported {
                    assert_eq!(send(&e).0, 202);
                }
                if early && !combined {
                    stop(&e);
                }
                if reboot {
                    restart(&mut e, None);
                }
                let reuse = e.post("assigner", REVIEW, &r10_event("reuse", action, SHA2, 1));
                let active = send(&e).1["counts_for_current_judgment"].clone();
                let mut reject = r10_event("reject", "reject", SHA2, 1);
                reject["report_id"] = json!("early");
                reject["report_revision"] = json!(1);
                let refused = e.post("assigner", REVIEW, &reject);
                let recorded = count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('head_changed','reassign','reject') AND response->>'outcome'='recorded'",
                );
                println!(
                    "P07 {round}-2 early={early} reboot={reboot} reported={reported} reuse={} active={active} recorded={recorded}",
                    reuse.0
                );
                if !reported {
                    assert_eq!(
                        (reuse.0, active, refused.0, recorded),
                        (201, json!(true), 201, 2)
                    );
                    continue;
                }
                assert_eq!((reuse.0, active, recorded), (409, json!(false), 0));
                assert!(
                    refused.0 == 409 || refused.1["outcome"] == "preserved_late",
                    "{refused:?}"
                );
                let issued = r19_guard(&e, 2, SHA2);
                assert_eq!(issued.0, 201, "{issued:?}");
                assert_eq!(
                    e.post("assigner", REVIEW, &r10_event("fresh", action, SHA2, 2))
                        .0,
                    201
                );
                assert_eq!(
                    r10_verdict(&e, "fresh-report", SHA2, 2, true)["phase"],
                    "Correction"
                );
                assert_eq!(send(&e).1["counts_for_current_judgment"], false);
            }
        }
    }
}

#[test]
fn p07_r42_3_confirmation_before_import() {
    for (tag, multi, early) in [
        ("PUSHSETTLED", false, true),
        ("MULTISETTLED", true, true),
        ("PUSHMOVED", false, false),
        ("MULTIMOVED", true, false),
    ] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            moved(&e, if multi { "MULTIMOVED" } else { "PUSHMOVED" });
            if early {
                r19_branch(&e, "confirmed-before-import", SHA3);
            }
        }
        let attempts = |e: &Env| {
            count(
                e,
                "SELECT coalesce(sum(issued),0)::bigint FROM task_attempts WHERE task_id='01-02'",
            )
        };
        restart(&mut e, None);
        if !early {
            r17_prerequisite_denied(dependent(&e));
            assert_eq!(attempts(&e), 0);
            let target: String = e
                .db()
                .query_one(
                    "SELECT target_sha FROM assignments WHERE assignment_id='D1' AND generation=1",
                    &[],
                )
                .unwrap()
                .get(0);
            r19_branch(&e, "resolved", &target);
        }
        let cut = |e: &Env| {
            count(
                e,
                "SELECT coalesce(max(h_cut),0)::bigint FROM review_handoff_cut('repo-a','POC-01','01-01',(SELECT target_sha FROM assignments WHERE assignment_id='D1' AND generation=1))",
            )
        };
        let pos = cut(&e);
        for pass in 0..3 {
            if pass == 1 {
                r19_branch(&e, "other-task", SHA1);
            }
            if pass > 0 {
                restart(&mut e, None);
            }
            let next = dependent(&e);
            let (a, v, d) = (attempts(&e), flags(&e), changes(&e));
            println!(
                "P07 R42-3 tag={tag} pass={pass} next={} attempts={a} violations={v} departures={d}",
                next.0
            );
            assert_eq!(
                (next.0, a, v, d),
                (if pass == 0 { 201 } else { 200 }, 1, 0, 0),
                "{next:?}"
            );
            assert!(pos > 0 && cut(&e) == pos);
        }
    }
}

#[path = "r43.rs"]
mod r43;
