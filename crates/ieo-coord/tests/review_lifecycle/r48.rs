//! Handoff of a shared ref and proof of an external merge are independent.
use super::*;

fn after_handoff(e: &Env, tag: &str) {
    accepted(e, false);
    assert_eq!(
        assign(
            e,
            "development",
            "D3",
            0,
            "01-03",
            SHA3,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(transfer(e).0, 201);
    if tag == "SHAREDONLY" {
        turn(e);
    }
    if tag != "SHAREDONLY" {
        let first = if tag == "OWNABA" { SHA2 } else { SHA1 };
        for (n, sha) in [first, SHA1].into_iter().enumerate() {
            let previous = if n == 0 { "D3" } else { "D4" };
            let got = e.post(
                "assigner",
                "/v0/coordinator/assignments",
                &json!({
                    "repo_id":"repo-a", "role":"development", "assignment_id":"D4",
                    "generation": n, "task_id":"01-01", "target_sha":sha,
                    "expected_current":{"assignment_id":previous, "generation":0},
                    "branch_ref":"refs/heads/p07", "sprint_id":"POC-01", "sprint_revision":5
                }),
            );
            assert_eq!(got.0, 201, "{got:?}");
        }
    }
}

#[test]
fn p07_r48_3_same_task_after_both_roles_left() {
    for legacy in [false, true] {
        for tag in ["SHAREDONLY", "OWNSAME", "OWNABA"] {
            let Some(mut e) = start() else { return };
            let allow = tag != "OWNABA";
            if !legacy || !old(&mut e, tag) {
                after_handoff(&e, tag);
                if legacy {
                    if !allow {
                        legacy_shape(
                            &e,
                            "review_transitions",
                            "DELETE FROM review_transitions WHERE request->>'action'='development_changed'",
                            &[],
                        );
                    }
                    no_old_cursors(&e);
                    legacy_shape(
                        &e,
                        "history",
                        "UPDATE history SET subject=subject-'departing_branch' WHERE action='assignment.issued'",
                        &[],
                    );
                }
            }
            let prev = if tag == "SHAREDONLY" {
                json!({"assignment_id":"D3","generation":0})
            } else {
                json!({"assignment_id":"D4","generation":1})
            };
            for pass in 0..3 {
                if legacy || pass > 0 {
                    restart(&mut e, None);
                }
                let got = assign(&e, "development", "D2", 0, "01-02", SHA2, prev.clone());
                let changes = count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
                );
                let violations = flags(&e);
                println!(
                    "P07 R48-3 tag={tag} legacy={legacy} pass={pass} status={} changes={changes} violations={violations}",
                    got.0
                );
                assert_eq!(
                    (got.0, changes, violations),
                    (expected(pass, allow), i64::from(!allow), i64::from(!allow)),
                    "{got:?}"
                );
                if !allow {
                    r17_prerequisite_denied(got);
                }
                issued_once(&e, allow);
            }
        }
    }
}

fn external_evidence(e: &Env, tag: &str) {
    let add = |id: &str, kind: &str, body: Value| {
        let got = evidence(e, id, kind, body);
        assert_eq!(got.0, 201, "{tag} {id} {got:?}");
    };
    let mut merge = json!({"head_sha":SHA1,"merged_sha":MERGE,"source_ref":"pull/7"});
    if tag != "no-pr" {
        merge["pull_request"] = json!(7);
    }
    add("external", "merge", merge.clone());
    match tag {
        "two-pr" => {
            merge["pull_request"] = json!(8);
            merge["source_ref"] = json!("pull/8");
        }
        "two-merge" => merge["merged_sha"] = json!(SHA3),
        "mixed" => {
            merge.as_object_mut().unwrap().remove("pull_request");
        }
        _ => {}
    }
    if matches!(tag, "two-pr" | "two-merge" | "mixed" | "duplicate") {
        add("second", "merge", merge);
    }
    add(
        "main",
        "main_ci",
        json!({"sha":MERGE,"conclusion":"success","source_ref":"actions/run/2"}),
    );
    add(
        "out",
        "output",
        json!({"sha":SHA1,"task_id":"01-01","artifact_id":"01-01-output","ref":"docs/x.md"}),
    );
    add(
        "fu",
        "followups",
        json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"ledger"}),
    );
    add(
        "first",
        "ci_run",
        json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/build","conclusion":"success"}),
    );
    let mut ci =
        json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/check","conclusion":"success"});
    if tag == "ci-pr" {
        ci["pull_request"] = json!(8);
    }
    if tag == "ci-sha" {
        ci["sha"] = json!(SHA2);
    }
    if tag == "restored" {
        let mut failed = ci.clone();
        failed["conclusion"] = json!("failure");
        add("failed", "ci_run", failed);
    }
    if tag != "missing" {
        add("check", "ci_run", ci.clone());
    }
    if matches!(tag, "latest-fail" | "other-fail") {
        ci["conclusion"] = json!("failure");
        if tag == "other-fail" {
            ci["pull_request"] = json!(8);
        }
        add("late", "ci_run", ci);
    }
    let mut vote = json!({"sha":SHA1,"pull_request":7,"reviewer":"peer","author":"dev","state":"approved","source_ref":"fixture"});
    match tag {
        "vote-pr" => vote["pull_request"] = json!(8),
        "vote-sha" => vote["sha"] = json!(SHA2),
        "self" => vote["reviewer"] = json!("dev"),
        _ => {}
    }
    add("yes", "review", vote.clone());
    if matches!(tag, "dismissed" | "changes_requested" | "other-vote") {
        vote["state"] = json!(if tag == "other-vote" {
            "changes_requested"
        } else {
            tag
        });
        if tag == "other-vote" {
            vote["pull_request"] = json!(8);
        }
        add("later", "review", vote);
    }
}

#[test]
fn p07_r48_4_external_judgment_uses_one_proven_pr() {
    let dir = tempfile::tempdir().unwrap();
    let api = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let cfg = ieo_coord::github_write::Config::loopback(
        api.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/build","fixture/check"]}}),
        dir.path().to_path_buf(),
    );
    for tag in [
        "plain",
        "configured",
        "restored",
        "duplicate",
        "other-fail",
        "other-vote",
        "withdrawn-after",
        "missing",
        "latest-fail",
        "ci-pr",
        "ci-sha",
        "vote-pr",
        "vote-sha",
        "self",
        "dismissed",
        "changes_requested",
        "no-pr",
        "two-pr",
        "two-merge",
        "mixed",
    ] {
        let config = (tag != "plain").then_some(cfg.clone());
        let Some(mut e) = start_with_github(config.clone()) else {
            return;
        };
        r18_plan(&e, false);
        external_evidence(&e, tag);
        let allow = matches!(
            tag,
            "plain"
                | "configured"
                | "restored"
                | "duplicate"
                | "other-fail"
                | "other-vote"
                | "withdrawn-after"
        );
        let got = judge(&e, "external-judgment", "01-01");
        assert_eq!(got.0, 201, "{tag} {got:?}");
        if tag == "withdrawn-after" {
            r18_review(&e, "withdrawal", SHA1, "dismissed", true);
        }
        restart(&mut e, config.as_ref());
        let replay = judge(&e, "external-judgment", "01-01");
        assert_eq!(replay.0, 200, "{replay:?}");
        assert_eq!(replay.1["replay"], true);
        assert_eq!(replay.1["facts"], got.1["facts"]);
        assert_eq!(replay.1["outcome"], got.1["outcome"]);
        assert_eq!(count(&e, "SELECT count(*) FROM judgments"), 1);
        assert_eq!(count(&e, "SELECT count(*) FROM review_transitions"), 0);
        assert_eq!(count(&e, "SELECT count(*) FROM github_write_intents"), 0);
        let dep = assign(
            &e,
            "development",
            "D2",
            0,
            "01-02",
            SHA2,
            json!({"assignment_id":"D1","generation":0}),
        );
        println!(
            "P07 R48-4 tag={tag} verdict={} ci={} replay={} dependent={}",
            got.1["outcome"], got.1["facts"]["ci_passed_on_head"], replay.0, dep.0
        );
        assert_eq!(
            got.1["outcome"],
            if allow { "accepted" } else { "not_accepted" },
            "{tag} {got:?}"
        );
        let proceed = allow && tag != "withdrawn-after";
        if proceed {
            assert_eq!(dep.0, 201, "{tag} {dep:?}");
        } else {
            r17_prerequisite_denied(dep);
        }
        issued_once(&e, proceed);
    }
}

#[path = "r49.rs"]
mod r49;
