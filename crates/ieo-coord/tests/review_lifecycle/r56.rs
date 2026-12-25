//! Scope a returning review to the PR that the original acceptance covered.
use super::*;

fn external_start(e: &mut Env, legacy: bool, github: Option<&ieo_coord::github_write::Config>) {
    if !legacy || !old(e, "EXTERNALGUARD") {
        r18_plan(e, false);
        assert_eq!(r19_guard(e, 0, SHA1).0, 201);
        external_evidence(e, "configured");
        assert_eq!(judge(e, "prior-external", "01-01").1["outcome"], "accepted");
        if legacy {
            legacy_shape(e,"history",
                "UPDATE history SET subject=subject-'external_pr'-'review_cut'-'approval_seq'-'repo_id'-'sprint_id'
                 WHERE action='verdict.recorded'", &[]);
        }
    }
    if legacy {
        restart(e, github);
    }
}

fn return_to_pr(e: &Env, pr: u64) {
    assert_eq!(transfer(e).0, 201);
    moved(e);
    let back = assign(e, "guardrail", "G4", 0, "01-01", SHA1, previous("G3"));
    assert_eq!(back.0, 201, "{back:?}");
    let mut event = r10_event("submit-back", "submit", SHA1, 0);
    event["pull_request"] = json!(pr);
    event["assignment_id"] = json!("G4");
    let sub = e.post("assigner", REVIEW, &event);
    assert_eq!(sub.0, 201, "{sub:?}");
    let claim = r10_claim("returned-yes", "G4", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    event["action"] = json!("approve");
    event["event_id"] = json!("approve-back");
    event["report_revision"] = json!(1);
    event["report_id"] = json!("returned-yes");
    let vote = e.post("assigner", REVIEW, &event);
    assert_eq!(vote.1["approved_head"], SHA1, "{vote:?}");
    if pr == 8 {
        for (id, kind, facts) in [
            (
                "eight",
                "merge",
                json!({"head_sha":SHA1,"merged_sha":MERGE,"pull_request":8,"source_ref":"pull/8"}),
            ),
            (
                "build8",
                "ci_run",
                json!({"sha":SHA1,"pull_request":8,"source_ref":"fixture/build","conclusion":"success"}),
            ),
            (
                "check8",
                "ci_run",
                json!({"sha":SHA1,"pull_request":8,"source_ref":"fixture/check","conclusion":"success"}),
            ),
        ] {
            let res = evidence(e, id, kind, facts);
            assert_eq!(res.0, 201, "{res:?}");
        }
    }
}

#[test]
fn p07_r56_1_recover_original_pr_before_applying_renewal() {
    let (cfg, _dir, _api) = checks();
    let mut mismatches = Vec::new();
    for configured in [true, false] {
        let github = configured.then_some(&cfg);
        for legacy in [false, true] {
            for pr in [7, 8] {
                let Some(mut e) = start_with_github(github.cloned()) else {
                    return;
                };
                external_start(&mut e, legacy, github);
                let original = prior_record(&e);
                assert_eq!(
                    original.1["external_pr"].as_i64(),
                    (!legacy && configured).then_some(7)
                );
                return_to_pr(&e, pr);
                let review = |id: &str, reviewer: &str, state: &str| {
                    let r = evidence(
                        &e,
                        id,
                        "review",
                        json!({"sha":SHA1,"pull_request":pr,
                        "reviewer":reviewer,"author":"dev","state":state,"source_ref":id}),
                    );
                    assert_eq!(r.0, 201, "{r:?}");
                };
                review("x", "x", "approved");
                review("no", "q", "changes_requested");
                review("clear", "q", "dismissed");
                let first = judge(&e, "J2", "01-01");
                assert_eq!(first.0, 201, "{first:?}");
                let accepted = first.1["outcome"] == "accepted";
                let inputs = first.1["facts"]["inputs"].as_array().unwrap();
                let x = inputs.contains(&json!("evidence:x"));
                let guard = inputs.contains(&json!("claim:returned-yes"));
                let distinct = configured && pr == 8;
                println!(
                    "P07 R56-1 configured={configured} legacy={legacy} pr={pr} accepted={accepted} x={x} guard={guard}"
                );
                if (accepted, x, guard) != (distinct, distinct, true) {
                    mismatches.push((configured, legacy, pr));
                }
                if !accepted {
                    retained(&e);
                    r17_prerequisite_denied(r13_next(&e, false));
                    review("fresh", "z", "approved");
                    retained(&e);
                    let new = judge(&e, "J3", "01-01");
                    assert_eq!(new.1["outcome"], "accepted", "{new:?}");
                    let used = new.1["facts"]["inputs"].as_array().unwrap();
                    assert!(
                        used.contains(&json!("evidence:fresh"))
                            && !used.contains(&json!("evidence:x"))
                    );
                }
                for boot in 0..2 {
                    if boot > 0 {
                        restart(&mut e, github);
                    }
                    assert_eq!(prior_record(&e), original);
                    let handoff = release(&e);
                    let next = r13_next(&e, false);
                    let n = count(
                        &e,
                        "SELECT count(*) FROM assignments WHERE assignment_id='G6' AND generation=0",
                    );
                    println!(
                        "P07 R56-1 configured={configured} legacy={legacy} pr={pr} boot={boot} renewed={} handoff={} next={} issued={n}",
                        !accepted, handoff.0, next.0
                    );
                    assert_eq!(
                        (handoff.0, next.0, n),
                        (expected(boot, true), expected(boot, true), 1),
                        "{handoff:?} {next:?}"
                    );
                    issued_once(&e, true);
                }
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "unexpected renewal for {mismatches:?}"
    );
}

#[path = "r57.rs"]
mod r57;
