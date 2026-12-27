//! The base-HTTP upgrade suite supplies these databases. For single-checkout
//! runs reconstruct just the old receipts and clocks in isolated databases.
use super::*;
fn x_plan(e: &Env) {
    let mut plan = spec("repo-a", 5, 4);
    plan["tasks"][1]["prerequisites"] = json!([]);
    plan["digest"] = json!(ieo_spec::spec_digest(&plan));
    assert_eq!(
        e.post_k("alice", "/v0/sprints?mode=executable", "register", &plan)
            .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":plan["digest"]})
        )
        .0,
        201
    );
}

fn x_review(e: &Env, a: &str, handoff: bool) {
    assert_eq!(r19_guard(e, 0, a).0, 201);
    submit(e, 0, a);
    assert_eq!(r10_verdict(e, "ok", a, 0, false)["approved_head"], a);
    if handoff {
        r11_evidence(e, a, "first");
        assert_eq!(judge(e, "accept-x", "01-01").1["outcome"], "accepted");
    }
}

fn dev(e: &Env, id: &str, task: &str, prev: Value, head: &str) {
    let res = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({"repo_id":"repo-a","role":"development","assignment_id":id,"generation":0,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":task,"target_sha":head,
        "expected_current":prev,"branch_ref":"refs/heads/p07"}),
    );
    assert_eq!(res.0, 201, "{res:?}");
}

fn shared(e: &Env, tag: &str, a: &str, push: impl FnOnce()) {
    x_plan(e);
    let before = tag == "SHAREPRE";
    let handoff = tag == "SHAREPOST";
    if !before {
        r11_develop(e, 0, a);
        x_review(e, a, handoff);
    }
    dev(
        e,
        "D2",
        "01-02",
        if before {
            Value::Null
        } else {
            json!({"assignment_id":"D1","generation":0})
        },
        a,
    );
    if handoff {
        let issued = assign(
            e,
            "guardrail",
            "G2",
            0,
            "01-02",
            SHA2,
            json!({"assignment_id":"G1","generation":0}),
        );
        assert_eq!(issued.0, 201, "{issued:?}");
    }
    let mut open = r10_event("open-y", "open", a, 0);
    open["assignment_id"] = json!("D2");
    open["task_id"] = json!("01-02");
    assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
    push();
    if !handoff {
        dev(
            e,
            "D4",
            "01-01",
            json!({"assignment_id":"D2","generation":0}),
            a,
        );
        if before {
            x_review(e, a, false);
        }
    }
}

fn without_pin(e: &Env, bind: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    r22_reissue(e, 1, false);
    let mut open = r10_event("open", "open", SHA1, 1);
    open["assignment_id"] = json!("D1");
    assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
    submit(e, 0, SHA1);
    let mut req = json!({"repo_id":"repo-a","role":"development","assignment_id":"D1","generation":2,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA2,
        "expected_current":{"assignment_id":"D1","generation":1}});
    if bind {
        req["branch_ref"] = json!("refs/heads/other");
    }
    assert_eq!(
        e.post("assigner", "/v0/coordinator/assignments", &req).0,
        201
    );
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
}

fn successor_vote(e: &Env) -> (u16, Value) {
    e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("early", "G1", 1, SHA2, 1, true),
    )
}
fn observe_turn(e: &Env) {
    r19_branch(e, "away-c", SHA3);
    r19_branch(e, "back-b", SHA2);
}
fn votes(e: &Env, tag: &str) {
    if tag == "REFPRE" {
        observe_turn(e);
    }
    let vote = successor_vote(e);
    assert_eq!(vote.0, 202, "{vote:?}");
    if tag != "REFLATE" && tag != "REFPRE" {
        observe_turn(e);
    }
}

fn approve_b(e: &Env) {
    submit(e, 1, SHA2);
    assert_eq!(
        r10_verdict(e, "ok-b", SHA2, 1, false)["approved_head"],
        SHA2
    );
    r11_evidence(e, SHA2, "all-b");
}

fn old_shared(e: &Env, tag: &str) {
    shared(e, tag, SHA1, || {});
    no_old_cursors(e);
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'departing_branch' WHERE action='assignment.issued'",
        &[],
    );
    let request = json!({"branch":"p07","merge":false,"repository":"example/fixture",
        "candidate":{"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-02",
        "assignment_id":"D2","generation":0,"pull_request":7,"head_sha":SHA2}});
    let result = json!({"outcome":"pushed","head_sha":SHA2});
    e.db()
        .execute(
            "INSERT INTO github_write_intents VALUES('repo-a','shared-branch',7,'dev-a',$1,$2)",
            &[&request, &result],
        )
        .unwrap();
}

#[test]
fn p07_r44_1_confirmed_shared_push() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for tag in ["SHARED", "SHAREPRE", "SHAREPOST"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            old_shared(&e, tag);
        }
        let a: String = e
            .db()
            .query_one(
                "SELECT target_sha FROM assignments WHERE assignment_id='G1' AND generation=0",
                &[],
            )
            .unwrap()
            .get(0);
        restart(&mut e, Some(&cfg));
        let first = flags(&e);
        r19_branch(&e, "confirmed-a", &a);
        if tag != "SHAREPOST" {
            r11_evidence(&e, &a, "checks");
        }
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            let v = flags(&e);
            if tag == "SHAREPOST" {
                println!("P07 R44-1 tag={tag} pass={pass} before={first} after={v}");
                assert_eq!((first, v), (0, 0));
                continue;
            }
            let vote = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("claim-ok", "G1", 0, &a, 1, false),
            );
            let contributes = vote.1["counts_for_current_judgment"].clone();
            let judgment = judge(&e, &format!("check-{pass}"), "01-01").1["outcome"].clone();
            let m =
                observe_merge(&e, &api, &a, 200, "p07", || {
                    e.post_k("judge","/v0/coordinator/github/merge","merge-x",
                &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":a,
                    "pull_request":7,"assignment_id":"D4","generation":0}))
                });
            let writes = count(
                &e,
                "SELECT count(*) FROM github_write_intents WHERE request->'merge'='true'",
            );
            println!(
                "P07 R44-1 tag={tag} pass={pass} before={first} after={v} contributes={contributes} judgment={judgment} merge={m:?} writes={writes}"
            );
            assert_eq!(
                (first, v, contributes, judgment, m, writes),
                if tag == "SHARED" {
                    (1, 1, json!(false), json!("not_accepted"), (409, 0), 0)
                } else {
                    (
                        0,
                        0,
                        json!(true),
                        json!("accepted"),
                        (200, if pass == 0 { 2 } else { 0 }),
                        1,
                    )
                }
            );
        }
    }
}

#[test]
fn p07_r44_2_vote_before_first_binding() {
    for tag in ["REFPOST", "REFLATE", "REFPRE", "REFBOUND"] {
        for action in ["head_changed", "reassign"] {
            let Some(mut e) = start() else { return };
            if !old(&mut e, tag) {
                without_pin(&e, tag == "REFBOUND");
                votes(&e, tag);
                omit_departure(&e);
                if tag == "REFBOUND" {
                    no_old_cursors(&e);
                } else {
                    clear_legacy_cursors(&e);
                }
            }
            restart(&mut e, None);
            if tag == "REFLATE" {
                observe_turn(&e);
            }
            let stale = matches!(tag, "REFPOST" | "REFLATE");
            if action == "reassign" {
                let stop = e.post(
                    "assigner",
                    REVIEW,
                    &r10_event("stop", "invalidate", SHA2, 0),
                );
                assert_eq!(stop.0, 201, "{stop:?}");
            }
            for pass in 0..3 {
                if pass > 0 {
                    restart(&mut e, None);
                }
                let reuse = e.post("assigner", REVIEW, &r10_event("reuse", action, SHA2, 1));
                let active = successor_vote(&e).1["counts_for_current_judgment"].clone();
                let mut refuse = r10_event("refuse", "reject", SHA2, 1);
                refuse["report_id"] = json!("early");
                refuse["report_revision"] = json!(1);
                let reject = e.post("assigner", REVIEW, &refuse);
                let recorded = count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('head_changed','reassign','reject') AND response->>'outcome'='recorded'",
                );
                println!(
                    "P07 R44-2 tag={tag} action={action} pass={pass} reuse={} contributes={active} recorded={recorded}",
                    reuse.0
                );
                if stale {
                    assert_eq!(
                        (reuse.0, active, recorded),
                        (409, json!(false), 0),
                        "{reuse:?} {reject:?}"
                    );
                    assert!(reject.0 == 409 || reject.1["outcome"] == "preserved_late");
                } else {
                    assert_eq!(
                        (reuse.0, active, reject.0, recorded),
                        (201, json!(true), 201, 2),
                        "{reuse:?} {reject:?}"
                    );
                    break;
                }
            }
            if stale {
                let issued = r19_guard(&e, 2, SHA2);
                assert_eq!(issued.0, 201, "{issued:?}");
                assert_eq!(
                    e.post("assigner", REVIEW, &r10_event("new", action, SHA2, 2))
                        .0,
                    201
                );
                assert_eq!(
                    r10_verdict(&e, "fresh", SHA2, 2, true)["phase"],
                    "Correction"
                );
                assert_eq!(successor_vote(&e).1["counts_for_current_judgment"], false);
            }
        }
    }
}

fn queued_pair(e: &Env) {
    direct(e, false);
    submit(e, 0, SHA1);
    let no = prepared_reject(e);
    assert_eq!(e.post("assigner", REVIEW, &no).1["phase"], "Correction");
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
    r11_develop(e, 1, SHA2);
    approve_b(e);
    no_old_cursors(e);
    legacy_shape(
        e,
        "assignments",
        "UPDATE assignments SET issued_at=(SELECT recorded_at-interval '1 microsecond' FROM review_transitions WHERE event_id='reject') WHERE generation=1",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=(SELECT issued_at FROM assignments WHERE assignment_id='G1' AND generation=1) WHERE action='assignment.issued' AND subject->>'generation'='1'",
        &[],
    );
}
#[test]
fn p07_r44_3_queued_correction() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for tag in ["REJPAIR", "EARLYDEV"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            if tag == "REJPAIR" {
                queued_pair(&e);
            } else {
                rejected(&e, false);
            }
        }
        if tag == "REJPAIR" {
            assert_eq!(count(&e,"SELECT count(*) FROM history g JOIN history d ON d.seq>g.seq CROSS JOIN review_transitions t
                WHERE g.action='assignment.issued' AND d.action='assignment.issued'
                AND g.subject->>'assignment_id'='G1' AND d.subject->>'assignment_id'='D1'
                AND g.subject->>'generation'='1' AND d.subject->>'generation'='1'
                AND t.event_id='reject' AND t.response->>'outcome'='recorded'
                AND greatest(g.at,d.at)<t.recorded_at"),1);
        }
        for pass in 0..3 {
            restart(&mut e, Some(&cfg));
            let v = flags(&e);
            let j = judge(&e, &format!("check-{pass}"), "01-01").1["outcome"].clone();
            let m = remote(&e, &api, "merge-b", 1, SHA2, 200);
            println!("P07 R44-3 tag={tag} pass={pass} violations={v} judgment={j} merge={m:?}");
            assert_eq!(
                (v, j, m),
                if tag == "REJPAIR" {
                    (0, json!("accepted"), (200, if pass == 0 { 2 } else { 0 }))
                } else {
                    (1, json!("not_accepted"), (409, 0))
                }
            );
        }
    }
}

#[path = "r45.rs"]
mod r45;
