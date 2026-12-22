//! PR #140 R31. Reuse main's receipts when supplied, and model the same
//! legacy row shapes in a disposable single-checkout CI database.
use super::*;

fn fourth_request() -> Value {
    let mut evt = r10_event("fourth", "reassign", SHA3, 0);
    evt["assignment_id"] = json!("G3");
    evt
}

#[test]
fn p07_r31_1_replay_prior_reassignment() {
    let Some(mut e) = start() else { return };
    if !old(&mut e, "REISSUE") {
        fixture_reassign(&e);
    }
    let mut saved = None;
    for pass in 0..2 {
        restart(&mut e, None);
        let q = e.post("assigner", REVIEW, &fourth_request());
        assert_eq!(q.0, 200, "{q:?}");
        assert_eq!(q.1["phase"], "Pending");
        assert_eq!(q.1["unauthorized_head_change"], true);
        assert_eq!(saved.get_or_insert(q.1.clone()), &q.1);
        let got = judge(&e, &format!("replay-{pass}"), "01-01");
        println!("P07 R31-1 pass={pass} query={} judgment={}", q.0, got.0);
        assert_eq!(got.0, 201, "{got:?}");
        assert_ne!(got.1["outcome"], "accepted");
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'action' IN ('submit','head_changed','replace','reassign') AND response->>'outcome'='recorded'"
            ),
            4
        );
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'action'='replace'"
            ),
            1
        );
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM assignment_heads WHERE role='guardrail' AND assignment_id='G3' AND generation=0"
            ),
            1
        );
        let mut extra = fourth_request();
        extra["event_id"] = json!("extra");
        assert_eq!(e.post("assigner", REVIEW, &extra).0, 409);
    }
}

fn fixture_wait(e: &Env, inside: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    if !inside {
        r19_branch(e, "late-observation", SHA2);
        r19_branch(e, "back", SHA1);
    }
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    assert_eq!(
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("approved", "G1", 0, SHA1, 1, false)
        )
        .0,
        202
    );
    if inside {
        r19_branch(e, "late-observation", SHA2);
        r19_branch(e, "back", SHA1);
        legacy_shape(
            e,
            "history",
            "DELETE FROM history WHERE action='review.guardrail_retired'",
            &[],
        );
    }
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'evidence_cut' WHERE action='assignment.issued'",
        &[],
    );
    legacy_shape(
        e,
        "evidence",
        "UPDATE evidence SET stored_at=(SELECT issued_at-interval '1 second' FROM assignments WHERE role='guardrail') WHERE evidence_id='late-observation'",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=(SELECT stored_at FROM evidence WHERE evidence_id='late-observation'),subject=subject-'repo_id' WHERE action='evidence.ingested' AND subject->>'evidence_id'='late-observation'",
        &[],
    );
}

fn assert_preissue(e: &Env, lost: bool, sha: &str, issue: &str, name: &str) {
    let got = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim(issue, "G1", 0, sha, 1, false),
    );
    let sent = e.post(
        "assigner",
        REVIEW,
        &r10_event("first-submit", "submit", sha, 0),
    );
    let q = r16_queue(e, "first-queue", 0, sha);
    let credit = got.1["counts_for_current_judgment"].clone();
    println!(
        "P07 R31-{name} lost={lost} credit={credit} submit={} queue={}",
        sent.0, q.0
    );
    assert_eq!(got.0, 200);
    assert_eq!(credit, !lost);
    assert_eq!(sent.0, if lost { 409 } else { 201 }, "{sent:?}");
    assert_eq!(q.0, if lost { 409 } else { 202 }, "{q:?}");
    assert_eq!(flags(e), 0);
    if lost {
        assert_eq!(r19_guard(e, 1, sha).0, 201);
        submit(e, 1, sha);
    }
}

#[test]
fn p07_r31_2_recorded_order_of_receipt() {
    for (tag, inside) in [("WAITIN", true), ("WAITOUT", false)] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            fixture_wait(&e, inside);
        }
        let proof=e.db().query_one("SELECT h.seq>g.seq,h.at<g.at FROM history h,history g WHERE h.subject->>'evidence_id'='late-observation' AND g.action='assignment.issued' AND g.subject->>'role'='guardrail'",&[]).unwrap();
        assert_eq!(
            (proof.get::<_, bool>(0), proof.get::<_, bool>(1)),
            (inside, true)
        );
        for _ in 0..2 {
            restart(&mut e, None);
        }
        assert_preissue(&e, inside, SHA1, "approved", "2");
    }
}

#[test]
fn p07_r31_3_reconcile_same_observation() {
    for phase in ["repeat-read-recovery", "single-read-recovery"] {
        push_sequence(PushCase::Shared(phase));
    }
}

#[test]
fn p07_r31_4_return_then_observe() {
    for (tag, release) in [("OUTBACK", false), ("OUTAWAY", true)] {
        for legacy in [false, true] {
            let Some(mut e) = start() else { return };
            if !legacy || !old(&mut e, tag) {
                return_to_work(&e, release, true);
            }
            for pass in 0..2 {
                if legacy || pass == 1 {
                    restart(&mut e, None);
                }
                let prev = if release { "D5" } else { "D4" };
                let result = assign(
                    &e,
                    "development",
                    "D2",
                    0,
                    "01-02",
                    SHA2,
                    json!({"assignment_id":prev,"generation":0}),
                );
                let changes = count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
                );
                println!(
                    "P07 R31-4 tag={tag} legacy={legacy} pass={pass} changes={changes} next={}",
                    result.0
                );
                assert_eq!(
                    (result.0, changes, flags(&e)),
                    (expected(pass, true), 0, 0),
                    "{result:?}"
                );
            }
        }
    }
}

fn reject_unbound(e: &Env, a: &str) {
    assert_eq!(r19_guard(e, 0, a).0, 201);
    submit(e, 0, a);
    assert_eq!(
        r10_verdict(e, "reject-a", a, 0, true)["phase"],
        "Correction"
    );
}
fn correction_on_other(e: &mut Env, shared: bool, a: &str, b: &str, mismatch: bool) {
    let (id, n, prev) = if shared {
        ("D3", 0, json!({"assignment_id":"D2","generation":0}))
    } else {
        ("D1", 2, json!({"assignment_id":"D1","generation":1}))
    };
    let issue=e.post("assigner","/v0/coordinator/assignments",&json!({"repo_id":"repo-a","role":"development","assignment_id":id,"generation":n,"task_id":"01-01","target_sha":b,"expected_current":prev,"branch_ref":"refs/heads/other","sprint_id":"POC-01","sprint_revision":5}));
    assert_eq!(issue.0, 201, "{issue:?}");
    assert_eq!(
        evidence(
            e,
            "switched",
            "branch_head",
            json!({"sha":if mismatch{a}else{b},"ref":"refs/heads/other","source_ref":"switched"})
        )
        .0,
        201
    );
    for pass in 0..2 {
        if pass == 1 {
            restart(e, None);
        }
        let got = r19_guard(e, 1, b);
        println!(
            "P07 R31-5 shared={shared} mismatch={mismatch} pass={pass} issue={}",
            got.0
        );
        assert_eq!(got.0, expected(pass, !mismatch), "{got:?}");
        if !mismatch {
            let started = e.post("assigner", REVIEW, &r10_event("corrected", "submit", b, 1));
            assert_eq!(started.0, expected(pass, true), "{started:?}");
        }
        assert_eq!(flags(e), 0);
        assert_eq!(
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("claim-reject-a", "G1", 0, a, 1, true)
            )
            .1["counts_for_current_judgment"],
            false
        );
    }
}

#[test]
fn p07_r31_5_rejected_before_binding() {
    for mismatch in [false, true] {
        let Some(mut e) = start() else { return };
        ready_sprint(&e, 4);
        r11_develop(&e, 0, SHA1);
        r22_reissue(&e, 1, false);
        let mut open = r10_event("open", "open", SHA1, 1);
        open["assignment_id"] = json!("D1");
        assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
        reject_unbound(&e, SHA1);
        r19_branch(&e, "new-ref", SHA2);
        correction_on_other(&mut e, false, SHA1, SHA2, mismatch);
    }
    push_sequence(PushCase::Shared("deferred-bind-rejected"));
}
#[test]
fn p07_r31_6_first_departure_wins() {
    for changed in [true, false] {
        for first in [false, true] {
            let Some(mut e) = start() else { return };
            ready_sprint(&e, 4);
            assert_eq!(
                assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
                201
            );
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            full_evidence(&e, SHA1, "all");
            r18_review(&e, "ext", SHA1, "approved", false);
            assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
            register_other(&e);
            let reject = || {
                assert_eq!(
                    e.post(
                        "gr-a",
                        "/v0/agent/reports",
                        &r10_claim("objection", "G1", 0, SHA1, 1, true)
                    )
                    .1["disposition"],
                    "current"
                );
            };
            if first {
                reject();
            }
            r19_branch(&e, "out", SHA2);
            if !first {
                reject();
            }
            r11_develop(&e, 1, if changed { SHA2 } else { SHA1 });
            r19_branch(&e, "back", SHA1);
            r11_develop(&e, 2, SHA1);
            for pass in 0..2 {
                if pass == 1 {
                    restart(&mut e, None);
                }
                for cross in [true, false] {
                    let got = if cross {
                        next_repo(&e, true)
                    } else {
                        assign(
                            &e,
                            "development",
                            "D2",
                            0,
                            "01-02",
                            SHA2,
                            json!({"assignment_id":"D1","generation":2}),
                        )
                    };
                    println!(
                        "P07 R31-6 changed={changed} first={first} pass={pass} cross={cross} next={}",
                        got.0
                    );
                    assert_eq!(got.0, expected(pass, !first), "{got:?}");
                }
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM history WHERE action='review.guardrail_retired'"
                    ),
                    1
                );
            }
        }
    }
}

fn assert_terminal(e: &Env, tag: &str, pass: u64) {
    let report = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("claim-blocked", "G1", 3, R16_LAST, 1, true),
    );
    let late = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("late-approval", "G1", 3, R16_LAST, 1, false),
    );
    println!(
        "P07 R31-7 tag={tag} pass={pass} current={} late={} violations={}",
        report.1["counts_for_current_judgment"],
        late.1["disposition"],
        flags(e)
    );
    assert_eq!(
        (report.0, report.1["counts_for_current_judgment"].clone()),
        (200, json!(false))
    );
    assert_eq!(late.1["disposition"], "preserved_late");
    assert_eq!(flags(e), 0);
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM review_transitions WHERE request->>'action'='submit'"
        ),
        4
    );
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:blocked'"
        ),
        1
    );
}
#[test]
fn p07_r31_7_preissue_final_rejection() {
    let Some(mut e) = start() else { return };
    if !old(&mut e, "PREFINAL") {
        let digest = r16_fourth(&e, false);
        assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
        assert_eq!(
            r10_verdict(&e, "blocked", R16_LAST, 3, true)["phase"],
            "Blocked"
        );
        legacy_shape(
            &e,
            "review_transitions",
            "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
            &[],
        );
        legacy_shape(
            &e,
            "history",
            "UPDATE history SET subject=subject-'evidence_cut' WHERE action='assignment.issued'",
            &[],
        );
        for (key, value) in [("last-out", SHA2), ("last-back", R16_LAST)] {
            assert_eq!(e.db().execute("INSERT INTO evidence(repo_id,evidence_id,kind,sha,body,ingested_by,stored_at)
 SELECT 'repo-a',$1,'branch_head',$2,$3,'fixture',issued_at FROM assignments WHERE assignment_id='G1' AND generation=3",
 &[&key,&value,&json!({"ref":"refs/heads/p07","sha":value,"source_ref":key})]).unwrap(),1);
        }
    }
    for pass in 0..2 {
        restart(&mut e, None);
        assert_terminal(&e, "PREFINAL", pass);
    }
    assert_eq!(r16_next(&e, true, false).0, 201);
    restart(&mut e, None);
    assert_eq!(r16_next(&e, true, false).0, 200);

    // This time the PR has no ref until after the terminal rejection.
    let Some(mut e) = start() else { return };
    let digest = two_task_review(&e, 5);
    for (index, sha) in [SHA1, SHA2, SHA3, R16_LAST].into_iter().enumerate() {
        let n = index as u64;
        if n > 0 {
            assert_eq!(
                assign(
                    &e,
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
            assert_eq!(r19_guard(&e, n, sha).0, 201);
            if n == 3 {
                r19_branch(&e, "left", SHA2);
                r19_branch(&e, "returned", sha);
            }
            submit(&e, n, sha);
        }
        assert_eq!(r16_checkpoint(&e, &digest, n, sha, false).0, 201);
        let key = if n == 3 {
            "blocked".to_owned()
        } else {
            format!("no-{n}")
        };
        assert_eq!(
            r10_verdict(&e, &key, sha, n, true)["phase"],
            if n == 3 { "Blocked" } else { "Correction" }
        );
        assert_eq!(r16_checkpoint(&e, &digest, n, sha, true).0, 201);
    }
    r11_develop(&e, 4, R16_LAST);
    assert_terminal(&e, "LATEBIND", 0);
    restart(&mut e, None);
    assert_terminal(&e, "LATEBIND", 1);
    assert_eq!(r16_next(&e, true, false).0, 201);
}

#[test]
fn p07_r31_8_dispute_after_transfer() {
    let Some(mut e) = start() else { return };
    accepted(&e, false);
    assert_eq!(transfer(&e).0, 201);
    r18_review(&e, "external-dispute", SHA1, "changes_requested", true);
    r17_prerequisite_denied(next_repo(&e, false));
    r18_review(&e, "clear", SHA1, "dismissed", true);
    r17_prerequisite_denied(next_repo(&e, false));
    assert_ne!(judge(&e, "no-review", "01-01").1["outcome"], "accepted");
    r18_review(&e, "external-approval", SHA1, "approved", true);
    r17_prerequisite_denied(next_repo(&e, false));
    restart(&mut e, None);
    let got = judge(&e, "renewed", "01-01");
    println!("P07 R31-8 judgment={} outcome={}", got.0, got.1["outcome"]);
    assert_eq!(got.1["outcome"], "accepted", "{got:?}");
    assert_eq!(
        count(
            &e,
            "SELECT count(*) FROM assignment_heads WHERE role='guardrail' AND assignment_id='G3' AND generation=0"
        ),
        1
    );
    assert_eq!(
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("claim-pass", "G1", 0, SHA1, 1, false)
        )
        .1["counts_for_current_judgment"],
        false
    );
    assert_eq!(next_repo(&e, false).0, 201);
    restart(&mut e, None);
    assert_eq!(next_repo(&e, false).0, 200);
}

#[test]
fn p07_r31_9_terminal_late_decision() {
    for tag in ["FINALFAIL", "BOTHFAIL"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            legacy_rejections(&e, tag);
        }
        let mut saved = None;
        for pass in 0..2 {
            restart(&mut e, None);
            let sent = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("late-ok", "G1", 3, R16_LAST, 1, false),
            );
            assert_eq!(sent.1["disposition"], "preserved_late");
            let mut evt = r10_event("decision-late", "approve", R16_LAST, 3);
            evt["report_id"] = json!("late-ok");
            evt["report_revision"] = json!(1);
            let got = e.post("assigner", REVIEW, &evt);
            println!(
                "P07 R31-9 tag={tag} pass={pass} status={} outcome={}",
                got.0, got.1["outcome"]
            );
            assert_eq!(got.0, expected(pass, true), "{got:?}");
            assert_eq!(got.1["outcome"], "preserved_late");
            assert_eq!(got.1["phase"], "Blocked");
            assert!(got.1["approved_head"].is_null() && !got.1["attempt_reference"].is_null());
            assert_eq!(saved.get_or_insert(got.1.clone()), &got.1);
            evt["event_id"] = json!("wrong");
            evt["report_revision"] = json!(2);
            assert_eq!(e.post("assigner", REVIEW, &evt).0, 409);
            assert_eq!(flags(&e), 1);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM events JOIN outbox USING(sprint_id,sprint_seq) WHERE assignment_id='G1' AND generation=3 AND report->'evidence' ? 'review-transition:blocked'"
                ),
                1
            );
        }
        let got = r16_next(&e, true, false);
        assert_eq!(got.0, 201, "{got:?}");
    }
}

fn fixture_reassign(e: &Env) {
    r10_start(e, 4);
    assert_eq!(
        assign(
            e,
            "development",
            "D1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
    let out = e.post(
        "assigner",
        REVIEW,
        &r10_event("second", "head_changed", SHA2, 1),
    );
    assert_eq!(out.0, 201, "{out:?}");
    age_all_reviews(e);
    let t = e.post(
        "assigner",
        REVIEW,
        &r10_event("expired", "timeout", SHA2, 1),
    );
    assert_eq!(t.1["replacement_candidate"], true, "{t:?}");
    let g2 = assign(e, "guardrail", "G2", 0, "01-01", SHA2, json!(null));
    assert_eq!(g2.0, 201, "{g2:?}");
    age_all_reviews(e);
    let mut timeout = r10_event("terminal", "timeout", SHA2, 0);
    timeout["assignment_id"] = json!("G2");
    let result = e.post("assigner", REVIEW, &timeout);
    assert_eq!(result.1["phase"], "Blocked", "{result:?}");
    assert_eq!(
        assign(
            e,
            "development",
            "D1",
            2,
            "01-01",
            SHA3,
            json!({"assignment_id":"D1","generation":1})
        )
        .0,
        201
    );
    let mut invalidate = r10_event("invalidate-c", "invalidate", SHA3, 0);
    invalidate["assignment_id"] = json!("G2");
    assert_eq!(e.post("assigner", REVIEW, &invalidate).0, 201);
    let g3 = assign(e, "guardrail", "G3", 0, "01-01", SHA3, json!(null));
    assert_eq!(g3.0, 201, "{g3:?}");
    let mut evt = r10_event("fourth", "reassign", SHA3, 0);
    evt["assignment_id"] = json!("G3");
    let result = e.post("assigner", REVIEW, &evt);
    assert_eq!(result.1["phase"], "Pending", "{result:?}");
    legacy_shape(
        e,
        "review_transitions",
        "DELETE FROM review_transitions WHERE request->>'action'='invalidate'",
        &[],
    );
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
        &[],
    );
}

#[path = "r32.rs"]
mod r32;
