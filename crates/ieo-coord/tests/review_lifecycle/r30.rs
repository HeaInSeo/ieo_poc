//! P07 R30. Match actual arrival order, historical ownership intervals
//! and PR observation order across fresh and upgraded databases.
use super::*;

#[test]
fn p07_r30_1_report_before_delayed_departure() {
    for first in [true, false] {
        let Some(mut e) = start() else { return };
        r18_plan(&e, false);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        full_evidence(&e, SHA1, "all");
        r18_review(&e, "ext", SHA1, "approved", false);
        assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
        register_other(&e);
        let reject = || {
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("objection", "G1", 0, SHA1, 1, true),
            )
        };
        if first {
            let mut barrier = e.db();
            barrier.batch_execute("BEGIN; SELECT pg_advisory_xact_lock(hashtextextended('scope:repo-a:development',0))").unwrap();
            std::thread::scope(|scope| {
                let waiter = scope.spawn(|| r19_branch(&e, "away", SHA2));
                let start = std::time::Instant::now();
                while !barrier.query_one("SELECT EXISTS(SELECT FROM pg_locks WHERE NOT granted AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",&[]).unwrap().get::<_,bool>(0) {
     assert!(!waiter.is_finished() && start.elapsed().as_secs()<5);
     std::thread::sleep(std::time::Duration::from_millis(5));
    }
                let sent = reject();
                barrier.batch_execute("COMMIT").unwrap();
                waiter.join().unwrap();
                assert_eq!(sent.1["disposition"], "current", "{sent:?}");
            });
        } else {
            r19_branch(&e, "away", SHA2);
            assert_eq!(reject().1["disposition"], "preserved_late");
        }
        r19_branch(&e, "return", SHA1);
        let order=e.db().query_one("SELECT c.seq<r.seq,c.at>r.at FROM history c,history r WHERE c.action='claim.stored' AND c.subject->>'event_id'='objection' AND r.action='review.guardrail_retired'",&[]).unwrap();
        assert_eq!(order.get::<_, bool>(0), first);
        if first {
            assert!(order.get::<_, bool>(1));
        }
        for pass in 0..2 {
            if pass == 1 {
                restart(&mut e, None);
            }
            for cross in [true, false] {
                let got = next_repo(&e, cross);
                println!(
                    "P07 R30-1 claim_first={first} pass={pass} cross={cross} next={}",
                    got.0
                );
                assert_eq!(got.0, expected(pass, !first), "{got:?}");
            }
            if first {
                for table in ["assignments", "task_attempts"] {
                    assert_eq!(
                        count(
                            &e,
                            &format!(
                                "SELECT count(*) FROM {table} WHERE task_id IN ('01-02','00-02')"
                            )
                        ),
                        0
                    );
                }
            }
        }
        if first {
            assert_eq!(judge(&e, "after-dispute", "01-01").1["outcome"], "accepted");
            for cross in [true, false] {
                assert_eq!(next_repo(&e, cross).0, 201);
            }
        }
    }
}

fn queue_swap(e: &Env, id: &str, a: &str) -> (u16, Value) {
    e.post(
        "gr-a",
        "/v0/agent/repro-requests",
        &json!({"request_id":id,"repo_id":"repo-a",
    "assignment_id":"G2","generation":0,"target_sha":a,"bundle_digest":"a".repeat(64),
    "command":["fixture"],"expected":"fixture"}),
    )
}

fn make_swap(e: &Env, recovered: bool, opened: bool, second: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    if opened {
        r19_open(e);
    }
    submit(e, 0, SHA1);
    if opened {
        r11_develop(e, 1, SHA1);
    }
    let (head, correction, generation) = if second {
        assert_eq!(r10_verdict(e, "no-a", SHA1, 0, true)["phase"], "Correction");
        r11_develop(e, 1, SHA2);
        assert_eq!(r19_guard(e, 1, SHA2).0, 201);
        submit(e, 1, SHA2);
        r11_develop(e, 2, SHA2);
        (SHA2, SHA3, 2)
    } else {
        (SHA1, SHA2, u64::from(opened))
    };
    // Keep the original ordering in the timeout fixture. In the old
    // schema the developer at submission is located by issued_at.
    for (table, sql) in [
        (
            "assignments",
            "UPDATE assignments SET issued_at=issued_at-interval '61 minutes'",
        ),
        ("history", "UPDATE history SET at=at-interval '61 minutes'"),
    ] {
        legacy_shape(e, table, sql, &[]);
    }
    if opened || second {
        legacy_shape(
            e,
            "review_transitions",
            "UPDATE review_transitions SET recorded_at=recorded_at-interval '61 minutes'",
            &[],
        );
    } else {
        age_all_reviews(e);
    }
    assert_eq!(
        e.post(
            "assigner",
            REVIEW,
            &r10_event("expire", "timeout", head, u64::from(second))
        )
        .1["replacement_candidate"],
        true
    );
    let issue = assign(e, "guardrail", "G2", 0, "01-01", head, json!(null));
    assert_eq!(issue.0, 201, "{issue:?}");
    assert_eq!(queue_swap(e, "waiting-swap", head).0, 202);
    let claim = r10_claim("claim-swap", "G2", 0, head, 1, true);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut evt = r10_event("reject-swap", "reject", head, 0);
    evt["assignment_id"] = json!("G2");
    evt["report_id"] = json!("claim-swap");
    evt["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", REVIEW, &evt).1["phase"], "Correction");
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
        &[],
    );
    let intent = json!({"repository":"example/fixture","branch":"p07","merge":false,"candidate":{
                "assignment_id":"D1","generation":generation,"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":correction}});
    let mut result = json!({"outcome":"pushed","head_sha":correction});
    if recovered {
        result["reconciled"] = json!(true);
    }
    e.db()
        .execute(
            "INSERT INTO github_write_intents VALUES ('repo-a','legacy-push',7,'dev-a',$1,$2)",
            &[&intent, &result],
        )
        .unwrap();
}

#[test]
fn p07_r30_2_replacement_correction() {
    check_swap(false);
}

fn check_swap(opened: bool) {
    let (case, modes) = if opened {
        ("R36-4", ["OPENSWAP", "OPENSWAPLOST"])
    } else {
        ("R30-2", ["SWAPFIX", "SWAPLOST"])
    };
    swap_cases(case, modes, opened, false);
}
fn swap_cases(case: &str, modes: [&str; 2], opened: bool, second: bool) {
    for (mode, lost) in modes.into_iter().zip([false, true]) {
        let Some(mut e) = start() else { return };
        if !old(&mut e, mode) {
            make_swap(&e, lost, opened, second);
        }
        for pass in 0..2 {
            restart(&mut e, None);
            let row=e.db().query_one("SELECT a.target_sha,i.result FROM assignments a CROSS JOIN github_write_intents i WHERE a.assignment_id='D1' AND a.generation=$1 AND i.request_id='legacy-push'",&[&i64::from(second)]).unwrap();
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM history WHERE action='review.branch_bound' AND subject->>'branch_ref'='refs/heads/p07'"
                ),
                1
            );
            let a = row.get::<_, &str>(0);
            assert_eq!(row.get::<_, Value>(1)["reconciled"] == true, lost);
            if second {
                assert_eq!(count(&e,"SELECT count(*) FROM review_transitions s CROSS JOIN assignments a CROSS JOIN review_transitions r
                  WHERE s.event_id='start-1' AND a.assignment_id='D1' AND a.generation=2 AND r.request->>'action'='replace'
                  AND s.recorded_at<a.issued_at AND a.issued_at<r.recorded_at AND s.request->>'head_sha'=a.target_sha"),1);
            }
            let send = |id| {
                e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim(id, "G2", 0, a, 1, true),
                )
                .1
            };
            let current = send("claim-swap")["counts_for_current_judgment"].clone();
            let late = send("new-swap")["disposition"].clone();
            let queue = queue_swap(&e, "queue-swap", a);
            println!(
                "P07 {case} mode={mode} pass={pass} current={current} late={late} queue={}",
                queue.0
            );
            assert_eq!(
                (current, late, queue.0, flags(&e)),
                (json!(false), json!("preserved_late"), 409, 0)
            );
            if second {
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND seq>(SELECT seq FROM review_transitions WHERE event_id='start-1')"
                    ),
                    1
                );
            }
            for action in ["replace", "development_changed"] {
                if second && action == "development_changed" {
                    continue;
                }
                assert_eq!(
                    count(
                        &e,
                        &format!(
                            "SELECT count(*) FROM review_transitions WHERE request->>'action'='{action}'"
                        )
                    ),
                    1
                );
            }
            let temp = tempfile::tempdir().unwrap();
            let runner = ieo_supervisor::repro::Runner::new(
                temp.path(),
                temp.path(),
                temp.path(),
                format!("sha256:{}", "1".repeat(64)),
            )
            .unwrap();
            ieo_coord::repro::tick(&mut e.db(), "repo-a", &runner).unwrap();
            assert_eq!(
                queue_swap(&e, "waiting-swap", a).1["state"],
                "rejected_stale_generation"
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM repro_requests WHERE run_key IS NOT NULL"
                ),
                0
            );
        }
    }
}

fn transfer(e: &Env) -> (u16, Value) {
    assign(
        e,
        "guardrail",
        "G3",
        0,
        "01-03",
        SHA3,
        json!({"assignment_id":"G1","generation":0}),
    )
}
fn accepted(e: &Env, early: bool) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    r10_verdict(e, "pass", SHA1, 0, false);
    r11_evidence(e, SHA1, "all");
    if early {
        r18_review(e, "early", SHA1, "changes_requested", true);
        r18_review(e, "early-clear", SHA1, "dismissed", true);
    }
    assert_eq!(judge(e, "prior", "01-01").1["outcome"], "accepted");
}
#[test]
fn p07_r30_3_preserve_rejudgment_owner() {
    for mode in ["live", "dismissed", "early", "other"] {
        let Some(mut e) = start() else { return };
        accepted(&e, mode == "early");
        if mode == "other" {
            for (key, pr, sha) in [("unrelated", 8, SHA1), ("different", 7, SHA2)] {
                assert_eq!(evidence(&e,key,"review",json!({"sha":sha,"pull_request":pr,"reviewer":"peer","author":"dev","state":"changes_requested","source_ref":key})).0,201);
            }
        }
        if matches!(mode, "live" | "dismissed") {
            r18_review(&e, "dispute", SHA1, "changes_requested", true);
            if mode == "dismissed" {
                r18_review(&e, "dismiss", SHA1, "dismissed", true);
            }
            for pass in 0..2 {
                if pass == 1 {
                    restart(&mut e, None);
                }
                r17_prerequisite_denied(next_repo(&e, false));
                let got = transfer(&e);
                println!("P07 R30-3 mode={mode} pass={pass} transfer={}", got.0);
                assert_eq!(got.0, 409, "{got:?}");
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM task_attempts WHERE task_id='01-03'"
                    ),
                    0
                );
                assert_eq!(
                    count(&e, "SELECT count(*) FROM assignments WHERE task_id='01-03'"),
                    0
                );
            }
            if mode == "live" {
                r18_review(&e, "dismiss", SHA1, "dismissed", true);
            }
            assert_eq!(judge(&e, "fresh", "01-01").1["outcome"], "accepted");
        }
        let got = transfer(&e);
        restart(&mut e, None);
        let replay = transfer(&e);
        println!(
            "P07 R30-3 mode={mode} accepted={} replay={}",
            got.0, replay.0
        );
        assert_eq!((got.0, replay.0), (201, 200), "{got:?}");
    }
}

fn return_to_work(e: &Env, release: bool, after: bool) {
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
    if !after {
        turn(e);
    }
    let got=e.post("assigner","/v0/coordinator/assignments",&json!({"repo_id":"repo-a","role":"development","assignment_id":"D4","generation":0,"task_id":"01-01","target_sha":SHA1,"expected_current":{"assignment_id":"D3","generation":0},"branch_ref":"refs/heads/p07","sprint_id":"POC-01","sprint_revision":5}));
    assert_eq!(got.0, 201, "{got:?}");
    if after {
        turn(e);
    }
    if release {
        assert_eq!(
            assign(
                e,
                "development",
                "D5",
                0,
                "01-03",
                SHA3,
                json!({"assignment_id":"D4","generation":0})
            )
            .0,
            201
        );
    }
}
#[test]
fn p07_r30_4_preserve_original_handoff_cut() {
    for (mode, release) in [("BACK", false), ("RELEASE", true)] {
        for legacy in [true, false] {
            let Some(mut e) = start() else { return };
            let restored = legacy && old(&mut e, mode);
            if !restored {
                return_to_work(&e, release, false);
            }
            for pass in 0..2 {
                if legacy || pass == 1 {
                    restart(&mut e, None);
                }
                let prior = if release { "D5" } else { "D4" };
                let got = assign(
                    &e,
                    "development",
                    "D2",
                    0,
                    "01-02",
                    SHA2,
                    json!({"assignment_id":prior,"generation":0}),
                );
                let changes = count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
                );
                println!(
                    "P07 R30-4 mode={mode} legacy={legacy} pass={pass} changes={changes} next={}",
                    got.0
                );
                assert_eq!(
                    (got.0, changes, flags(&e)),
                    (expected(pass, true), 0, 0),
                    "{got:?}"
                );
                issued_once(&e, true);
            }
        }
    }
}

#[test]
fn p07_r30_5_direct_merge_reads() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for mode in ["405", "body", "lost", "conflict"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        r18_plan(&e, false);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        submit(&e, 0, SHA1);
        r10_verdict(&e, "pass", SHA1, 0, false);
        r11_evidence(&e, SHA1, "all");
        let got = std::thread::scope(|scope| {
            let job = scope.spawn(|| merge(&e, "merge-r30", 0, SHA1));
            let get = api
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap()
                .unwrap();
            assert_eq!(get.method(), &tiny_http::Method::Get);
            get.respond(tiny_http::Response::from_string(json!({"state":"open","number":7,"head":{"sha":SHA1,"ref":"p07","repo":{"full_name":"example/fixture"}},"base":{"ref":"main","repo":{"full_name":"example/fixture"}}}).to_string())).unwrap();
            let put = api
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap()
                .unwrap();
            assert_eq!(put.method(), &tiny_http::Method::Put);
            assert!(put.url().ends_with("/pulls/7/merge"));
            if mode == "lost" {
                drop(put);
            } else {
                let code = match mode {
                    "405" => 405u16,
                    "body" => 200,
                    _ => 409,
                };
                put.respond(
                    tiny_http::Response::from_string(json!({"merged":false}).to_string())
                        .with_status_code(code),
                )
                .unwrap();
            }
            job.join().unwrap()
        });
        assert_eq!(got.0, if mode == "lost" { 502 } else { 409 }, "{got:?}");
        restart(&mut e, Some(&cfg));
        let heads:Vec<Option<String>>=e.db().query("SELECT subject->>'head_sha' FROM history WHERE action='review.remote_head' ORDER BY seq",&[]).unwrap().iter().map(|r|r.get(0)).collect();
        println!(
            "P07 R30-5 mode={mode} reads={} flags={}",
            heads.len(),
            flags(&e)
        );
        let mut wanted = vec![Some(SHA1.to_string())];
        if mode == "conflict" {
            wanted.push(None);
        }
        assert_eq!(heads, wanted);
        assert_eq!(flags(&e), i64::from(mode == "conflict"));
        if matches!(mode, "405" | "body") {
            assert_eq!(
                r10_verdict(&e, "withdraw", SHA1, 0, true)["phase"],
                "Correction"
            );
            r11_develop(&e, 1, SHA2);
            let prev = json!({"assignment_id":"G1","generation":0});
            let issue = |e: &Env| assign(e, "guardrail", "G1", 1, "01-01", SHA2, prev.clone());
            let absent = issue(&e);
            assert_eq!(absent.0, 409, "{absent:?}");
            r19_branch(&e, "fresh", SHA2);
            let ok = issue(&e);
            assert_eq!(ok.0, 201, "{ok:?}");
            submit(&e, 1, SHA2);
            println!("P07 R30-5 mode={mode} local={} remote={}", absent.0, ok.0);
        }
        assert!(api.try_recv().unwrap().is_none());
    }
}

#[test]
fn p07_r30_6_first_binding_after_shared_push() {
    for phase in [
        "deferred-bind",
        "deferred-bind-recovery",
        "deferred-bind-before",
        "deferred-bind-before-recovery",
        "deferred-bind-same",
        "deferred-bind-mismatch",
    ] {
        push_sequence(PushCase::Shared(phase));
    }
}

fn legacy_rejections(e: &Env, tag: &str) {
    let digest = r16_fourth(e, false);
    assert_eq!(r16_checkpoint(e, &digest, 3, R16_LAST, true).0, 201);
    assert_eq!(
        r10_verdict(e, "blocked", R16_LAST, 3, true)["phase"],
        "Blocked"
    );
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'evidence_cut' WHERE action='assignment.issued'",
        &[],
    );
    for (generation, sha) in [(0, SHA1), (3, R16_LAST)] {
        if (tag == "FINALFAIL" && generation == 0) || (tag == "FIRSTFAIL" && generation == 3) {
            continue;
        }
        for (suffix, value) in [("away", SHA2), ("back", sha)] {
            let key = format!("{suffix}-{generation}");
            assert_eq!(e.db().execute("INSERT INTO evidence(repo_id,evidence_id,kind,sha,body,ingested_by,stored_at)
    SELECT 'repo-a',$1,'branch_head',$2,$3,'fixture',recorded_at FROM review_transitions WHERE request->>'action'='submit' AND request->>'generation'=$4",
   &[&key,&value,&json!({"ref":"refs/heads/p07","sha":value,"source_ref":key}),&generation.to_string()]).unwrap(),1);
        }
    }
}
#[test]
fn p07_r30_7_rejection_report_lifetime() {
    for mode in ["FINALFAIL", "FIRSTFAIL", "BOTHFAIL"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, mode) {
            legacy_rejections(&e, mode);
        }
        let final_lost = mode != "FIRSTFAIL";
        for pass in 0..2 {
            restart(&mut e, None);
            let replay = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("claim-blocked", "G1", 3, R16_LAST, 1, true),
            );
            let current = replay.1["counts_for_current_judgment"].clone();
            assert_eq!(replay.0, 200, "{replay:?}");
            println!(
                "P07 R30-7 mode={mode} pass={pass} current={current} violations={}",
                flags(&e)
            );
            assert_eq!(current, !final_lost);
            if final_lost {
                let late = e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("late-ok", "G1", 3, R16_LAST, 1, false),
                );
                assert_eq!(late.1["disposition"], "preserved_late", "{late:?}");
            }
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:blocked'"
                ),
                1
            );
            let mut evt = r10_event("blocked", "reject", R16_LAST, 3);
            evt["report_id"] = json!("claim-blocked");
            evt["report_revision"] = json!(1);
            let receipt = e.post("assigner", REVIEW, &evt);
            assert_eq!(
                (receipt.0, receipt.1["phase"].clone()),
                (200, json!("Blocked"))
            );
        }
        let got = r16_next(&e, true, false);
        assert_eq!(got.0, 201, "{got:?}");
        restart(&mut e, None);
        assert_eq!(r16_next(&e, true, false).0, 200);
        assert_eq!(handoffs(&e), 1);
    }
}

#[path = "r31.rs"]
pub(crate) mod r31;
