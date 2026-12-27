//! Combined invalidation must preserve the same fences as separate requests.
use super::*;

#[test]
fn p07_r43_1_combined_then_bind() {
    check_invalidation(true, true);
    check_invalidation(true, false);
}

#[test]
fn p07_r43_2_combined_after_vote() {
    check_vote(true);
}

#[test]
fn p07_r43_3_ref_before_import_without_full_handoff() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for tag in [
        "MULTIACTIVE",
        "MULTIPUSH",
        "MULTIEARLY",
        "MULTIDEV",
        "MULTILATE",
    ] {
        let dev_away = matches!(tag, "MULTIDEV" | "MULTILATE");
        let confirmed = matches!(tag, "MULTIACTIVE" | "MULTIDEV");
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            push_fixture(&e, "MULTIMOVED", false, dev_away, tag == "MULTIEARLY");
            if confirmed {
                r19_branch(&e, "confirmed-before-import", SHA3);
            }
        }
        restart(&mut e, Some(&cfg));
        let head: String = e
            .db()
            .query_one(
                "SELECT target_sha FROM assignments WHERE assignment_id='D1' AND generation=1",
                &[],
            )
            .unwrap()
            .get(0);
        if !confirmed {
            if dev_away {
                r17_prerequisite_denied(dependent(&e));
            } else {
                let blocked = remote(&e, &api, "before", 1, &head, 200);
                assert_eq!(blocked, (409, 0));
            }
            r19_branch(&e, "confirmed-after-import", &head);
        }
        for pass in 0..2 {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            assert_eq!((flags(&e), changes(&e)), (0, 0));
            if dev_away {
                let dep = dependent(&e);
                let handoff = transfer(&e);
                println!(
                    "P07 R43-3 tag={tag} pass={pass} dependent={} handoff={}",
                    dep.0, handoff.0
                );
                let status = if pass == 0 { 201 } else { 200 };
                assert_eq!((dep.0, handoff.0), (status, status), "{dep:?} {handoff:?}");
            } else {
                let j = judge(&e, &format!("refresh-{pass}"), "01-01");
                println!(
                    "P07 R43-3 tag={tag} pass={pass} judgment={}",
                    j.1["outcome"]
                );
                assert_eq!(j.1["outcome"], "accepted", "{j:?}");
            }
        }
        if !dev_away {
            let merge = remote(&e, &api, "after", 1, &head, 200);
            println!("P07 R43-3 tag={tag} merge={merge:?}");
            assert_eq!(merge, (200, 2));
        }
    }
}

#[path = "r44.rs"]
mod r44;
