//! Each sequence runs through the current HTTP API. In the isolated upgrade
//! run it also starts from databases written by the previous release. CI
//! reproduces the older receipt shapes in its disposable databases.
use super::*;
use serde_json::Value;

fn old(e: &mut Env, tag: &str) -> bool {
    let Ok(t) = std::env::var(format!("IEO_TEST_P07_LEGACY_{tag}")) else {
        return false;
    };
    drop(e.http_server.take());
    clone_legacy(e, &t);
    println!("P07 prior DB {tag}");
    true
}

fn count(e: &Env, query: &str) -> i64 {
    e.db().query_one(query, &[]).unwrap().get(0)
}

fn restart(e: &mut Env, github: Option<&ieo_coord::github_write::Config>) {
    drop(e.http_server.take());
    ieo_coord::api::migrate_for_service(&mut e.db(), github).unwrap();
    e.reopen_server(github.cloned());
}

fn submit(e: &Env, n: u64, sha: &str) {
    let res = e.post(
        "assigner",
        REVIEW,
        &r10_event(&format!("start-{n}"), "submit", sha, n),
    );
    assert_eq!(res.0, 201, "{res:?}");
}

fn merge(e: &Env, key: &str, n: u64, sha: &str) -> (u16, Value) {
    e.post_k(
        "judge",
        "/v0/coordinator/github/merge",
        key,
        &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":sha,
        "pull_request":7,"assignment_id":"D1","generation":n}),
    )
}

// Explicitly count each GET and PUT. A denied merge must not even create
// an intent. The mock always returns the requested head for the GET.
fn remote(
    e: &Env,
    api: &tiny_http::Server,
    key: &str,
    n: u64,
    sha: &str,
    put: u16,
) -> (u16, usize) {
    remote_on(e, api, key, n, sha, put, "p07")
}

fn remote_on(
    e: &Env,
    api: &tiny_http::Server,
    key: &str,
    n: u64,
    sha: &str,
    put: u16,
    branch: &str,
) -> (u16, usize) {
    observe_merge(e, api, sha, put, branch, || merge(e, key, n, sha))
}

fn observe_merge(
    e: &Env,
    api: &tiny_http::Server,
    sha: &str,
    put: u16,
    branch: &str,
    send: impl FnOnce() -> (u16, Value) + Send,
) -> (u16, usize) {
    let before = count(e, "SELECT count(*) FROM github_write_intents");
    let (result, calls) = std::thread::scope(|s| {
        let job = s.spawn(send);
        let mut calls = 0;
        while !job.is_finished() {
            let Some(r) = api
                .recv_timeout(std::time::Duration::from_millis(10))
                .unwrap()
            else {
                continue;
            };
            let (code, body) = match r.method() {
                tiny_http::Method::Get if calls == 0 && r.url().ends_with("/pulls/7") => (
                    200,
                    json!({"state":"open","number":7,"head":{"sha":sha,"ref":branch,"repo":{"full_name":"example/fixture"}},
                        "base":{"ref":"main","repo":{"full_name":"example/fixture"}}}),
                ),
                tiny_http::Method::Put if calls == 1 && r.url().ends_with("/pulls/7/merge") => {
                    (put, json!({"merged":put==200,"sha":MERGE}))
                }
                other => panic!("unexpected method {other:?}"),
            };
            r.respond(tiny_http::Response::from_string(body.to_string()).with_status_code(code))
                .unwrap();
            calls += 1;
        }
        (job.join().unwrap(), calls)
    });
    assert!(api.try_recv().unwrap().is_none());
    assert_eq!(
        count(e, "SELECT count(*) FROM github_write_intents") - before,
        i64::from(calls > 0)
    );
    if calls == 2 && put == 200 {
        assert_eq!(result.1["outcome"], "merged", "{result:?}");
    }
    (result.0, calls)
}

fn unbound(e: &Env) {
    ready_sprint(e, 4);
    assert_eq!(
        assign(e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    r19_open(e);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
}
fn turn(e: &Env) {
    r19_branch(e, "away", SHA2);
    r19_branch(e, "back", SHA1);
}
fn pre_submit(e: &Env) {
    unbound(e);
    let claim = r10_claim("early", "G1", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    turn(e);
    submit(e, 0, SHA1);
    let mut decision = r10_event("approve", "approve", SHA1, 0);
    decision["report_id"] = json!("early");
    decision["report_revision"] = json!(1);
    assert_eq!(
        e.post("assigner", REVIEW, &decision).1["approved_head"],
        SHA1
    );
    r11_evidence(e, SHA1, "early");
    r11_develop(e, 1, SHA1);
}

fn two_rounds(e: &Env, before_rejection: bool) {
    unbound(e);
    submit(e, 0, SHA1);
    if before_rejection {
        turn(e);
    }
    assert_eq!(r10_verdict(e, "no", SHA1, 0, true)["phase"], "Correction");
    if !before_rejection {
        turn(e);
    }
    assert_eq!(
        assign(
            e,
            "development",
            "D1",
            1,
            "01-01",
            SHA3,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(r19_guard(e, 1, SHA3).0, 201);
    submit(e, 1, SHA3);
    assert_eq!(r10_verdict(e, "yes", SHA3, 1, false)["phase"], "Approved");
    r11_evidence(e, SHA3, "final");
    r19_branch(e, "now", SHA3);
    r11_develop(e, 2, SHA3);
}

fn stopped(e: &Env, timeout: bool) {
    let digest = r16_fourth(e, false);
    assert_eq!(r16_checkpoint(e, &digest, 3, R16_LAST, true).0, 201);
    let result = if timeout {
        age_all_reviews(e);
        e.post(
            "assigner",
            REVIEW,
            &r10_event("stop", "timeout", R16_LAST, 3),
        )
        .1
    } else {
        r10_verdict(e, "stop", R16_LAST, 3, true)
    };
    assert_eq!(result["phase"], "Blocked", "{result:?}");
}

fn objection(e: &Env, hold: bool, simulate: bool) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    full_evidence(e, SHA1, "all");
    r18_review(e, "external", SHA1, "approved", false);
    let mut objection = r10_claim("vote", "G1", 0, SHA1, 3, !hold);
    if hold {
        objection["body"]["verdict"] = json!("needs_confirmation");
    }
    for n in [1, 3, 2] {
        let claim = if n == 3 && !simulate {
            objection.clone()
        } else {
            r10_claim("vote", "G1", 0, SHA1, n, false)
        };
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    }
    let decision = judge(e, "prior", "01-01");
    assert_eq!(decision.1["outcome"], "accepted", "{decision:?}");
    if simulate {
        // Model the old arrival-order verdict, which used revision 2.
        legacy_shape(
            e,
            "events",
            "UPDATE events SET report=$1 WHERE event_id='vote' AND event_revision=3",
            &[&objection],
        );
    }
}

fn correction(e: &Env) {
    r10_start(e, 4);
    assert_eq!(r16_queue(e, "waiting-a", 0, SHA1).0, 202);
    assert_eq!(r10_verdict(e, "no", SHA1, 0, true)["phase"], "Correction");
    r11_develop(e, 1, SHA2);
}

fn invalidate(e: &Env) {
    r10_start(e, 4);
    r11_develop(e, 1, SHA2);
    let got = e.post(
        "assigner",
        REVIEW,
        &r10_event("stop", "invalidate", SHA2, 0),
    );
    assert_eq!(got.1["phase"], "Blocked", "{got:?}");
}

// Test-only reconstruction of rows as saved by the single-checkout CI
// fixture. All real upgrade templates retain their original stored rows.
fn legacy_shape(e: &Env, table: &str, sql: &str, args: &[&(dyn postgres::types::ToSql + Sync)]) {
    let mut db = e.db();
    let mut tx = db.transaction().unwrap();
    tx.batch_execute(&format!("ALTER TABLE {table} DISABLE TRIGGER USER"))
        .unwrap();
    assert!(tx.execute(sql, args).unwrap() > 0);
    tx.batch_execute(&format!("ALTER TABLE {table} ENABLE TRIGGER USER"))
        .unwrap();
    tx.commit().unwrap();
}

// R26 scenarios
#[test]
fn p07_r26_1_pre_submission_gap() {
    let Some((init, config, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for legacy in [false, true] {
        let mut e = start_with_github(Some(config.clone())).unwrap();
        if legacy && old(&mut e, "PRESUB") {
            restart(&mut e, Some(&config));
        } else {
            pre_submit(&e);
        }
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, Some(&config));
            }
            let current = e
                .post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("early", "G1", 0, SHA1, 1, false),
                )
                .1["counts_for_current_judgment"]
                .clone();
            let new = r16_queue(&e, "after-ref", 0, SHA1).0;
            let got = remote(&e, &api, "after-return", 1, SHA1, 200);
            println!(
                "P07 R26-1 legacy={legacy} pass={pass} current={current} repro={new} merge={got:?}"
            );
            assert_eq!((current, new, got), (json!(false), 409, (409, 0)));
        }
    }
}

#[test]
fn p07_r26_2_prior_conditional_conflict() {
    for mode in ["CONFLICT", "OTHER", "REFUSED", "LIVE"] {
        let Some((mut e, config, _dir, api)) = github_before_submit() else {
            return;
        };
        if mode != "CONFLICT" || !old(&mut e, mode) {
            submit(&e, 0, SHA1);
            r10_verdict(&e, "ok", SHA1, 0, false);
            r11_evidence(&e, SHA1, "ok");
            if mode == "LIVE" {
                assert_eq!(remote(&e, &api, "conflict", 0, SHA1, 409), (409, 2));
            } else {
                legacy_shape(
                    &e,
                    "review_transitions",
                    "UPDATE review_transitions SET history_cut=NULL, evidence_cut=NULL",
                    &[],
                );
                let pr = if mode == "OTHER" { 8i64 } else { 7 };
                let req = json!({"merge":true,"branch":"p07","repository":"example/fixture","candidate":{
                    "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":pr,
                    "head_sha":SHA1,"assignment_id":"D1","generation":0}});
                let result =
                    json!({"outcome":"refused","github_status":if mode=="REFUSED"{403}else{409}});
                e.db().execute("INSERT INTO github_write_intents VALUES('repo-a','conflict',$1,'judge',$2,$3)",&[&pr,&req,&result]).unwrap();
            }
        }
        let receipt = |e: &Env| {
            e.db()
                .query_one(
                    "SELECT result FROM github_write_intents WHERE request_id='conflict'",
                    &[],
                )
                .unwrap()
                .get::<_, Value>(0)
        };
        let original = receipt(&e);
        restart(&mut e, Some(&config));
        r19_branch(&e, "back", SHA1);
        restart(&mut e, Some(&config));
        let changes = count(
            &e,
            "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
        );
        let got = remote(&e, &api, "after-conflict", 0, SHA1, 200);
        println!("P07 R26-2 mode={mode} departures={changes} merge={got:?}");
        assert_eq!(receipt(&e), original);
        assert_eq!(
            (changes, got),
            if matches!(mode, "LIVE" | "CONFLICT") {
                (1, (409, 0))
            } else {
                (0, (200, 2))
            }
        );
    }
}

#[test]
fn p07_r26_3_prior_round_window() {
    let Some((init, config, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for before in [false, true] {
        for legacy in [false, true] {
            let mut e = start_with_github(Some(config.clone())).unwrap();
            if !legacy || !old(&mut e, if before { "OLDROUND" } else { "ALLOWED" }) {
                two_rounds(&e, before);
            }
            for pass in 1..=2 {
                restart(&mut e, Some(&config));
                let flags = count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE response->>'unauthorized_head_change'='true'",
                );
                let result = remote(&e, &api, &format!("after-round-{pass}"), 2, SHA3, 200);
                println!(
                    "P07 R26-3 legacy={legacy} before={before} pass={pass} flags={flags} merge={result:?}"
                );
                assert_eq!(flags, i64::from(before));
                assert_eq!(
                    result,
                    if before {
                        (409, 0)
                    } else if pass == 1 {
                        (200, 2)
                    } else {
                        (200, 0)
                    }
                );
            }
        }
    }
}

#[test]
fn p07_r26_4_prior_judgment_used_lower_revision() {
    for hold in [false, true] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, if hold { "HOLD" } else { "REJECT" }) {
            objection(&e, hold, true);
        }
        for pass in 1..=2 {
            restart(&mut e, None);
            let next = r13_next(&e, false);
            println!("P07 R26-4 hold={hold} pass={pass} next={}", next.0);
            r17_prerequisite_denied(next);
            assert_eq!(
                count(&e, "SELECT count(*) FROM assignments WHERE task_id='01-02'"),
                0
            );
        }
        assert_eq!(judge(&e, "actual", "01-01").1["outcome"], "not_accepted");
        let got = e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("vote", "G1", 0, SHA1, 4, false),
        );
        assert_eq!(got.0, 202);
        assert_eq!(judge(&e, "fixed", "01-01").1["outcome"], "accepted");
        assert_eq!(r13_next(&e, false).0, 201);
    }
}

#[test]
fn p07_r26_5_unordered_is_not_a_departure() {
    for changed in [false, true] {
        let Some((init, config, _dir, api)) = github_before_submit() else {
            return;
        };
        drop(init);
        let mut e = start_with_github(Some(config.clone())).unwrap();
        if !old(&mut e, "MULTIPUSH") {
            r24_seed(&mut e, "AMBIGUOUS");
            e.reopen_github_server(config.clone());
            r11_develop(&e, 1, SHA3);
            // Prior releases had no observation of these two writes.
            legacy_shape(
                &e,
                "history",
                "DELETE FROM history WHERE action='review.remote_head'",
                &[],
            );
            assert_eq!(r19_guard(&e, 0, SHA3).0, 201);
            submit(&e, 0, SHA3);
            r10_verdict(&e, "ok", SHA3, 0, false);
            r11_evidence(&e, SHA3, "checks");
        }
        restart(&mut e, Some(&config));
        let sha: String = e
            .db()
            .query_one(
                "SELECT target_sha FROM assignments WHERE role='guardrail'",
                &[],
            )
            .unwrap()
            .get(0);
        let pending = remote(&e, &api, "pending-legacy", 1, &sha, 200);
        if changed {
            r19_branch(&e, "another", SHA1);
        }
        r19_branch(&e, "confirmed", &sha);
        restart(&mut e, Some(&config));
        let changes = count(
            &e,
            "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
        );
        let got = remote(&e, &api, "confirmed-new", 1, &sha, 200);
        println!(
            "P07 R26-5 changed={changed} pending={pending:?} departures={changes} merge={got:?}"
        );
        assert_eq!(pending, (409, 0));
        assert_eq!(changes, i64::from(changed));
        assert_eq!(got, if changed { (409, 0) } else { (200, 2) });
    }
}

fn remove_stop_notice(e: &Env) {
    // Drop the fixture notification too, as the original version
    // had only the stop receipt. Rebuild it once on startup.
    legacy_shape(e,"outbox","DELETE FROM outbox WHERE (sprint_id,sprint_seq) IN
        (SELECT sprint_id,sprint_seq FROM events WHERE report->'evidence' ? 'review-transition:stop')",&[]);
    legacy_shape(
        e,
        "events",
        "DELETE FROM events WHERE report->'evidence' ? 'review-transition:stop'",
        &[],
    );
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL,response=response-'decision_event_id'-'next_owner'-'resume_condition' WHERE event_id='stop'",
        &[],
    );
}

#[test]
fn p07_r26_6_terminal_owner_handoff() {
    for timeout in [false, true] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, if timeout { "TIMEOUT" } else { "FOURTH" }) {
            stopped(&e, timeout);
            remove_stop_notice(&e);
        }
        let original = |e: &Env| {
            e.db()
                .query_one(
                    "SELECT response FROM review_transitions WHERE event_id='stop'",
                    &[],
                )
                .unwrap()
                .get::<_, Value>(0)
        };
        let receipt = original(&e);
        assert!(receipt.get("decision_event_id").is_none());
        for _ in 0..2 {
            restart(&mut e, None);
        }
        let observe = |n: i32, outcome: &str| {
            e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-r16-3',$1,'[]',$2)",&[&n,&outcome]).unwrap();
        };
        observe(2, "unknown");
        assert_eq!(r16_next(&e, true, timeout).0, 409);
        observe(3, "accepted");
        let next = r16_next(&e, true, timeout);
        println!("P07 R26-6 timeout={timeout} unresolved=409 next={}", next.0);
        assert_eq!(next.0, 201, "{next:?}");
        restart(&mut e, None);
        assert_eq!(r16_next(&e, true, timeout).0, 200);
        assert_eq!(original(&e), receipt);
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM history WHERE action='review.stop_restored'"
            ),
            1
        );
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE report->'evidence' ? 'review-transition:stop'"
            ),
            1
        );
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM history WHERE action='guardrail.handoff'"
            ),
            1
        );
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM events WHERE scope_role='coordinator' AND assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:stop'"
            ),
            1
        );
    }
}

fn omit_departure(e: &Env) {
    legacy_shape(
        e,
        "review_transitions",
        "DELETE FROM review_transitions WHERE request->>'action'='development_changed'",
        &[],
    );
    if count(
        e,
        "SELECT count(*) FROM history WHERE action='review.guardrail_retired'",
    ) > 0
    {
        legacy_shape(
            e,
            "history",
            "DELETE FROM history WHERE action='review.guardrail_retired'",
            &[],
        );
    }
}

#[test]
fn p07_r26_7_correction_retires_the_rejected_candidate() {
    let Some(mut e) = start() else { return };
    if !old(&mut e, "CORRECTION") {
        correction(&e);
        omit_departure(&e);
    }
    for pass in 1..=2 {
        restart(&mut e, None);
        let report = |id| {
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim(id, "G1", 0, SHA1, 1, true),
            )
            .1
        };
        let current = report("claim-no")["counts_for_current_judgment"].clone();
        let late = report("later")["disposition"].clone();
        let repro = r16_queue(&e, "late-repro", 0, SHA1).0;
        println!("P07 R26-7 pass={pass} current={current} report={late} repro={repro}");
        assert_eq!(
            (current, late, repro),
            (json!(false), json!("preserved_late"), 409)
        );
        r16_no_runs(&e, "waiting-a", 0, SHA1);
    }
    assert_eq!(r19_guard(&e, 1, SHA2).0, 201);
    submit(&e, 1, SHA2);
    let got = r10_verdict(&e, "correct", SHA2, 1, false);
    assert_eq!(got["unauthorized_head_change"], false);
    assert_eq!(got["approved_head"], SHA2);
}

#[test]
fn p07_r26_8_reassignment_is_stable_across_upgrade() {
    for times in [1, 2] {
        reassignment_confirmation(times);
    }
}

fn legacy_invalidation(e: &mut Env) {
    if !old(e, "INVALID") {
        invalidate(e);
        omit_departure(e);
        legacy_shape(
            e,
            "review_transitions",
            "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL,response=response-'revoked_assignment' WHERE event_id='stop'",
            &[],
        );
        e.db()
            .execute(
                "INSERT INTO assignment_heads VALUES('repo-a','guardrail','G1',0)",
                &[],
            )
            .unwrap();
    }
}

#[test]
fn p07_r26_9_preserve_invalidation_and_restore_successor() {
    let Some(mut e) = start() else { return };
    legacy_invalidation(&mut e);
    for pass in 1..=2 {
        restart(&mut e, None);
        let late = e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("old", "G1", 0, SHA1, 1, false),
        );
        let owners = count(
            &e,
            "SELECT count(*) FROM assignment_heads WHERE role='guardrail'",
        );
        println!(
            "P07 R26-9 pass={pass} owners={owners} old={}",
            late.1["disposition"]
        );
        assert_eq!(owners, 0);
        assert_eq!(late.1["disposition"], "preserved_late");
        assert_eq!(late.1["counts_for_current_judgment"], false);
    }
    let got = assign(&e, "guardrail", "G1", 1, "01-01", SHA2, json!(null));
    assert_eq!(got.0, 201, "{got:?}");
    restart(&mut e, None);
    assert_eq!(
        count(
            &e,
            "SELECT count(*) FROM assignment_heads WHERE assignment_id='G1' AND generation=1"
        ),
        1
    );
    let new = e.post("assigner", REVIEW, &r10_event("new", "reassign", SHA2, 1));
    assert_eq!(new.0, 201, "{new:?}");
    assert_eq!(new.1["unauthorized_head_change"], true);
}

#[path = "r27.rs"]
pub(super) mod r27;

#[path = "r28.rs"]
mod r28;

// R58-1: older coordinators recorded invalidate(B) without development_changed.
#[test]
fn p07_r59_1_return_after_legacy_invalidation() {
    returned_candidate(true);
}

#[test]
fn p07_r59_1_return_after_current_invalidation() {
    returned_candidate(false);
}

fn returned_candidate(legacy: bool) {
    let Some(mut e) = start() else { return };
    if legacy {
        legacy_invalidation(&mut e);
    } else {
        invalidate(&e);
    }
    restart(&mut e, None);
    let owners = "SELECT count(*) FROM assignment_heads WHERE role='guardrail'";
    assert_eq!(count(&e, owners), 0);
    r11_develop(&e, 2, SHA1);
    r19_branch(&e, "back-a", SHA1);
    let successor = |e: &Env| assign(e, "guardrail", "G1", 1, "01-01", SHA1, json!(null));
    let stop = r10_event("again-a", "invalidate", SHA1, 0);
    let next = r10_event("new-a", "reassign", SHA1, 1);
    let denied = successor(&e);
    assert_eq!(denied.0, 409, "{denied:?}");
    let blocked = e.post("assigner", REVIEW, &stop);
    println!(
        "P07 R59-1 legacy={legacy} before_match={} invalidate={}",
        denied.0, blocked.0
    );
    assert_eq!(blocked.0, 201, "{blocked:?}");
    assert_eq!(blocked.1["phase"], "Blocked");
    assert_eq!(blocked.1["unauthorized_head_change"], true);
    assert_eq!(blocked.1["approved_head"], Value::Null);
    restart(&mut e, None);
    assert_eq!(e.post("assigner", REVIEW, &stop), (200, blocked.1));
    r19_branch(&e, "away-at-issue", SHA2);
    assert_eq!(successor(&e).0, 409);
    assert_eq!(count(&e, owners), 0);
    r19_branch(&e, "return-at-issue", SHA1);
    let issued = successor(&e);
    assert_eq!(issued.0, 201, "{issued:?}");
    r19_branch(&e, "away-at-review", SHA2);
    assert_eq!(e.post("assigner", REVIEW, &next).0, 409);
    r19_branch(&e, "return-at-review", SHA1);
    let fresh = e.post("assigner", REVIEW, &next);
    assert_eq!(fresh.0, 201, "{fresh:?}");
    assert_eq!(fresh.1["phase"], "Pending");
    assert_eq!(fresh.1["unauthorized_head_change"], true);
    assert_eq!(fresh.1["approved_head"], Value::Null);
    restart(&mut e, None);
    assert_eq!(successor(&e).0, 200);
    assert_eq!(e.post("assigner", REVIEW, &next), (200, fresh.1));
    let late = r10_verdict(&e, "late-zero", SHA1, 0, false);
    assert_eq!(late["outcome"], "preserved_late");
    assert_eq!(late["phase"], "Pending");
    assert_eq!(late["approved_head"], Value::Null);
    assert_eq!(late["unauthorized_head_change"], true);
    assert_eq!(count(&e, owners), 1);
    assert_eq!(
        count(
            &e,
            "SELECT count(*) FROM assignment_heads WHERE assignment_id='G1' AND generation=1"
        ),
        1
    );
    assert_eq!(
        count(
            &e,
            "SELECT count(*) FROM history WHERE action='assignment.issued' AND subject->>'assignment_id'='G1' AND subject->>'generation'='1'"
        ),
        1
    );
    assert_eq!(
        count(
            &e,
            "SELECT count(*) FROM review_transitions WHERE request->>'action'='reassign' AND response->>'outcome'='recorded'"
        ),
        1
    );
    println!(
        "P07 R59-1 legacy={legacy} mismatch=409x2 issue=201 reassign=201 replay=200x3 successor=1 transition=1 stale=preserved_late phase=Pending violation=true approved=null"
    );
}

// Compare the first timeout notice before a later assignment can emit G5.
// The verified document also backs the client outbox (r10_decision).
fn timeout_advice_matches(report: &Value, spent: u64) -> bool {
    let resume = report["resume_condition"].as_str().unwrap();
    let choice = &report["body"]["options"][1];
    let impact = choice["impact"].as_str().unwrap();
    assert_eq!(report["decision"]["default_action"], "정지 유지");
    assert_eq!(report["decision"]["recommendation"], "정지 유지");
    assert_eq!(report["next_owner"], "user");
    assert_eq!(
        report["decision"]["options"][1],
        format!("{}: {impact}", choice["label"].as_str().unwrap())
    );
    if spent == 4 {
        [
            "독립 검토 4회",
            "소진",
            "새 SHA",
            "배정 상한",
            "만으로",
            "검토 정책 변경",
            "별도 승인",
            "정책 반영",
        ]
        .iter()
        .all(|term| resume.contains(term) && impact.contains(term))
            && resume.contains("재개할 수 없다")
            && choice["label"] == "검토 정책 재결정"
    } else {
        assert_eq!(spent, 2);
        ["동일 후보", "개발 head", "무효화", "예산"]
            .iter()
            .all(|term| resume.contains(term))
            && !resume.contains("독립 검토 4회")
            && !impact.contains("독립 검토 4회")
            && impact.contains("후속 후보")
    }
}

fn finish_replacement(e: &Env, spent: u64) -> Value {
    let heads = [SHA1, SHA2, SHA3];
    let n = spent - 1;
    r11_replacement(e, 4, &heads[..n as usize]);
    age_all_reviews(e);
    r10_event("stop", "timeout", heads[n as usize - 1], n)
}

#[test]
fn p07_r65_1_first_timeout_decision_precedes_any_assignment_limit() {
    let mut wrong = Vec::new();
    for (regular, spent) in [(false, 2), (true, 4), (false, 4)] {
        let Some(mut e) = start() else { return };
        let n = spent - 1;
        let stop = if regular {
            review_four_rounds(&e, false, 3);
            age_all_reviews(&e);
            r10_event("stop", "timeout", R16_LAST, n)
        } else {
            finish_replacement(&e, spent)
        };
        let (status, receipt) = e.post("assigner", REVIEW, &stop);
        assert_eq!(status, 201, "{receipt:?}");
        assert_eq!(receipt["phase"], "Blocked");
        assert_eq!(receipt["replacement_candidate"], false);
        let id = receipt["decision_event_id"].as_str().unwrap();
        let notice = r10_decision(&e, id);
        assert_eq!(receipt["resume_condition"], notice["resume_condition"]);
        let advice = timeout_advice_matches(&notice, spent);
        if !advice {
            wrong.push((regular, spent));
        }
        r11_check_decision_counts(&e, spent as i64);
        restart(&mut e, None);
        assert_eq!(e.post("assigner", REVIEW, &stop), (200, receipt.clone()));
        assert_eq!(r10_decision(&e, id), notice);
        r11_check_decision_counts(&e, spent as i64);

        let next = "4444444444444444444444444444444444444444";
        r11_develop(&e, if regular { spent } else { n }, next);
        let inv = e.post(
            "assigner",
            REVIEW,
            &r10_event("changed", "invalidate", next, n),
        );
        assert_eq!(inv.0, 201, "{inv:?}");
        let req = assign(&e, "guardrail", "G1", spent, "01-01", next, json!(null));
        let issued = if spent == 2 { 201 } else { 409 };
        assert_eq!(req.0, issued, "{req:?}");
        if spent == 4 {
            assert_eq!(code(&req.1), "OWNERSHIP_CONFLICT");
            r11_check_decision_counts(&e, 4);
        }
        println!(
            "P07 R65-1 live regular={regular} spent={spent} advice={advice} decision=1 client=1 replay=200 changed=201 new={issued}"
        );
    }
    assert!(wrong.is_empty(), "incorrect first notice: {wrong:?}");
}

#[test]
fn p07_r65_1_restore_timeout_decision_at_original_round() {
    let mut wrong = Vec::new();
    for (regular, spent) in [(false, 2), (true, 4), (false, 4)] {
        let Some(mut e) = start() else { return };
        if !(regular && old(&mut e, "TIMEOUT")) {
            if regular {
                stopped(&e, true);
            } else {
                let stop = finish_replacement(&e, spent);
                assert_eq!(e.post("assigner", REVIEW, &stop).1["phase"], "Blocked");
                if spent == 2 {
                    // The task has already reached four reviews at migration,
                    // but the missing notice belongs to its second round.
                    r11_develop(&e, 1, SHA2);
                    assert_eq!(
                        e.post(
                            "assigner",
                            REVIEW,
                            &r10_event("move", "invalidate", SHA2, 1)
                        )
                        .0,
                        201
                    );
                    assert_eq!(
                        assign(&e, "guardrail", "G1", 2, "01-01", SHA2, json!(null)).0,
                        201
                    );
                    assert_eq!(
                        e.post("assigner", REVIEW, &r10_event("back", "reassign", SHA2, 2))
                            .1["phase"],
                        "Pending"
                    );
                    assert_eq!(
                        r10_verdict(&e, "changes", SHA2, 2, true)["phase"],
                        "Correction"
                    );
                    r11_develop(&e, 2, SHA3);
                    assert_eq!(r19_guard(&e, 3, SHA3).0, 201);
                    submit(&e, 3, SHA3);
                }
            }
            remove_stop_notice(&e);
        }
        let row = e
            .db()
            .query_one(
                "SELECT request,response FROM review_transitions WHERE event_id='stop'",
                &[],
            )
            .unwrap();
        let request: Value = row.get(0);
        let original: Value = row.get(1);
        assert!(original.get("decision_event_id").is_none());
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('submit','replace','reassign','head_changed') AND response->>'outcome'='recorded'"
            ),
            4
        );
        let mut first = None;
        for _ in 0..2 {
            restart(&mut e, None);
            assert_eq!(
                e.post("assigner", REVIEW, &request),
                (200, original.clone())
            );
            let id: String = e.db().query_one("SELECT event_id FROM events WHERE report_type='decision_request' AND report->'evidence' ? 'review-transition:stop'", &[]).unwrap().get(0);
            let notice = r10_decision(&e, &id);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM history WHERE action='review.stop_restored'"
                ),
                1
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE report_type='decision_request' AND destination='client'"
                ),
                1
            );
            assert_eq!(first.get_or_insert_with(|| notice.clone()), &notice);
        }
        let advice = timeout_advice_matches(&first.unwrap(), spent);
        if !advice {
            wrong.push((regular, spent));
        }
        println!(
            "P07 R65-1 restored regular={regular} spent={spent} at_migration=4 advice={advice} decision=1 client=1 link=1 replay=200x2 original=true"
        );
    }
    assert!(wrong.is_empty(), "incorrect restored notice: {wrong:?}");
}
