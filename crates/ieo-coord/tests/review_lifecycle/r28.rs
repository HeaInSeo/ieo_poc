//! P07 R28. Restore actual previous release snapshots where available.
//! Local CI also exercises the same intervals with legacy row shapes.
use super::*;
fn split_refs(e: &Env, when: &str) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    assert_eq!(
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("first", "G1", 0, SHA1, 1, false)
        )
        .0,
        202
    );
    if when == "before" {
        turn(e);
    }
    r22_reissue(e, 1, true);
    let mut open = r10_event("open", "open", SHA1, 1);
    open["assignment_id"] = json!("D1");
    let opened = e.post("assigner", REVIEW, &open);
    assert_eq!(opened.0, 201, "{opened:?}");
    if when == "after" {
        turn(e);
    }
}

fn pre_vote(e: &Env, objection: bool) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    for n in [1, 3, 2] {
        let report = r10_claim("history", "G1", 0, SHA1, n, n == 3 && objection);
        let got = e.post("gr-a", "/v0/agent/reports", &report);
        assert_eq!(got.0, 202, "{got:?}");
    }
    full_evidence(e, SHA1, "all");
}
fn move_dev(e: &Env) {
    r11_develop(e, 1, SHA2);
    r11_develop(e, 2, SHA1);
}
fn move_guard(e: &Env) {
    let x = assign(
        e,
        "guardrail",
        "G3",
        0,
        "01-03",
        SHA3,
        json!({"assignment_id":"G1","generation":0}),
    );
    assert_eq!(x.0, 201, "{x:?}");
}
fn end_timeout(e: &Env, early: bool) {
    unbound(e);
    submit(e, 0, SHA1);
    age_all_reviews(e);
    let expired = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
    assert_eq!(expired.1["replacement_candidate"], true, "{expired:?}");
    let next = assign(e, "guardrail", "G2", 0, "01-01", SHA1, json!(null));
    assert_eq!(next.0, 201, "{next:?}");
    age_all_reviews(e);
    if early {
        turn(e);
    }
    let mut event = r10_event("last", "timeout", SHA1, 0);
    event["assignment_id"] = json!("G2");
    let stop = e.post("assigner", REVIEW, &event);
    assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
    if !early {
        turn(e);
    }
    r11_develop(e, 1, SHA1);
}
fn reversed_ids(e: &Env) {
    unbound(e);
    submit(e, 0, SHA1);
    r19_branch(e, "z-first", SHA2);
    r19_branch(e, "a-second", SHA3);
    r19_branch(e, "return", SHA1);
    r11_develop(e, 1, SHA1);
}

fn retired(e: &Env) -> i64 {
    count(
        e,
        "SELECT count(*) FROM history WHERE action='review.guardrail_retired' AND subject->>'assignment_id'='G1' AND subject->>'generation'='0'",
    )
}
fn remove_retirement(e: &Env) {
    legacy_shape(
        e,
        "history",
        "DELETE FROM history WHERE action='review.guardrail_retired'",
        &[],
    );
}
fn flags(e: &Env) -> i64 {
    count(
        e,
        "SELECT count(*) FROM review_transitions WHERE response->>'unauthorized_head_change'='true' AND request->>'action' IN ('development_changed','prior_violation')",
    )
}
#[test]
fn p07_r28_1_open_without_submission_still_retires_earlier_ref() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for legacy in [true, false] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !legacy || !old(&mut e, "OPENWAIT") {
            split_refs(&e, "before");
            if legacy {
                remove_retirement(&e);
            }
        }
        for pass in 0..2 {
            if legacy || pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            let v = retired(&e);
            let claim = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("first", "G1", 0, SHA1, 1, false),
            );
            let can = &claim.1["counts_for_current_judgment"];
            let submit_old = e.post("assigner", REVIEW, &r10_event("expired", "submit", SHA1, 0));
            let repro = r16_queue(&e, "old-review", 0, SHA1);
            let merge = remote_on(&e, &api, "old-merge", 1, SHA1, 200, "other");
            println!(
                "P07 R28-1 legacy={legacy} pass={pass} retired={v} current={can} submit={} repro={} merge={merge:?}",
                submit_old.0, repro.0
            );
            assert_eq!(
                (v, can, submit_old.0, repro.0, merge),
                (1, &json!(false), 409, 409, (409, 0))
            );
            assert_eq!(flags(&e), 0);
        }
        assert_eq!(r19_guard(&e, 1, SHA1).0, 201);
        submit(&e, 1, SHA1);
        assert_eq!(
            r10_verdict(&e, "fresh", SHA1, 1, false)["approved_head"],
            SHA1
        );
    }
}
fn prior_credit(mode: &str, allow: bool) {
    let Some(mut e) = start() else { return };
    let ext = matches!(mode, "BEFOREV" | "AFTERV");
    if !old(&mut e, mode) {
        pre_vote(&e, false);
        if ext {
            r18_review(&e, "outside", SHA1, "approved", false);
        }
        if !matches!(mode, "HONEST" | "AFTERV") {
            move_dev(&e);
            remove_retirement(&e);
        }
        let v = judge(&e, "original", "01-01");
        assert_eq!(v.1["outcome"], "accepted", "{v:?}");
        if ext {
            let objection = r10_claim("history", "G1", 0, SHA1, 3, true);
            legacy_shape(
                &e,
                "events",
                "UPDATE events SET report=$1 WHERE event_id='history' AND event_revision=3",
                &[&objection],
            );
        }
        if mode == "AFTERV" {
            move_dev(&e);
            remove_retirement(&e);
        }
        if matches!(mode, "RETMOVE" | "HONEST") {
            move_guard(&e);
        }
    }
    for pass in 1..=2 {
        restart(&mut e, None);
        let next = assign(
            &e,
            "development",
            "D2",
            0,
            "01-02",
            SHA2,
            json!({"assignment_id":"D1","generation":if mode=="HONEST"{0}else{2}}),
        );
        let attempts = count(
            &e,
            "SELECT coalesce(sum(issued),0)::bigint FROM task_attempts WHERE task_id='01-02'",
        );
        let num = count(&e, "SELECT count(*) FROM assignments WHERE task_id='01-02'");
        let n = retired(&e);
        let k = if ext { 5 } else { 2 };
        println!(
            "P07 R28-{k} mode={mode} pass={pass} retired={n} next={} attempts={attempts}",
            next.0
        );
        assert_eq!(
            next.0,
            if allow {
                if pass == 1 { 201 } else { 200 }
            } else {
                409
            },
            "{next:?}"
        );
        assert_eq!((num, attempts), (i64::from(allow), i64::from(allow)));
        assert_eq!(n, i64::from(mode != "HONEST"));
        assert_eq!(judge(&e, "original", "01-01").1["outcome"], "accepted");
    }
}
#[test]
fn p07_r28_2_transferred_owner_requires_historical_retirement() {
    for tag in ["RETMOVE", "RETSTAY", "HONEST"] {
        prior_credit(tag, tag == "HONEST");
    }
}
#[test]
fn p07_r28_5_objection_uses_effective_retirement_time() {
    prior_credit("BEFOREV", true);
    prior_credit("AFTERV", false);
}
#[test]
fn p07_r28_6_watch_old_ref_only_until_open() {
    for mode in ["OPENOK", "direct", "bound"] {
        let Some(mut e) = start() else { return };
        if mode != "OPENOK" || !old(&mut e, mode) {
            split_refs(&e, "after");
            submit(&e, 0, SHA1);
            r10_verdict(&e, "approved", SHA1, 0, false);
            if mode == "bound" {
                for (id, sha) in [("actual", SHA2), ("actual-back", SHA1)] {
                    assert_eq!(
                        evidence(
                            &e,
                            id,
                            "branch_head",
                            json!({"sha":sha,"ref":"refs/heads/other","source_ref":id})
                        )
                        .0,
                        201
                    );
                }
            }
        }
        for pass in 1..=2 {
            restart(&mut e, None);
            let current = e
                .post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("claim-approved", "G1", 0, SHA1, 1, false),
                )
                .1["counts_for_current_judgment"]
                .clone();
            let n = flags(&e);
            println!("P07 R28-6 mode={mode} pass={pass} current={current} violations={n}");
            assert_eq!(current, mode != "bound");
            assert_eq!(n, i64::from(mode == "bound"));
            assert_eq!(retired(&e), 0);
        }
    }
}
#[test]
fn p07_r28_9_observation_order_not_identifier_order() {
    for legacy in [true, false] {
        let Some(mut e) = start() else { return };
        if !legacy || !old(&mut e, "REVERSE") {
            reversed_ids(&e);
        }
        for pass in 0..=2 {
            if legacy || pass > 0 {
                restart(&mut e, None);
            }
            let row=e.db().query_one("SELECT request FROM review_transitions WHERE request->>'action'='development_changed'",&[]).unwrap();
            let v: Value = row.get(0);
            let latest: String = e
                .db()
                .query_one(
                    "SELECT sha FROM evidence WHERE kind='branch_head' ORDER BY seq DESC LIMIT 1",
                    &[],
                )
                .unwrap()
                .get(0);
            println!(
                "P07 R28-9 legacy={legacy} pass={pass} first={} latest={latest}",
                v["source"]
            );
            assert_eq!(v["source"], "branch_head:z-first");
            assert_eq!(v["head_sha"], SHA2);
            assert_eq!(latest, SHA1);
            assert_eq!(flags(&e), 1);
        }
    }
}

fn unclaimed(e: &Env, id: &str, generation: u64, sha: &str, outcome: &str) {
    let raw = checkpoint(
        9,
        generation,
        "fixture",
        json!({"role":"guardrail","assignment_id":id,"phase":"takeover",
 "session_id":"not-taken","delivery_id":"D-t-not-taken","target_sha":sha}),
    );
    ensure_delivery(e, raw.as_bytes());
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM role_deliveries WHERE delivery_id='D-t-not-taken'"
        ),
        1
    );
    if outcome != "missing" {
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-not-taken',1,'[]',$1)",&[&outcome]).unwrap();
    }
}
#[test]
fn p07_r28_3_return_to_older_task_must_fence_intervening_delivery() {
    for outcome in ["accepted", "not_accepted"] {
        let Some(mut e) = start() else { return };
        let digest = handoff_plan(&e, 4, true);
        age_all_reviews(&e);
        assert_eq!(
            e.post(
                "assigner",
                REVIEW,
                &r10_event("first-expire", "timeout", SHA1, 0)
            )
            .1["replacement_candidate"],
            true
        );
        assert_eq!(
            assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
            201
        );
        for end in [false, true] {
            let cp = r17_checkpoint(&e, &digest, 1, SHA1, end, 1);
            assert_eq!(cp.0, 201, "{cp:?}");
        }
        age_all_reviews(&e);
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("stop-x", "timeout", SHA1, 1))
                .1["phase"],
            "Blocked"
        );
        assert_eq!(r13_next(&e, false).0, 201);
        assert_eq!(r16_next(&e, true, true).0, 201);
        let step = |action: &str, n| {
            let mut event = r10_event(&format!("{action}-{n}"), action, SHA2, n);
            event["assignment_id"] = json!("G2");
            event["task_id"] = json!("01-02");
            event["pull_request"] = json!(8);
            e.post("assigner", REVIEW, &event)
        };
        assert_eq!(step("submit", 0).0, 201);
        age_all_reviews(&e);
        assert_eq!(step("timeout", 0).1["replacement_candidate"], true);
        assert_eq!(
            assign(&e, "guardrail", "G2", 1, "01-02", SHA2, json!(null)).0,
            201
        );
        unclaimed(&e, "G2", 1, SHA2, outcome);
        age_all_reviews(&e);
        let stop = step("timeout", 1);
        assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
        assert_eq!(
            assign(
                &e,
                "development",
                "D3",
                0,
                "01-01",
                SHA3,
                json!({"assignment_id":"D2","generation":0})
            )
            .0,
            201
        );
        let inv = e.post(
            "assigner",
            REVIEW,
            &r10_event("x-change", "invalidate", SHA3, 1),
        );
        assert_eq!(inv.0, 201, "{inv:?}");
        let sums = |e: &Env| {
            (
                count(e, "SELECT count(*) FROM assignments"),
                count(e, "SELECT sum(issued)::bigint FROM task_attempts"),
                count(
                    e,
                    "SELECT count(*) FROM history WHERE action='guardrail.handoff'",
                ),
            )
        };
        let prior = sums(&e);
        for pass in 0..2 {
            if pass != 0 {
                restart(&mut e, None);
            }
            let previous = assign(&e, "guardrail", "G1", 2, "01-01", SHA3, json!(null));
            println!("P07 R28-3 outcome={outcome} pass={pass} old={}", previous.0);
            assert_eq!(previous.0, 409, "{previous:?}");
            assert_eq!(sums(&e), prior);
            let next = assign(&e, "guardrail", "G3", 0, "01-03", SHA3, json!(null));
            println!("P07 R28-3 outcome={outcome} pass={pass} fresh={}", next.0);
            if outcome == "accepted" {
                assert_eq!(next.0, 409, "{next:?}");
                assert_eq!(sums(&e), prior);
            } else {
                assert_eq!(next.0, 201, "{next:?}");
                break;
            }
        }
    }
}

fn cap(e: &Env, end: bool) {
    cap_proposal(e, end, r16_fourth(e, false));
}
fn cap_proposal(e: &Env, end: bool, digest: String) {
    if end {
        assert_eq!(r16_checkpoint(e, &digest, 3, R16_LAST, true).0, 201);
    }
    r11_develop(e, 4, SHA1);
    // Previous release issued a proposed generation before enforcing the four-review cap.
    let proposal = r10_event("proposal", "head_changed", SHA1, 4);
    e.db().batch_execute("INSERT INTO assignments(assignment_id,generation,repo_id,role,sprint_id,sprint_revision,task_id,target_sha,issued_by,policy_digest,request)
 SELECT assignment_id,4,repo_id,role,sprint_id,sprint_revision,task_id,repeat('1',40),issued_by,policy_digest,
 request||jsonb_build_object('generation',4,'target_sha',repeat('1',40)) FROM assignments WHERE assignment_id='G1' AND generation=3;
 UPDATE assignment_heads SET generation=4 WHERE assignment_id='G1';
 INSERT INTO history(actor,action,subject) SELECT actor,action,subject||jsonb_build_object('generation',4,'target_sha',repeat('1',40)) FROM history WHERE action='assignment.issued' AND subject->>'assignment_id'='G1' AND subject->>'generation'='3';").unwrap();
    e.db().execute("INSERT INTO review_transitions(repo_id,sprint_id,task_id,event_id,principal,request,response)
 VALUES ('repo-a','POC-01','01-01','proposal','assigner',$1,$2)",&[&proposal,&json!({"outcome":"blocked","phase":"Blocked","replacement_candidate":false,"pull_request":7,"developer_push_allowed":false,"approved_head":null,"unauthorized_head_change":true})]).unwrap();
}
#[test]
fn p07_r28_7_stopped_owner_and_unstarted_proposal() {
    for mode in [
        "closed",
        "active",
        "accepted",
        "unknown",
        "missing",
        "not_accepted",
    ] {
        let Some(mut e) = start() else { return };
        let end = mode != "active";
        if !old(&mut e, if end { "CAPEND" } else { "CAPRUN" }) {
            cap(&e, end);
        }
        if !matches!(mode, "closed" | "active") {
            unclaimed(&e, "G1", 4, SHA1, mode);
        }
        let ok = matches!(mode, "closed" | "not_accepted");
        for pass in 1..=2 {
            restart(&mut e, None);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:proposal'"
                ),
                1
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('submit','head_changed','reassign','replace') AND response->>'outcome'='recorded'"
                ),
                4
            );
            let got = assign(
                &e,
                "guardrail",
                "G2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"G1","generation":4}),
            );
            let n = count(
                &e,
                "SELECT count(*) FROM history WHERE action='guardrail.handoff'",
            );
            println!(
                "P07 R28-7 mode={mode} pass={pass} next={} handoff={n}",
                got.0
            );
            assert_eq!(
                got.0,
                if ok {
                    if pass == 1 { 201 } else { 200 }
                } else {
                    409
                },
                "{got:?}"
            );
            assert_eq!(n, i64::from(ok));
        }
    }
}
fn expire_fourth(e: &Env, early: bool) {
    unbound(e);
    submit(e, 0, SHA1);
    for (idx, sha) in [SHA1, SHA2, SHA3, R16_LAST].into_iter().enumerate() {
        let n = idx as u64;
        if n > 0 {
            assert_eq!(
                assign(
                    e,
                    "development",
                    "D1",
                    n,
                    "01-01",
                    sha,
                    json!({"assignment_id":"D1","generation":n-1})
                )
                .0,
                201
            );
            assert_eq!(r19_guard(e, n, sha).0, 201);
            submit(e, n, sha);
        }
        if n < 3 {
            assert_eq!(
                r10_verdict(e, &format!("reject-{n}"), sha, n, true)["phase"],
                "Correction"
            );
        }
    }
    age_all_reviews(e);
    let change = || {
        r19_branch(e, "away", SHA2);
        r19_branch(e, "back", R16_LAST);
    };
    if early {
        change();
    }
    let stop = e.post(
        "assigner",
        REVIEW,
        &r10_event("last", "timeout", R16_LAST, 3),
    );
    assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
    if !early {
        change();
    }
    r11_develop(e, 4, R16_LAST);
}
#[test]
fn p07_r28_8_final_timeout_closes_the_observation_interval() {
    for kind in ["prior", "live", "fourth"] {
        for early in [true, false] {
            let Some(mut e) = start() else { return };
            let legacy =
                kind == "prior" && old(&mut e, if early { "LASTTIMEOUT" } else { "LASTAFTER" });
            if !legacy {
                if kind == "fourth" {
                    expire_fourth(&e, early);
                } else {
                    end_timeout(&e, early);
                }
            }
            let original = |e: &Env| {
                e.db()
                    .query_one(
                        "SELECT response FROM review_transitions WHERE event_id='last'",
                        &[],
                    )
                    .unwrap()
                    .get::<_, Value>(0)
            };
            let saved = original(&e);
            for pass in 0..3 {
                if legacy || pass > 0 {
                    restart(&mut e, None);
                }
                let num = flags(&e);
                println!("P07 R28-8 kind={kind} early={early} pass={pass} flags={num}");
                assert_eq!(num, i64::from(early));
                assert_eq!(original(&e), saved);
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('submit','replace') AND response->>'outcome'='recorded'"
                    ),
                    if kind == "fourth" { 4 } else { 2 }
                );
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE report->'evidence' ? 'review-transition:last'"
                    ),
                    1
                );
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM history WHERE action='guardrail.handoff'"
                    ),
                    0
                );
            }
        }
    }
}

#[test]
fn p07_r28_4_reconcile_read_and_observation_are_serialized() {
    use std::time::{Duration, Instant};
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for newer in [true, false] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        r18_plan(&e, false);
        r19_open(&e);
        let intent = json!({"repository":"example/fixture","branch":"p07","merge":false,"candidate":{
 "assignment_id":"D1","generation":0,"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":SHA3}});
        e.db().execute("INSERT INTO github_write_intents VALUES ('repo-a','lost',7,'assigner',$1,'{\"outcome\":\"unknown\"}')",&[&intent]).unwrap();
        if !newer {
            r19_branch(&e, "newer", SHA1);
        }
        std::thread::scope(|scope| {
            let recovery = scope.spawn(|| {
                e.post(
                    "judge",
                    "/v0/coordinator/github/reconcile",
                    &json!({"repo_id":"repo-a","request_id":"lost"}),
                )
            });
            let req = api.recv_timeout(Duration::from_secs(6)).unwrap().unwrap();
            assert!(req.url().ends_with("/pulls/7"));
            let pull = json!({"number":7,"head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":SHA2},
 "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}});
            let collector = newer.then(|| scope.spawn(|| r19_branch(&e, "newer", SHA1)));
            if let Some(job) = collector.as_ref() {
                let start = Instant::now();
                let mut barrier = e.db();
                while !job.is_finished()&&!barrier.query_one("SELECT EXISTS(SELECT FROM pg_stat_activity WHERE datname=current_database() AND wait_event='advisory')",&[]).unwrap().get::<_,bool>(0){
 assert!(start.elapsed()<Duration::from_secs(4));
 std::thread::sleep(Duration::from_millis(5));
 }
            }
            req.respond(tiny_http::Response::from_string(pull.to_string()))
                .unwrap();
            let result = recovery.join().unwrap();
            assert_eq!(result.0, 202, "{result:?}");
            if let Some(job) = collector {
                job.join().unwrap();
            }
        });
        assert!(api.try_recv().unwrap().is_none());
        let wanted = if newer { SHA1 } else { SHA2 };
        let wrong = if newer { SHA2 } else { SHA1 };
        let dev = json!({"repo_id":"repo-a","role":"development","assignment_id":"D3","generation":0,"sprint_id":"POC-01","sprint_revision":5,"task_id":"01-03","target_sha":wanted,"expected_current":{"assignment_id":"D1","generation":0},"branch_ref":"refs/heads/p07"});
        let got = e.post("assigner", "/v0/coordinator/assignments", &dev);
        assert_eq!(got.0, 201, "{got:?}");
        let mut open = r10_event("other", "open", wanted, 0);
        open["assignment_id"] = json!("D3");
        open["task_id"] = json!("01-03");
        open["pull_request"] = json!(8);
        let got = e.post("assigner", REVIEW, &open);
        assert_eq!(got.0, 201, "{got:?}");
        for pass in 0..2 {
            if pass == 1 {
                restart(&mut e, Some(&cfg));
            }
            let issue = |sha| assign(&e, "guardrail", "G3", 0, "01-03", sha, json!(null));
            let bad = issue(wrong);
            println!("P07 R28-4 newer={newer} pass={pass} wrong={}", bad.0);
            assert_eq!(bad.0, 409, "{bad:?}");
            if pass == 1 {
                let ok = issue(wanted);
                assert_eq!(ok.0, 201, "{ok:?}");
            }
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM github_write_intents WHERE result->>'outcome'='unknown'"
                ),
                1
            );
        }
    }
}

#[path = "r29.rs"]
mod r29;
