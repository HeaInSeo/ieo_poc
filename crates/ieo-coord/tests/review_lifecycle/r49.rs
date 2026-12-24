//! R48 findings. Run with original databases and in single-checkout CI.
use super::*;

#[test]
fn p07_r49_1_keep_watching_pr_ref_after_submit() {
    for tag in ["PRNEW", "PRFIRST"] {
        for path in ["same", "other", "returned", "upgrade"] {
            let Some(mut e) = start() else { return };
            let a = import_push(&mut e, tag);
            restart(&mut e, None);
            r19_branch(&e, "back-a", &a);
            if tag == "PRNEW" {
                assert_eq!(r19_guard(&e, 0, &a).0, 201);
            }
            let req = r10_event("first-submit", "submit", &a, 0);
            let first = e.post("assigner", REVIEW, &req);
            assert_eq!(first.0, 201, "{first:?}");
            let changes = |e: &Env| {
                count(
                    e,
                    "SELECT count(*) FROM review_transitions WHERE task_id='01-01' AND request->>'action'='development_changed'",
                )
            };
            assert_eq!((changes(&e), flags(&e), retired(&e)), (0, 0, 0));
            let away = matches!(path, "returned" | "upgrade");
            if away {
                r19_branch(&e, "c", SHA3);
            }
            if path == "other" {
                assert_eq!(
                    evidence(
                        &e,
                        "other",
                        "branch_head",
                        json!({"sha":SHA3,"ref":"refs/heads/other","source_ref":"other"})
                    )
                    .0,
                    201
                );
            }
            r19_branch(&e, "a", &a);
            if path == "upgrade" {
                // A prior coordinator persisted the observations but missed the departure.
                if changes(&e) > 0 {
                    legacy_shape(
                        &e,
                        "review_transitions",
                        "DELETE FROM review_transitions WHERE task_id='01-01' AND request->>'action'='development_changed'",
                        &[],
                    );
                }
                restart(&mut e, None);
            }
            let claim = r10_claim("after-submit", "G1", 0, &a, 1, false);
            let sent = e.post("gr-a", "/v0/agent/reports", &claim);
            assert_eq!(sent.0, 202, "{sent:?}");
            let mut approve = r10_event("approve-a", "approve", &a, 0);
            approve["report_id"] = json!("after-submit");
            approve["report_revision"] = json!(1);
            let vote = e.post("assigner", REVIEW, &approve);
            r11_evidence(&e, &a, "checks");
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, None);
                }
                let sub = e.post("assigner", REVIEW, &req);
                let current = replay(&e, claim.clone())["counts_for_current_judgment"].clone();
                let j = judge(&e, &format!("after-{pass}"), "01-01");
                assert_eq!((sub.0, j.0), (200, 201), "{sub:?} {j:?}");
                let n = changes(&e);
                let v = flags(&e);
                let valid = vote.1["approved_head"] == a;
                println!(
                    "P07 R49-1 tag={tag} path={path} pass={pass} changes={n} violations={v} current={current} approved={valid} judgment={} replay={}",
                    j.1["outcome"], sub.0
                );
                assert_eq!(
                    (n, v, current, valid, j.1["outcome"].clone()),
                    if away {
                        (1, 1, json!(false), false, json!("not_accepted"))
                    } else {
                        (0, 0, json!(true), true, json!("accepted"))
                    },
                    "{vote:?} {sent:?}"
                );
                assert_eq!(retired(&e), 0);
            }
        }
    }
}

fn checks() -> (
    ieo_coord::github_write::Config,
    tempfile::TempDir,
    tiny_http::Server,
) {
    let dir = tempfile::tempdir().unwrap();
    let api = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let cfg = ieo_coord::github_write::Config::loopback(
        api.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/build","fixture/check"]}}),
        dir.path().to_path_buf(),
    );
    (cfg, dir, api)
}

fn successor(e: &Env, case: &str, pass: u64, allow: bool) {
    let got = r13_next(e, false);
    println!("P07 R49-{case} pass={pass} next={}", got.0);
    assert_eq!(got.0, expected(pass, allow), "{got:?}");
    if !allow {
        r17_prerequisite_denied(got);
    }
    issued_once(e, allow);
}

#[test]
fn p07_r49_2_first_guard_elsewhere_is_not_a_transfer() {
    let (cfg, _dir, _api) = checks();
    for unrelated in [false, true] {
        for late in [false, true] {
            let Some(mut e) = start_with_github(Some(cfg.clone())) else {
                return;
            };
            r18_plan(&e, false);
            if unrelated {
                let got = assign(&e, "guardrail", "G3", 0, "01-03", SHA3, Value::Null);
                assert_eq!(got.0, 201, "{got:?}");
            }
            external_evidence(&e, "configured");
            let accept = |e: &Env| {
                let got = judge(e, "first", "01-01");
                assert_eq!(got.1["outcome"], "accepted", "{got:?}");
            };
            if late {
                accept(&e);
            }
            opinion(&e, "q-no", "q", "changes_requested");
            opinion(&e, "q-clear", "q", "dismissed");
            if !late {
                accept(&e);
            }
            let case = format!("2 unrelated={unrelated} late={late}");
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, Some(&cfg));
                }
                successor(&e, &case, pass, !late);
            }
        }
    }
}

fn prior_record(e: &Env) -> (Value, Value) {
    let row=e.db().query_one("SELECT j.facts,v.subject FROM judgments j JOIN history v ON v.action='verdict.recorded' AND v.subject->>'judgment_id'=j.judgment_id WHERE j.outcome='accepted' AND j.judgment_id='prior-external'",&[]).unwrap();
    (row.get(0), row.get(1))
}

#[test]
fn p07_r49_3_old_external_verdict_keeps_original_pr() {
    let (cfg, _dir, _api) = checks();
    for legacy in [false, true] {
        for kind in ["same", "withdrawn", "plain", "other"] {
            let config = (kind != "plain").then_some(cfg.clone());
            let Some(mut e) = start_with_github(config.clone()) else {
                return;
            };
            if !legacy || !old(&mut e, "EXTERNALPR") {
                r18_plan(&e, false);
                external_evidence(&e, "configured");
                let got = judge(&e, "prior-external", "01-01");
                assert_eq!(got.1["outcome"], "accepted", "{got:?}");
                if legacy {
                    legacy_shape(
                        &e,
                        "history",
                        "UPDATE history SET subject=subject-'external_pr'-'review_cut'-'approval_seq'-'repo_id'-'sprint_id' WHERE action='verdict.recorded'",
                        &[],
                    );
                }
            }
            let original = prior_record(&e);
            assert_eq!(
                original.1["external_pr"].as_i64(),
                (!legacy && config.is_some()).then_some(7)
            );
            if legacy {
                restart(&mut e, config.as_ref());
            }
            let (pr, reviewer, state) = match kind {
                "same" => (7, "q", "changes_requested"),
                "withdrawn" => (7, "peer", "dismissed"),
                _ => (8, "q", "changes_requested"),
            };
            let r = evidence(
                &e,
                "later",
                "review",
                json!({"sha":SHA1,"pull_request":pr,"reviewer":reviewer,"author":"dev","state":state,"source_ref":"later"}),
            );
            assert_eq!(r.0, 201, "{r:?}");
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, config.as_ref());
                }
                let got = judge(&e, "prior-external", "01-01");
                assert_eq!(got.0, 200, "{got:?}");
                assert_eq!(got.1["outcome"], "accepted");
                assert_eq!(got.1["facts"], original.0);
                assert_eq!(prior_record(&e), original);
                assert_eq!(count(&e, "SELECT count(*) FROM judgments"), 1);
                successor(
                    &e,
                    &format!("3 legacy={legacy} kind={kind}"),
                    pass,
                    kind == "other",
                );
            }
        }
    }
}

#[path = "r50.rs"]
mod r50;
