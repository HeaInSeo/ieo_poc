//! P07 R46. The upgrade suite uses real legacy HTTP databases.
//! A single checkout recreates just the receipts and queue timestamps.
use super::*;

fn ordered_push(e: &Env, tag: &str, a: &str, push: impl FnOnce(&str, &str, u64, u64)) {
    x_plan(e);
    let named = !tag.starts_with("PR");
    let unbound = |id: &str, expected: Value| {
        let r = assign(e, "development", id, 0, "01-01", a, expected);
        assert_eq!(r.0, 201, "{r:?}");
    };
    if named {
        r11_develop(e, 0, a);
    } else if tag.starts_with("PRPAST") {
        let r = e.post(
            "assigner",
            "/v0/coordinator/assignments",
            &json!({
               "repo_id":"repo-a","role":"development","assignment_id":"D0","generation":0,
               "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":a,
               "expected_current":null,"branch_ref":"refs/heads/other"
            }),
        );
        assert_eq!(r.0, 201, "{r:?}");
        unbound("D1", json!({"assignment_id":"D0","generation":0}));
    } else {
        unbound("D1", Value::Null);
    }
    let open_x = |id: &str| {
        let mut open = r10_event("open-x", "open", a, 0);
        open["assignment_id"] = json!(id);
        let r = e.post("assigner", REVIEW, &open);
        assert_eq!(r.0, 201, "{r:?}");
    };
    if !matches!(tag, "SHAREWAIT" | "PRLATE") {
        open_x("D1");
    }
    let guard = || {
        let issued = r19_guard(e, 0, a);
        assert_eq!(issued.0, 201, "{tag} {issued:?}");
        let c = e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("early", "G1", 0, a, 1, false),
        );
        assert_eq!(c.0, 202, "{c:?}");
    };
    let approve = || {
        let mut ok = r10_event("yes", "approve", a, 0);
        ok["report_id"] = json!("early");
        ok["report_revision"] = json!(1);
        let r = e.post("assigner", REVIEW, &ok);
        assert_eq!(r.1["approved_head"], a, "{r:?}");
    };
    let before = matches!(
        tag,
        "INBEFORE" | "PRBEFORE" | "PRPASTBEFORE" | "PRNEW" | "PRFIRST"
    );
    let cross = matches!(tag, "XBOTH" | "XREF");
    if !before {
        guard();
    }
    if tag.starts_with("IN") {
        r11_develop(e, 1, a);
        push("01-01", "D1", 1, 7);
        if before {
            guard();
        }
        submit(e, 0, a);
        approve();
        return;
    }
    let y = || {
        dev(
            e,
            "D2",
            "01-02",
            json!({"assignment_id":"D1","generation":0}),
            a,
        )
    };
    if named && !cross {
        submit(e, 0, a);
        y();
        legacy_shape(
            e,
            "assignments",
            "UPDATE assignments SET issued_at=(SELECT recorded_at-interval '1 microsecond' FROM review_transitions WHERE request->>'action'='submit') WHERE assignment_id='D2'",
            &[],
        );
        legacy_shape(
            e,
            "history",
            "UPDATE history SET at=(SELECT issued_at FROM assignments WHERE assignment_id='D2') WHERE action='assignment.issued' AND subject->>'assignment_id'='D2'",
            &[],
        );
    } else {
        y();
    }
    let pr = if matches!(tag, "SHAREOPEN" | "PRDIFF" | "XREF") {
        8
    } else {
        7
    };
    let mut open = r10_event("open-y", "open", a, 0);
    open["task_id"] = json!("01-02");
    open["assignment_id"] = json!("D2");
    open["pull_request"] = json!(pr);
    let r = e.post("assigner", REVIEW, &open);
    assert_eq!(r.0, 201, "{r:?}");
    push("01-02", "D2", 0, pr);
    let back = json!({"assignment_id":"D2","generation":0});
    if named {
        dev(e, "D4", "01-01", back, a);
        if cross {
            submit(e, 0, a);
        }
        approve();
    } else {
        unbound("D4", back);
        if tag == "PRLATE" {
            open_x("D4");
        }
        if before && tag != "PRNEW" {
            guard();
        }
    }
}

fn import_push(e: &mut Env, tag: &str) -> String {
    if !old(e, tag) {
        ordered_push(e, tag, SHA1, |task, aid, n, pr| {
            let req = json!({"branch":"p07","merge":false,"repository":"example/fixture",
                "candidate":{"repo_id":"repo-a","sprint_id":"POC-01","task_id":task,
                "assignment_id":aid,"generation":n,"pull_request":pr,"head_sha":SHA2}});
            let pushed = json!({"outcome":"pushed","head_sha":SHA2});
            e.db().execute("INSERT INTO github_write_intents VALUES('repo-a','shared-branch',$1,'dev-a',$2,$3)",&[&(pr as i64),&req,&pushed]).unwrap();
        });
        no_old_cursors(e);
        legacy_shape(
            e,
            "history",
            "UPDATE history SET subject=subject-'departing_branch' WHERE action='assignment.issued'",
            &[],
        );
    }
    e.db().query_one("SELECT a.target_sha FROM assignments a CROSS JOIN github_write_intents w
        WHERE a.assignment_id='D1' AND a.generation=0 AND w.result->>'outcome'='pushed' AND w.request->>'branch'='p07'
        AND w.result->>'head_sha'<>a.target_sha AND NOT EXISTS (SELECT FROM evidence WHERE kind='branch_head' AND sha=w.result->>'head_sha')",&[]).unwrap().get(0)
}

#[test]
fn p07_r46_1_writer_phase_bounds_pre_submission() {
    submitted_history(&["INPRE", "INBEFORE"]);
}
#[test]
fn p07_r46_2_shared_writer_waited_on_submission() {
    submitted_history(&["SHAREWAIT", "SHAREOPEN"]);
}

fn submitted_history(tags: &[&str]) {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for &tag in tags {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        let a = import_push(&mut e, tag);
        let shared = tag.starts_with("SHARE");
        let good = tag == "INBEFORE";
        if shared {
            assert_eq!(count(&e,"SELECT count(*) FROM assignments d CROSS JOIN review_transitions s JOIN review_transitions o ON s.seq<o.seq
                WHERE d.assignment_id='D2' AND d.issued_at<s.recorded_at AND s.event_id='start-0' AND o.event_id='open-y'
                AND s.response->>'outcome'='recorded' AND o.response->>'outcome'='recorded'"),1);
        } else {
            assert_eq!(count(&e,"SELECT count(*) FROM history v JOIN history d ON d.seq>v.seq
                WHERE v.action='claim.stored' AND v.subject->>'event_id'='early' AND d.action='assignment.issued'
                AND d.subject->>'assignment_id'='D1' AND d.subject->>'generation'='1'"),i64::from(!good));
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='approve' AND request->>'report_id'='early' AND response->>'outcome'='recorded'"
                ),
                1
            );
        }
        for pass in 0..3 {
            restart(&mut e, Some(&cfg));
            let pre = count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'pre_submission'='true'",
            );
            let v = flags(&e);
            if pass == 0 {
                r19_branch(&e, "back-a", &a);
                r11_evidence(&e, &a, "checks");
            }
            let current=replay(&e,r10_claim("early","G1",0,&a,1,false))["counts_for_current_judgment"].clone();
            let q = r16_queue(&e, &format!("r46-repro-{pass}"), 0, &a).0;
            let j = judge(&e, &format!("check-{pass}"), "01-01").1["outcome"].clone();
            let m = if shared {
                publication(&e, &api, &a, 0).0
            } else {
                remote(&e, &api, "merge-x", 1, &a, 200)
            };
            let writes = count(
                &e,
                "SELECT count(*) FROM github_write_intents WHERE request->'merge'='true'",
            );
            let case = if shared { 2 } else { 1 };
            println!(
                "P07 R46-{case} tag={tag} pass={pass} pre={pre} violations={v} current={current} queue={q} judgment={j} merge={m:?} writes={writes}"
            );
            assert_eq!(
                (pre, v, current, q, j, m, writes),
                if good {
                    (
                        0,
                        0,
                        json!(true),
                        202,
                        json!("accepted"),
                        (200, if pass == 0 { 2 } else { 0 }),
                        1,
                    )
                } else {
                    (
                        i64::from(!shared),
                        i64::from(shared),
                        json!(false),
                        409,
                        json!("not_accepted"),
                        (409, 0),
                        0,
                    )
                }
            );
        }
        if tag == "INPRE" {
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("stop", "invalidate", &a, 0))
                    .0,
                201
            );
            restart(&mut e, Some(&cfg));
            assert_eq!(
                assign(&e, "guardrail", "G1", 1, "01-01", &a, Value::Null).0,
                201
            );
            assert_eq!(
                e.post("assigner", REVIEW, &r10_event("again", "reassign", &a, 1))
                    .0,
                201
            );
            assert_eq!(r10_verdict(&e, "fresh", &a, 1, false)["approved_head"], a);
            restart(&mut e, Some(&cfg));
            assert_eq!(judge(&e, "new-review", "01-01").1["outcome"], "accepted");
            assert_eq!(remote(&e, &api, "new-merge", 1, &a, 200), (200, 2));
            assert_eq!(flags(&e), 0);
        }
    }
}

fn check_unbound(e: &mut Env, tag: &str, a: &str, live: bool) {
    let stale = tag == "PRONLY";
    for pass in 0..3 {
        if !live || pass != 0 {
            restart(e, None);
        }
        assert_eq!(
            count(
                e,
                "SELECT count(*) FROM history WHERE action='review.branch_bound' AND subject->>'task_id'='01-01'"
            ),
            0
        );
        if tag == "PRBEFORE" && !live && pass == 0 {
            // Match the live control: observe the return to A first.
            // r47 separately tests the prior mismatch on both paths.
            r19_branch(e, "before-guard", a);
        }
        let current =
            replay(e, r10_claim("early", "G1", 0, a, 1, false))["counts_for_current_judgment"]
                .clone();
        let q = r16_queue(e, &format!("r46-repro-{pass}"), 0, a).0;
        let sub = e
            .post("assigner", REVIEW, &r10_event("prior", "submit", a, 0))
            .0;
        let (r, v) = (retired(e), flags(e));
        println!(
            "P07 R46-3 tag={tag} live={live} pass={pass} retired={r} violations={v} current={current} queue={q} submit={sub}"
        );
        assert_eq!(
            (r, v, current, q, sub),
            if stale {
                (1, 0, json!(false), 409, 409)
            } else {
                (0, 0, json!(true), 202, if pass == 0 { 201 } else { 200 })
            }
        );
    }
}

#[test]
fn p07_r46_3_pr_identity_before_branch_binding() {
    if base_config().is_none() {
        return;
    }
    for tag in ["PRONLY", "PRDIFF", "PRBEFORE", "PRLATE"] {
        live_push(tag);
        let mut e = start().unwrap();
        let a = import_push(&mut e, tag);
        check_unbound(&mut e, tag, &a, false);
    }
}

fn live_push(tag: &str) {
    live_push_case(tag, false, |_, _| {}, |e, a| check_unbound(e, tag, a, true));
}

fn live_push_case(
    tag: &str,
    same: bool,
    before: impl Fn(&Env, &str),
    finish: impl FnOnce(&mut Env, &str),
) {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("dev");
    let remote = dir.path().join("remote");
    for p in [&repo, &remote] {
        std::fs::create_dir(p).unwrap();
    }
    fixture_git(&repo, &["init", "-b", "p07"]);
    fixture_git(&remote, &["init", "--bare"]);
    let commit = |label: &str| {
        fixture_git(&repo, &["commit", "--allow-empty", "-m", label]);
        fixture_git(&repo, &["rev-parse", "HEAD"])
    };
    let a = commit("original");
    fixture_git(
        &repo,
        &["push", remote.to_str().unwrap(), "HEAD:refs/heads/p07"],
    );
    let b = if same { a.clone() } else { commit("first") };

    let token = dir.path().join("fixture");
    let bundle = dir.path().join("candidate.bundle");
    std::fs::write(&token, "fixture").unwrap();
    fixture_git(
        &repo,
        &["bundle", "create", bundle.to_str().unwrap(), "HEAD"],
    );
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let config = ieo_coord::github_write::Config::loopback(
        server.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","push_token_file":token,
        "push_bundle_file":bundle,"merge_token_file":token,"required_checks":["fixture/check"]}}),
        remote.clone(),
    );
    let mut e = start_with_github(Some(config.clone())).unwrap();

    ordered_push(&e, tag, &a, |task, aid, n, pr| {
        before(&e, &a);
        let got =
            std::thread::scope(|scope| {
                let send =
                    scope.spawn(|| {
                        e.post_k("dev-a","/v0/coordinator/github/push","shared-branch",
                &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":task,"head_sha":b,
                "pull_request":pr,"assignment_id":aid,"generation":n}))
                    });
                while !send.is_finished() {
                    if let Some(req) = server
                        .recv_timeout(std::time::Duration::from_millis(20))
                        .unwrap()
                    {
                        assert_eq!(req.method(), &tiny_http::Method::Get);
                        req.respond(tiny_http::Response::from_string(
                            json!({"number":pr,"state":"open",
                    "head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":a},
                    "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}})
                            .to_string(),
                        ))
                        .unwrap();
                    }
                }
                send.join().unwrap()
            });
        assert_eq!(got.0, 200, "{got:?}");
        assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), b);
        if !same && matches!(tag, "PRBEFORE" | "PRPASTBEFORE") {
            // A PR-only live observation also holds fresh assignments
            // until the remote has returned. Check that separate gate.
            let denied = r19_guard(&e, 0, &a);
            if tag == "PRPASTBEFORE" {
                println!("P07 R51-2 preissue mismatch={}", denied.0);
            }
            assert_eq!(denied.0, 409, "{denied:?}");
            assert_eq!(denied.1["rejections"][0]["code"], "REVIEW_HEAD_MISMATCH");
            fixture_git(&remote, &["update-ref", "refs/heads/p07", &a, &b]);
            let back = fixture_git(&remote, &["rev-parse", "refs/heads/p07"]);
            assert_eq!(back, a);
            r19_branch(&e, "before-guard", &back);
        }
    });

    finish(&mut e, &a);
}

#[path = "r47.rs"]
mod r47;
