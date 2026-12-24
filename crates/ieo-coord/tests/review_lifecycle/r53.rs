//! R52. The review scope and a delayed handoff must survive restart.
use super::*;

#[test]
fn p07_r53_1_external_approval_must_postdate_objection_even_without_required_checks() {
    let (cfg, _dir, _api) = checks();
    for configured in [false, true] {
        let github = configured.then_some(&cfg);
        for mode in ["early", "live", "legacy"] {
            let Some(mut e) = start_with_github(github.cloned()) else {
                return;
            };
            let original = initial(&e, mode == "early");
            if mode != "early" {
                opinion(&e, "objection", "q", "changes_requested");
                opinion(&e, "clear", "q", "dismissed");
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
                "P07 R53-1 configured={configured} mode={mode} second={} totals={n:?} next={}",
                second.1["outcome"], next.0
            );
            assert_eq!(second.0, 201);
            if mode == "early" {
                assert_eq!(
                    (second.1["outcome"].clone(), n, next.0),
                    (json!("accepted"), (2, 2), 201)
                );
                restart(&mut e, github);
                assert_eq!(r13_next(&e, false).0, 200);
                continue;
            }
            assert_eq!(
                (second.1["outcome"].clone(), n, next.0),
                (json!("not_accepted"), (1, 1), 409)
            );
            r17_prerequisite_denied(next);
            restart(&mut e, github);
            r17_prerequisite_denied(r13_next(&e, false));
            opinion(&e, "fresh", "z", "approved");
            r17_prerequisite_denied(r13_next(&e, false));
            issued_once(&e, false);
            moved(&e);
            let third = judge(&e, "J3", "01-01");
            assert_eq!(third.1["outcome"], "accepted", "{third:?}");
            let inputs = third.1["facts"]["inputs"].as_array().unwrap();
            assert!(
                inputs.contains(&json!("evidence:fresh"))
                    && !inputs.contains(&json!("evidence:yes"))
            );
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, github);
                }
                prior(&e, "J1", &original);
                prior(&e, "J2", &second.1);
                prior(&e, "J3", &third.1);
                let got = r13_next(&e, false);
                println!(
                    "P07 R53-1 configured={configured} mode={mode} pass={pass} fresh=true next={}",
                    got.0
                );
                assert_eq!(got.0, expected(pass, true));
                issued_once(&e, true);
                assert_eq!(completed(&e), (2, 2));
            }
        }
    }
}

fn pending_handoff(e: &Env) {
    r18_register(e, false);
    r19_branch(e, "pre-existing", SHA2);
    assert_eq!(
        assign(e, "development", "D1", 0, "01-01", SHA1, Value::Null).0,
        201
    );
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    assert_eq!(
        r10_verdict(e, "good", SHA1, 0, false)["approved_head"],
        SHA1
    );
    r11_evidence(e, SHA1, "all");
    assert_eq!(judge(e, "J1", "01-01").1["outcome"], "accepted");
    assert_eq!(transfer(e).0, 201);
    r11_develop(e, 1, SHA1);
    assert_eq!(
        assign(
            e,
            "development",
            "D3",
            0,
            "01-03",
            SHA3,
            json!({"assignment_id":"D1","generation":1})
        )
        .0,
        201
    );
    assert_eq!(first_cut(e), 0);
}

fn main_ci(e: &Env, conclusion: &str) {
    let r = evidence(
        e,
        conclusion,
        "main_ci",
        json!({"sha":MERGE,"source_ref":"actions/run/2","conclusion":conclusion}),
    );
    assert_eq!(r.0, 201, "{r:?}");
}

fn reconsider(e: &Env) {
    main_ci(e, "failure");
    let j = judge(e, "J2", "01-01");
    assert_eq!(
        (j.0, j.1["outcome"].clone()),
        (201, json!("not_accepted")),
        "{j:?}"
    );
    assert_eq!(completed(e), (1, 1));
}

#[test]
fn p07_r53_2_delayed_handoff_uses_verdict_at_confirmation() {
    for mode in ["none", "after", "before"] {
        for legacy in [false, true] {
            let Some(mut e) = start() else { return };
            pending_handoff(&e);
            if mode == "before" {
                reconsider(&e);
            }
            if legacy {
                legacy_shape(
                    &e,
                    "history",
                    "UPDATE history SET subject=subject-'departing_branch'
                     WHERE action='assignment.issued' AND subject->>'assignment_id'='D3'",
                    &[],
                );
                restart(&mut e, None);
            }
            r19_branch(&e, "resolved", SHA1);
            let closed = first_cut(&e);
            if mode == "after" {
                reconsider(&e);
            }
            r19_branch(&e, "reused", SHA2);
            let held = mode == "before";
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, None);
                }
                let (cut, n, v) = (first_cut(&e), changes(&e), flags(&e));
                println!(
                    "P07 R53-2 mode={mode} legacy={legacy} pass={pass} closed={} changes={n} violations={v}",
                    cut > 0
                );
                assert_eq!(
                    (cut > 0, cut == closed, n, v),
                    (!held, true, i64::from(held), i64::from(held))
                );
                if mode != "none" {
                    r17_prerequisite_denied(dependent(&e));
                }
            }
            if held {
                // Even after CI and the ref recover, the intervening departure
                // cannot be cleared by replaying the approval from before J2.
                r19_branch(&e, "returned", SHA1);
                main_ci(&e, "success");
                opinion(&e, "fresh", "q", "approved");
                restart(&mut e, None);
                let j = judge(&e, "J3", "01-01");
                assert_eq!(j.1["outcome"], "not_accepted", "{j:?}");
                assert_eq!((first_cut(&e), changes(&e), flags(&e)), (0, 1, 1));
                r17_prerequisite_denied(dependent(&e));
                println!(
                    "P07 R53-2 legacy={legacy} recovered_ci=true returned=true third=not_accepted"
                );
            }
        }
    }
}

#[path = "r54.rs"]
mod r54;
