//! Both acceptances may predate the coordinator that records the PR policy.
use super::*;

fn review(e: &Env, pr: u64, id: &str, reviewer: &str, state: &str) {
    let r = evidence(
        e,
        id,
        "review",
        json!({"sha":SHA1,"pull_request":pr,
        "reviewer":reviewer,"author":"dev","state":state,"source_ref":id}),
    );
    assert_eq!(r.0, 201, "{r:?}");
}

fn receipts(e: &Env) -> Value {
    let rows: Value = e
        .db()
        .query_one(
            "SELECT jsonb_agg(jsonb_build_array(to_jsonb(j),to_jsonb(v)) ORDER BY j.event_seq)
         FROM judgments j JOIN history v ON v.action='verdict.recorded'
           AND v.subject->>'judgment_id'=j.judgment_id
         WHERE j.judgment_id IN ('prior-external','J2')",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(rows.as_array().unwrap().len(), 2);
    for row in rows.as_array().unwrap() {
        assert_eq!(row[0]["outcome"], "accepted");
    }
    let used = rows[1][0]["facts"]["inputs"].as_array().unwrap();
    assert!(used.contains(&json!("claim:returned-yes")) && used.contains(&json!("evidence:x")));
    rows
}

fn changes(e: &Env) -> (i64, i64) {
    (
        count(
            e,
            "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
        ),
        flags(e),
    )
}

// Single-checkout CI creates the old receipt shape in its own DB. The
// upgrade run instead clones DBs written through main's unmodified HTTP API.
fn prepare(e: &mut Env, cfg: &ieo_coord::github_write::Config, tag: &str) -> Value {
    let imported = !matches!(tag, "NEW" | "J1");
    if !imported || !old(e, tag) {
        let pr = if tag == "BOTH7" { 7 } else { 8 };
        external_start(e, tag == "J1", Some(cfg));
        return_to_pr(e, pr);
        review(e, pr, "x", "x", "approved");
        review(e, pr, "no", "q", "changes_requested");
        review(e, pr, "clear", "q", "dismissed");
        if pr == 7 {
            // Emulate the older judge, which did not apply the renewal
            // floor. Put the first receipt back before testing migration.
            legacy_shape(
                e,
                "history",
                "UPDATE history SET action='fixture.first' WHERE action='verdict.recorded'",
                &[],
            );
        }
        let j = judge(e, "J2", "01-01");
        assert_eq!(j.1["outcome"], "accepted", "{j:?}");
        if pr == 7 {
            legacy_shape(
                e,
                "history",
                "UPDATE history SET action='verdict.recorded' WHERE action='fixture.first'",
                &[],
            );
        }
        if matches!(tag, "HALF8" | "DONE8") {
            assert_eq!(release(e).0, 201);
        }
        if tag == "DONE8" {
            assert_eq!(r13_next(e, false).0, 201);
            r19_branch(e, "later-ref", SHA2);
        }
        if imported {
            no_old_cursors(e);
            legacy_shape(e,"history",
                "UPDATE history SET subject=subject-'pr_checks'-'external_pr'-'approval_seq'-'repo_id'-'sprint_id'-'review_cut'
                 WHERE action='verdict.recorded'",&[]);
            legacy_shape(
                e,
                "history",
                "UPDATE history SET subject=subject-'departing_branch'-'review_cut' WHERE action='assignment.issued'",
                &[],
            );
        }
    }
    let before = receipts(e);
    if imported {
        for row in before.as_array().unwrap() {
            for k in ["approval_seq", "external_pr", "pr_checks"] {
                assert!(row[1]["subject"].get(k).is_none());
            }
        }
    }
    before
}

fn verify_issued(e: &Env) {
    issued_once(e, true);
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM assignments WHERE assignment_id='G6' AND generation=0"
        ),
        1
    );
}

#[test]
fn p07_r57_1_legacy_judgments_release_both_roles_once() {
    let (cfg, _dir, _api) = checks();
    let mut bad = Vec::new();
    for tag in ["NEW", "J1", "BOTH8", "HALF8"] {
        let Some(mut e) = start_with_github(Some(cfg.clone())) else {
            return;
        };
        let original = prepare(&mut e, &cfg, tag);
        for boot in 0..2 {
            if boot > 0 || matches!(tag, "BOTH8" | "HALF8") {
                restart(&mut e, Some(&cfg));
            }
            let g = release(&e);
            let d = r13_next(&e, false);
            assert_eq!(receipts(&e), original);
            let ok = (g.0, d.0)
                == (
                    if tag == "HALF8" {
                        200
                    } else {
                        expected(boot, true)
                    },
                    expected(boot, true),
                );
            println!(
                "P07 R57-1 cut={tag} boot={boot} handoff={} next={} immutable=true",
                g.0, d.0
            );
            if !ok {
                bad.push((tag, boot, g.0, d.0));
            } else {
                verify_issued(&e);
                if boot == 0 {
                    r19_branch(&e, "new-owner", SHA2);
                }
                assert_eq!(changes(&e), (0, 0));
            }
        }
    }
    assert!(bad.is_empty(), "incorrect release: {bad:?}");
}

#[test]
fn p07_r57_1_legacy_completed_handoff_ends_observation() {
    let (cfg, _dir, _api) = checks();
    let mut bad = Vec::new();
    for path in ["server", "standalone-first", "before-end"] {
        let Some(mut e) = start_with_github(Some(cfg.clone())) else {
            return;
        };
        let late = path != "before-end";
        let original = prepare(&mut e, &cfg, if late { "DONE8" } else { "HALF8" });
        if !late {
            let r = e
                .db()
                .query_one(
                    "SELECT count(*) FROM assignments WHERE assignment_id='D2'",
                    &[],
                )
                .unwrap()
                .get::<_, i64>(0);
            assert_eq!(r, 0);
        }
        if path == "standalone-first" {
            drop(e.http_server.take());
            ieo_coord::api::migrate(&mut e.db()).unwrap();
        }
        for boot in 0..2 {
            restart(&mut e, Some(&cfg));
            if !late && boot == 0 {
                r19_branch(&e, "before-end", SHA2);
            }
            let (departed, violations) = changes(&e);
            let d = r13_next(&e, false);
            assert_eq!(receipts(&e), original);
            println!(
                "P07 R57-1 reuse={path} boot={boot} departed={departed} violations={violations} next={}",
                d.0
            );
            if late {
                verify_issued(&e);
                assert_eq!((release(&e).0, d.0), (200, 200));
                if (departed, violations) != (0, 0) {
                    bad.push((path, boot));
                }
            } else {
                assert_eq!((departed, violations), (1, 1));
                r17_prerequisite_denied(d);
                issued_once(&e, false);
            }
        }
    }
    assert!(bad.is_empty(), "restored after handoff: {bad:?}");
}

#[test]
fn p07_r57_1_legacy_same_pr_or_sha_requires_new_vote_and_verdict() {
    let (cfg, _dir, _api) = checks();
    for (tag, configured) in [("BOTH7", true), ("BOTH8", false), ("BOTH7", false)] {
        let github = configured.then_some(&cfg);
        let pr = if tag == "BOTH7" { 7 } else { 8 };
        let Some(mut e) = start_with_github(Some(cfg.clone())) else {
            return;
        };
        let original = prepare(&mut e, &cfg, tag);
        for vote in [false, true] {
            restart(&mut e, github);
            if vote {
                review(&e, pr, "renewed", "z", "approved");
            }
            retained(&e);
            r17_prerequisite_denied(r13_next(&e, false));
            issued_once(&e, false);
            assert_eq!(receipts(&e), original);
            println!(
                "P07 R57-1 configured={configured} pr={pr} fresh={vote} handoff=409 next=409 issued=0"
            );
        }
        let j = judge(&e, "J3", "01-01");
        assert_eq!(j.1["outcome"], "accepted", "{j:?}");
        let used = j.1["facts"]["inputs"].as_array().unwrap();
        assert!(used.contains(&json!("evidence:renewed")) && !used.contains(&json!("evidence:x")));
        for boot in 0..2 {
            if boot > 0 {
                restart(&mut e, github);
            }
            let g = release(&e);
            let d = r13_next(&e, false);
            assert_eq!(
                (g.0, d.0),
                (expected(boot, true), expected(boot, true)),
                "{g:?} {d:?}"
            );
            verify_issued(&e);
            assert_eq!(receipts(&e), original);
            println!(
                "P07 R57-1 configured={configured} pr={pr} renewed=true boot={boot} handoff={} next={} issued=1",
                g.0, d.0
            );
        }
    }
}
