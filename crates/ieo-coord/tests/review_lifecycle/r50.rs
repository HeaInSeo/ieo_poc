//! R49. Compare late discovery of the PR ref with restart, and use
//! identical facts at judgment and successor issuance after a transfer.
use super::*;

#[test]
fn p07_r50_1_discover_pr_ref_before_first_submit() {
    if base_config().is_none() {
        return;
    }
    for case in ["same", "before", "other", "returned"] {
        for boots in [0, 2] {
            let tag = if case == "before" {
                "PRBEFORE"
            } else {
                "PRONLY"
            };
            live_push_case(
                tag,
                true,
                |e, a| {
                    if matches!(case, "before" | "returned") {
                        r19_branch(e, "away", SHA3);
                    } else if case == "other" {
                        assert_eq!(
                            evidence(
                                e,
                                "other",
                                "branch_head",
                                json!({"sha":SHA3,"ref":"refs/heads/other","source_ref":"other"})
                            )
                            .0,
                            201
                        );
                    }
                    r19_branch(e, "confirmed", a);
                    assert_eq!(retired(e), 0);
                },
                |e, a| {
                    let observed = retired(e);
                    for _ in 0..boots {
                        restart(e, None);
                    }
                    let stale = case == "returned";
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
                            "P07 R50-1 case={case} boots={boots} pass={pass} initial={observed} retired={r} violations={v} valid={valid} queue={q} submit={sub}"
                        );
                        assert_eq!(
                            (r, v, valid, q, sub),
                            if stale {
                                (1, 0, json!(false), 409, 409)
                            } else {
                                (0, 0, json!(true), 202, if pass == 0 { 201 } else { 200 })
                            }
                        );
                    }
                    assert_eq!(observed, i64::from(stale));
                },
            );
        }
    }
}

fn next_once(e: &Env, case: &str, pass: u64) {
    let got = r13_next(e, false);
    println!("P07 R50-{case} pass={pass} next={}", got.0);
    assert_eq!(got.0, expected(pass, true), "{got:?}");
    issued_once(e, true);
}

fn moved(e: &Env) {
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM assignment_heads WHERE role='guardrail' AND assignment_id='G3' AND generation=0"
        ),
        1
    );
    assert_eq!(count(e, "SELECT count(*) FROM review_transitions"), 0);
}
fn completed(e: &Env) -> (i64, i64) {
    (
        count(
            e,
            "SELECT count(*) FROM events WHERE report->>'report_type'='coordinator_verdict' AND report->>'operational_state'='완료'",
        ),
        count(
            e,
            "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE report->>'report_type'='coordinator_verdict' AND report->>'operational_state'='완료'",
        ),
    )
}
fn initial(e: &Env, early: bool) -> Value {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    external_evidence(e, "configured");
    if early {
        opinion(e, "before", "q", "changes_requested");
        opinion(e, "clear", "q", "dismissed");
    }
    let j = judge(e, "J1", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
    assert_eq!(completed(e), (1, 1));
    let t = transfer(e);
    assert_eq!(t.0, 201, "{t:?}");
    moved(e);
    j.1
}
fn prior(e: &Env, id: &str, record: &Value) {
    let r = judge(e, id, "01-01");
    assert_eq!(r.0, 200);
    for key in ["judgment_id", "outcome", "facts", "head_sha", "merged_sha"] {
        assert_eq!(r.1[key], record[key], "{key}");
    }
}

#[test]
fn p07_r50_2_external_renewal_after_actual_transfer() {
    let (cfg, _dir, _api) = checks();
    for reboot in [false, true] {
        let Some(mut e) = start_with_github(Some(cfg.clone())) else {
            return;
        };
        let a = initial(&e, false);
        opinion(&e, "after", "q", "changes_requested");
        opinion(&e, "clear", "q", "dismissed");
        if reboot {
            // Existing assignment receipts predate the separate review cursor.
            legacy_shape(
                &e,
                "history",
                "UPDATE history SET subject=subject-'review_cut' WHERE action='assignment.issued' AND subject->>'role'='guardrail'",
                &[],
            );
            restart(&mut e, Some(&cfg));
        }
        let b = judge(&e, "J2", "01-01");
        let got = r13_next(&e, false);
        let n = completed(&e);
        println!(
            "P07 R50-2 reboot={reboot} outcome={} completed={n:?} next={}",
            b.1["outcome"], got.0
        );
        assert_eq!(
            (b.0, b.1["outcome"].clone(), n, got.0),
            (201, json!("not_accepted"), (1, 1), 409)
        );
        r17_prerequisite_denied(got);
        issued_once(&e, false);
        moved(&e);
        opinion(&e, "fresh", "z", "approved");
        r17_prerequisite_denied(r13_next(&e, false));
        let c = judge(&e, "J3", "01-01");
        assert_eq!(c.1["outcome"], "accepted", "{c:?}");
        let used = c.1["facts"]["inputs"].as_array().unwrap();
        assert!(used.contains(&json!("evidence:fresh")));
        assert!(!used.contains(&json!("evidence:yes")));
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            prior(&e, "J1", &a);
            prior(&e, "J2", &b.1);
            prior(&e, "J3", &c.1);
            assert_eq!(completed(&e), (2, 2));
            moved(&e);
            next_once(&e, &format!("2 fresh=true reboot={reboot}"), pass);
        }
    }
}

#[test]
fn p07_r50_3_preacceptance_dismissal_survives_transfer() {
    let (cfg, _dir, _api) = checks();
    for renew in [false, true] {
        let Some(mut e) = start_with_github(Some(cfg.clone())) else {
            return;
        };
        let a = initial(&e, true);
        if renew {
            let b = judge(&e, "J2", "01-01");
            assert_eq!(b.1["outcome"], "accepted", "{b:?}");
        }
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            prior(&e, "J1", &a);
            moved(&e);
            next_once(&e, &format!("3 renew={renew}"), pass);
        }
    }
}

#[path = "r51.rs"]
mod r51;
