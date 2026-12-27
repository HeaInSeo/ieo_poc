//! P07 R29. Bind the same assertions to main's saved HTTP states and
//! the single-checkout CI fixtures. Never reuse a later review's approval.
use super::*;

fn switch_after_submit(e: &Env, legacy: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    r22_reissue(e, 1, false);
    let mut open = r10_event("open", "open", SHA1, 1);
    open["assignment_id"] = json!("D1");
    assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
    submit(e, 0, SHA1);
    turn(e);
    if legacy {
        omit_departure(e);
        r10_verdict(e, "ok", SHA1, 0, false);
    } else {
        let v = e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("claim-ok", "G1", 0, SHA1, 1, false),
        );
        assert_eq!(v.1["counts_for_current_judgment"], false);
        let mut approve = r10_event("ok", "approve", SHA1, 0);
        approve["report_id"] = json!("claim-ok");
        approve["report_revision"] = json!(1);
        let result = e.post("assigner", REVIEW, &approve);
        assert_ne!(result.1["approved_head"], SHA1);
    }
    r22_reissue(e, 2, true);
    r11_evidence(e, SHA1, "all");
}

#[test]
fn p07_r29_1_submitted_until_bound() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for legacy in [true, false] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !legacy || !old(&mut e, "BETWEEN") {
            switch_after_submit(&e, legacy);
        }
        for pass in 0..2 {
            if legacy || pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            let n = count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=repeat('2',40) AND response->>'unauthorized_head_change'='true'",
            );
            let current = e
                .post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("claim-ok", "G1", 0, SHA1, 1, false),
                )
                .1["counts_for_current_judgment"]
                .clone();
            let repro = r16_queue(&e, "old-queue", 0, SHA1).0;
            let verdict = judge(&e, &format!("judge-{pass}"), "01-01").1["outcome"].clone();
            let merge = remote_on(&e, &api, "merge", 2, SHA1, 200, "other");
            println!(
                "P07 R29-1 legacy={legacy} pass={pass} first={n} current={current} repro={repro} verdict={verdict} merge={merge:?}"
            );
            assert_eq!(
                (n, flags(&e), current, repro, verdict, merge),
                (1, 1, json!(false), 409, json!("not_accepted"), (409, 0))
            );
            assert_eq!(count(&e, "SELECT count(*) FROM github_write_intents"), 0);
        }
    }
}

// Older releases did not enforce the four-round cap at issue time.
fn split_cap(e: &Env) {
    let digest = two_task_review(e, 5);
    r17_open_fourth(e, digest, 0);
    r11_develop(e, 4, SHA1);
    let mut proposal = r10_event("proposal", "head_changed", SHA1, 0);
    proposal["assignment_id"] = json!("G5");
    e.db().batch_execute("INSERT INTO assignments(assignment_id,generation,repo_id,role,sprint_id,sprint_revision,task_id,target_sha,issued_by,policy_digest,request)
 SELECT 'G5',0,repo_id,role,sprint_id,sprint_revision,task_id,repeat('1',40),issued_by,policy_digest,
 request||jsonb_build_object('assignment_id','G5','generation',0,'target_sha',repeat('1',40)) FROM assignments WHERE assignment_id='G1' AND generation=3;
 UPDATE assignment_heads SET assignment_id='G5',generation=0 WHERE assignment_id='G1';
 INSERT INTO history(actor,action,subject) SELECT actor,action,subject||jsonb_build_object('assignment_id','G5','generation',0,'target_sha',repeat('1',40)) FROM history WHERE action='assignment.issued' AND subject->>'assignment_id'='G1' AND subject->>'generation'='3';").unwrap();
    e.db().execute("INSERT INTO review_transitions(repo_id,sprint_id,task_id,event_id,principal,request,response)
 VALUES ('repo-a','POC-01','01-01','proposal','assigner',$1,$2)",&[&proposal,&json!({"outcome":"blocked","phase":"Blocked","replacement_candidate":false,"pull_request":7,"developer_push_allowed":false,"approved_head":null,"unauthorized_head_change":true})]).unwrap();
}
fn stopped_once(e: &Env) {
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:proposal'"
        ),
        1
    );
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('submit','head_changed','reassign','replace') AND response->>'outcome'='recorded'"
        ),
        4
    );
}
fn issued_once(e: &Env, allow: bool) {
    let n = i64::from(allow);
    assert_eq!(
        count(e, "SELECT count(*) FROM assignments WHERE task_id='01-02'"),
        n
    );
    assert_eq!(
        count(
            e,
            "SELECT coalesce(sum(issued),0)::bigint FROM task_attempts WHERE task_id='01-02'"
        ),
        n
    );
}
fn expected(pass: u64, allow: bool) -> u16 {
    if allow {
        if pass == 0 { 201 } else { 200 }
    } else {
        409
    }
}
#[test]
fn p07_r29_2_unclaimed_across_distinct_proposal_id() {
    for actual in [true, false] {
        for result in ["accepted", "unknown", "missing", "not_accepted", "absent"] {
            let Some(mut e) = start() else { return };
            if !old(&mut e, "SPLITCAP") {
                split_cap(&e);
            }
            if result != "absent" {
                if actual {
                    unclaimed(&e, "G1", 3, R16_LAST, result);
                } else {
                    unclaimed(&e, "G5", 0, SHA1, result);
                }
            }
            let allow = matches!(result, "not_accepted" | "absent");
            for pass in 0..2 {
                restart(&mut e, None);
                stopped_once(&e);
                let next = assign(
                    &e,
                    "guardrail",
                    "G2",
                    0,
                    "01-02",
                    SHA2,
                    json!({"assignment_id":"G5","generation":0}),
                );
                println!(
                    "P07 R29-2 actual={actual} result={result} pass={pass} next={}",
                    next.0
                );
                assert_eq!(next.0, expected(pass, allow), "{next:?}");
                issued_once(&e, allow);
            }
        }
    }
}
fn register_other(e: &Env) {
    let mut s = spec("repo-b", 1, 3);
    s["sprint_id"] = json!("P06-B");
    s["tasks"] = json!([s["tasks"][1]]);
    s["tasks"][0]["task_id"] = json!("00-02");
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    assert_eq!(
        e.post_k("carol", "/v0/sprints?mode=executable", "r29-b-register", &s)
            .0,
        201
    );
    assert_eq!(
        e.post(
            "p06-reviewer-b",
            "/v0/sprints/P06-B/revisions/1/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
}
fn next_repo(e: &Env, cross: bool) -> (u16, Value) {
    if cross {
        e.post("assigner","/v0/coordinator/assignments",&json!({"repo_id":"repo-b","role":"development","assignment_id":"B1","generation":0,
        "sprint_id":"P06-B","sprint_revision":1,"task_id":"00-02","target_sha":SHA3,"expected_current":null}))
    } else {
        r13_next(e, false)
    }
}
#[test]
fn p07_r29_3_withdrawal_requires_fresh_verdict() {
    for mode in [
        "DISMISSED",
        "NEWAPPROVAL",
        "before",
        "unrelated",
        "recorded",
    ] {
        let Some(mut e) = start() else { return };
        let block = mode == "DISMISSED" || mode == "NEWAPPROVAL";
        if block && old(&mut e, mode) {
            restart(&mut e, None);
        } else {
            if mode == "recorded" {
                r18_plan(&e, true);
                assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
                submit(&e, 0, SHA1);
            } else {
                r10_start(&e, 4);
            }
            r10_verdict(&e, "ok", SHA1, 0, false);
            r11_evidence(&e, SHA1, "all");
            if mode == "before" {
                r18_review(&e, "objection", SHA1, "changes_requested", true);
                r18_review(&e, "update", SHA1, "dismissed", true);
            }
            assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
            if mode == "unrelated" {
                for (id, pr, sha, reviewer) in [
                    ("other-pr", 8, SHA1, "peer"),
                    ("other-sha", 7, SHA2, "peer"),
                    ("self", 7, SHA1, "dev"),
                ] {
                    assert_eq!(evidence(&e,id,"review",json!({"sha":sha,"pull_request":pr,"reviewer":reviewer,"author":"dev","state":"changes_requested","source_ref":id})).0,201);
                }
            } else if mode != "before" {
                r18_review(&e, "objection", SHA1, "changes_requested", true);
                if block {
                    r17_prerequisite_denied(r13_next(&e, false));
                }
                r18_review(
                    &e,
                    "update",
                    SHA1,
                    if mode == "NEWAPPROVAL" {
                        "approved"
                    } else {
                        "dismissed"
                    },
                    true,
                );
            }
        }
        if block {
            register_other(&e);
            for pass in 0..2 {
                if pass > 0 {
                    restart(&mut e, None);
                }
                for cross in [true, false] {
                    let got = next_repo(&e, cross);
                    println!(
                        "P07 R29-3 mode={mode} pass={pass} cross={cross} next={}",
                        got.0
                    );
                    r17_prerequisite_denied(got);
                }
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM task_attempts WHERE task_id IN ('01-02','00-02')"
                    ),
                    0
                );
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM assignments WHERE task_id IN ('01-02','00-02')"
                    ),
                    0
                );
            }
            let v = judge(&e, "fresh", "01-01");
            assert_eq!(v.1["outcome"], "accepted", "{v:?}");
        }
        for pass in 0..2 {
            restart(&mut e, None);
            for cross in [true, false] {
                if cross && !block {
                    continue;
                }
                let got = next_repo(&e, cross);
                println!(
                    "P07 R29-3 allowed mode={mode} pass={pass} cross={cross} next={}",
                    got.0
                );
                assert_eq!(got.0, expected(pass, true), "{got:?}");
            }
        }
    }
}

#[test]
fn p07_r29_4_only_confirmed_correction_retires_rejected_owner() {
    for (mode, recovered) in [("FIXOK", false), ("FIXLOST", true)] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, mode) {
            ready_sprint(&e, 4);
            r11_develop(&e, 0, SHA1);
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            submit(&e, 0, SHA1);
            assert_eq!(r16_queue(&e, "waiting-a", 0, SHA1).0, 202);
            assert_eq!(r10_verdict(&e, "no", SHA1, 0, true)["phase"], "Correction");
            legacy_shape(
                &e,
                "review_transitions",
                "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
                &[],
            );
            let intent = json!({"repository":"example/fixture","branch":"p07","merge":false,"candidate":{
                "assignment_id":"D1","generation":0,"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":SHA2}});
            let mut result = json!({"outcome":"pushed","head_sha":SHA2});
            if recovered {
                result["reconciled"] = json!(true);
            }
            e.db().execute("INSERT INTO github_write_intents VALUES ('repo-a','legacy-push',7,'dev-a',$1,$2)",&[&intent,&result]).unwrap();
        }
        for pass in 0..2 {
            restart(&mut e, None);
            let row=e.db().query_one("SELECT a.target_sha,i.result FROM assignments a CROSS JOIN github_write_intents i WHERE a.assignment_id='D1' AND a.generation=0 AND i.request_id='legacy-push'",&[]).unwrap();
            let a = row.get::<_, &str>(0);
            let result: Value = row.get(1);
            assert_eq!(result["reconciled"] == true, recovered);
            let report = |id| {
                e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim(id, "G1", 0, a, 1, true),
                )
                .1
            };
            let current = report("claim-no")["counts_for_current_judgment"].clone();
            let late = report("late")["disposition"].clone();
            let queue = r16_queue(&e, "new-queue", 0, a);
            println!(
                "P07 R29-4 recovered={recovered} pass={pass} current={current} late={late} queue={}",
                queue.0
            );
            assert_eq!(
                (current, late, queue.0, flags(&e)),
                (json!(false), json!("preserved_late"), 409, 0)
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'"
                ),
                1
            );
            r16_no_runs(&e, "waiting-a", 0, a);
        }
    }
}

#[test]
fn p07_r29_5_effective_objection_uses_arrival_cut() {
    for mode in ["LATEVOTE", "VALIDVOTE", "late", "early", "superseded"] {
        let Some(mut e) = start() else { return };
        let late = matches!(mode, "late" | "LATEVOTE");
        let allow = late || mode == "superseded";
        let legacy = matches!(mode, "LATEVOTE" | "VALIDVOTE");
        if !legacy || !old(&mut e, mode) {
            r18_plan(&e, false);
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            full_evidence(&e, SHA1, "all");
            r18_review(&e, "ext", SHA1, "approved", false);
            assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
            if late {
                move_dev(&e);
                if legacy {
                    remove_retirement(&e);
                }
            }
            let send = |n, b| {
                e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("obj", "G1", 0, SHA1, n, b),
                )
            };
            if mode == "superseded" {
                assert_eq!(send(2, false).0, 202);
            }
            let got = send(1, true);
            assert_eq!(got.0, 202, "{got:?}");
            if !late {
                move_dev(&e);
            }
        }
        for pass in 0..2 {
            restart(&mut e, None);
            assert_eq!(retired(&e), 1);
            let next = assign(
                &e,
                "development",
                "D2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"D1","generation":2}),
            );
            println!("P07 R29-5 mode={mode} pass={pass} next={}", next.0);
            assert_eq!(next.0, expected(pass, allow), "{next:?}");
            issued_once(&e, allow);
            assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM events WHERE event_id='obj' AND event_revision=1"
                ),
                1
            );
        }
    }
}
fn handoffs(e: &Env) -> i64 {
    count(e,"SELECT count(*) FROM history h JOIN role_checkpoints c ON c.repo_id=h.subject->>'repo_id'
    AND c.role='guardrail' AND c.seq::text=h.subject->>'seq'
    AND c.checkpoint_sha256=h.subject->>'checkpoint_sha256' AND c.phase='after_run' WHERE h.action='guardrail.handoff'")
}
#[test]
fn p07_r29_6_fourth_session_closes_after_proposal() {
    for mode in ["closed", "error", "mismatch", "unclaimed"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, "CAPRUN") {
            cap(&e, false);
        }
        restart(&mut e, None);
        let issue = |e: &Env| {
            assign(
                e,
                "guardrail",
                "G2",
                0,
                "01-02",
                SHA2,
                json!({"assignment_id":"G1","generation":4}),
            )
        };
        assert_eq!(issue(&e).0, 409);
        let digest: String = e
            .db()
            .query_one(
                "SELECT spec_digest FROM role_checkpoints WHERE seq=7 AND role='guardrail'",
                &[],
            )
            .unwrap()
            .get(0);
        if mode == "unclaimed" {
            unclaimed(&e, "G1", 4, SHA1, "accepted");
        }
        let end = checkpoint(
            8,
            3,
            &digest,
            json!({"role":"guardrail","assignment_id":"G1","phase":if mode=="error"{"error"}else{"after_run"},
        "session_id":"r16-3","delivery_id":if mode=="mismatch"{"D-t-other"}else{"D-t-r16-3"},"target_sha":R16_LAST}),
        );
        let got = e.post(
            "sup-gr-a",
            GUARD_CP,
            &json!({"seq":8,"checkpoint_json":end}),
        );
        if mode != "mismatch" {
            assert_eq!(got.0, 201, "{got:?}");
        }
        for pass in 0..2 {
            if pass > 0 {
                restart(&mut e, None);
            }
            stopped_once(&e);
            let next = issue(&e);
            let n = handoffs(&e);
            println!(
                "P07 R29-6 mode={mode} pass={pass} end={} next={} handoffs={n}",
                got.0, next.0
            );
            assert_eq!(next.0, expected(pass, mode == "closed"), "{next:?}");
            assert_eq!(n, i64::from(mode == "closed"));
            issued_once(&e, mode == "closed");
        }
    }
}

// A single-checkout DB cannot issue old-style replacements. Record
// the old issue, the replacement transition and the pointer exactly.
fn separate_replacement(e: &Env) {
    let digest = two_task_review(e, 4);
    for end in [false, true] {
        assert_eq!(r16_checkpoint(e, &digest, 0, SHA1, end).0, 201);
    }
    age_all_reviews(e);
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0))
            .1["replacement_candidate"],
        true
    );
    e.db().batch_execute("INSERT INTO assignments(assignment_id,generation,repo_id,role,sprint_id,sprint_revision,task_id,target_sha,issued_by,policy_digest,request)
    SELECT 'G2',0,repo_id,role,sprint_id,sprint_revision,task_id,target_sha,issued_by,policy_digest,
    request||jsonb_build_object('assignment_id','G2') FROM assignments WHERE assignment_id='G1' AND generation=0;
    INSERT INTO assignment_heads(repo_id,role,assignment_id,generation) VALUES ('repo-a','guardrail','G2',0);
    INSERT INTO history(actor,action,subject) SELECT actor,action,subject||jsonb_build_object('assignment_id','G2')
    FROM history WHERE action='assignment.issued' AND subject->>'assignment_id'='G1' AND subject->>'generation'='0';").unwrap();
    let mut replace = r10_event("replaced", "replace", SHA1, 0);
    replace["assignment_id"] = json!("G2");
    e.db().execute("INSERT INTO review_transitions(repo_id,sprint_id,task_id,event_id,principal,request,response)
    VALUES ('repo-a','POC-01','01-01','replaced','assigner',$1,$2)",&[&replace,&json!({"outcome":"recorded","phase":"Pending","replacement_candidate":false,"pull_request":7,"developer_push_allowed":false,"approved_head":null,"unauthorized_head_change":false})]).unwrap();
    age_all_reviews(e);
    let mut stop = r10_event("last", "timeout", SHA1, 0);
    stop["assignment_id"] = json!("G2");
    let got = e.post("assigner", REVIEW, &stop);
    assert_eq!(got.1["phase"], "Blocked", "{got:?}");
}
#[test]
fn p07_r29_7_new_id_unused_replacement() {
    for mode in ["absent", "not_accepted", "unknown", "accepted", "missing"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, "NEWID") {
            separate_replacement(&e);
        }
        if mode != "absent" {
            unclaimed(&e, "G2", 0, SHA1, mode);
        }
        let allow = matches!(mode, "absent" | "not_accepted");
        for pass in 0..2 {
            restart(&mut e, None);
            let next = assign(&e, "guardrail", "G3", 0, "01-02", SHA2, json!(null));
            let n = handoffs(&e);
            println!(
                "P07 R29-7 mode={mode} pass={pass} next={} handoffs={n}",
                next.0
            );
            assert_eq!(next.0, expected(pass, allow), "{next:?}");
            assert_eq!(n, i64::from(allow));
            issued_once(&e, allow);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='replace' AND response->>'outcome'='recorded'"
                ),
                1
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='timeout' AND response->>'phase'='Blocked' AND review_has_stop(seq,response)"
                ),
                1
            );
        }
    }
}

#[test]
fn p07_r29_8_reconcile_merge_return_to_candidate() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for reboot in [false, true] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        r18_plan(&e, false);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        submit(&e, 0, SHA1);
        r10_verdict(&e, "ok", SHA1, 0, false);
        r11_evidence(&e, SHA1, "all");
        let intent = json!({"repository":"example/fixture","branch":"p07","merge":true,"candidate":{
        "assignment_id":"D1","generation":0,"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":7,"head_sha":SHA1}});
        e.db().execute("INSERT INTO github_write_intents VALUES ('repo-a','lost',7,'judge',$1,'{\"outcome\":\"unknown\"}')",&[&intent]).unwrap();
        for (pr, branch, sha) in [
            (7, "p07", SHA2),
            (8, "p07", SHA3),
            (7, "other", SHA3),
            (7, "p07", SHA1),
        ] {
            if reboot {
                restart(&mut e, Some(&cfg));
            }
            let got = std::thread::scope(|scope| {
                let job = scope.spawn(|| {
                    e.post(
                        "judge",
                        "/v0/coordinator/github/reconcile",
                        &json!({"repo_id":"repo-a","request_id":"lost"}),
                    )
                });
                let q = api
                    .recv_timeout(std::time::Duration::from_secs(5))
                    .unwrap()
                    .unwrap();
                assert_eq!(q.method(), &tiny_http::Method::Get);
                assert!(q.url().ends_with("/pulls/7"));
                q.respond(tiny_http::Response::from_string(json!({"state":"open","merged":false,"number":pr,"head":{"repo":{"full_name":"example/fixture"},"ref":branch,"sha":sha},"base":{"repo":{"full_name":"example/fixture"},"ref":"main"}}).to_string())).unwrap();
                job.join().unwrap()
            });
            assert_eq!(got.0, 202, "{got:?}");
        }
        if reboot {
            restart(&mut e, Some(&cfg));
        }
        let heads:Vec<String>=e.db().query("SELECT subject->>'head_sha' FROM history WHERE action='review.remote_head' ORDER BY seq",&[]).unwrap().iter().map(|r|r.get(0)).collect();
        let invalidate = e.post(
            "assigner",
            REVIEW,
            &r10_event("stop", "invalidate", SHA1, 0),
        );
        assert_eq!(invalidate.0, 201, "{invalidate:?}");
        let issue = |sha| assign(&e, "guardrail", "G1", 1, "01-01", sha, json!(null));
        assert_eq!(issue(SHA2).0, 409);
        let ok = issue(SHA1);
        println!(
            "P07 R29-8 reboot={reboot} observations={} next={}",
            heads.len(),
            ok.0
        );
        assert_eq!(heads, [SHA2, SHA1]);
        assert_eq!(ok.0, 201, "{ok:?}");
        assert_eq!(issue(SHA1).0, 200);
        assert_eq!(flags(&e), 1);
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM github_write_intents WHERE result->>'outcome'='unknown'"
            ),
            1
        );
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed' AND request->>'head_sha'=repeat('2',40)"
            ),
            1
        );
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("new", "submit", SHA1, 1))
                .0,
            409
        );
        assert!(api.try_recv().unwrap().is_none());
    }
}

#[path = "r30.rs"]
mod r30;
