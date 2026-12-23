//! R32. Main's original HTTP rows are the upgrade fixtures. The normal
//! single-checkout CI substitutes only shapes that it cannot create today.
use super::*;

fn dependent(e: &Env) -> (u16, Value) {
    assign(
        e,
        "development",
        "D2",
        0,
        "01-02",
        SHA2,
        json!({"assignment_id":"D3","generation":0}),
    )
}

fn changes(e: &Env) -> i64 {
    count(
        e,
        "SELECT count(*) FROM review_transitions WHERE request->>'action'='development_changed'",
    )
}

fn clear_legacy_cursors(e: &Env) {
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'evidence_cut' WHERE action='assignment.issued'",
        &[],
    );
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET history_cut=NULL,evidence_cut=NULL",
        &[],
    );
}

fn no_old_cursors(e: &Env) {
    clear_legacy_cursors(e);
    legacy_shape(
        e,
        "history",
        "DELETE FROM history WHERE action='review.branch_bound'",
        &[],
    );
}

fn delayed_binding(e: &Env, wait: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    r22_reissue(e, 1, false);
    let mut open = r10_event("open", "open", SHA1, 1);
    open["assignment_id"] = json!("D1");
    assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
    submit(e, 0, SHA1);
    assert_eq!(r10_verdict(e, "ok", SHA1, 0, false)["approved_head"], SHA1);
    r22_reissue(e, 2, true);
    turn(e);
    no_old_cursors(e);
    if wait {
        // The issuance started first, but its row was appended last.
        legacy_shape(e,"history","UPDATE history SET seq=nextval(pg_get_serial_sequence('history','seq'))
            WHERE action='assignment.issued' AND subject->>'assignment_id'='D1' AND subject->>'generation'='2'",&[]);
    }
    r11_evidence(e, SHA1, "all");
}

#[test]
fn p07_r32_1_waiting_first_binding() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, wait) in [("AFTERBIND", false), ("WAITBIND", true)] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            delayed_binding(&e, wait);
        }
        // Both transactions started in the same order in the two cases.
        // Only journal order decides whether the old ref still counted.
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            let observations = count(
                &e,
                "SELECT count(*) FROM history h JOIN evidence ev
                ON ev.repo_id='repo-a' AND ev.evidence_id IN ('away','back')
                WHERE h.action='assignment.issued' AND h.subject->>'assignment_id'='D1'
                  AND h.subject->>'generation'='2' AND h.at<ev.stored_at
                  AND h.seq>review_observation_seq(ev.repo_id,ev.seq,true)",
            );
            assert_eq!(observations, if wait { 2 } else { 0 });
            let current = e
                .post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("claim-ok", "G1", 0, SHA1, 1, false),
                )
                .1["counts_for_current_judgment"]
                .clone();
            let verdict = judge(&e, &format!("again-{pass}"), "01-01").1["outcome"].clone();
            let n = changes(&e);
            let violations = flags(&e);
            if wait {
                let repro = r16_queue(&e, "old-queue", 0, SHA1).0;
                let merge = remote_on(&e, &api, "existing", 2, SHA1, 200, "other");
                let intents = count(&e, "SELECT count(*) FROM github_write_intents");
                println!(
                    "P07 R32-1 tag={tag} pass={pass} observations={observations} changes={n} violations={violations} current={current} repro={repro} verdict={verdict} merge={merge:?} intents={intents}"
                );
                assert_eq!(
                    (n, violations, current, repro, verdict, merge, intents),
                    (1, 1, json!(false), 409, json!("not_accepted"), (409, 0), 0)
                );
            } else {
                println!(
                    "P07 R32-1 tag={tag} pass={pass} observations={observations} changes={n} violations={violations} current={current} verdict={verdict}"
                );
                assert_eq!(
                    (n, violations, current, verdict),
                    (0, 0, json!(true), json!("accepted"))
                );
            }
        }
    }
}

fn transfer_both(e: &Env) {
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
}

fn first_cut(e: &Env) -> i64 {
    count(
        e,
        "SELECT coalesce(max(h_cut),0) FROM review_handoff_cut('repo-a','POC-01','01-01',repeat('1',40))",
    )
}
#[test]
fn p07_r32_2_reconsideration_keeps_both_transfers() {
    for legacy in [true, false] {
        for before in [true, false] {
            let Some(mut e) = start() else { return };
            if !legacy || !old(&mut e, "BOTHMOVED") {
                transfer_both(&e);
            }
            if legacy {
                restart(&mut e, None);
            }
            let cut = first_cut(&e);
            assert!(cut > 0);
            if before {
                turn(&e);
            }
            r18_review(&e, "dispute", SHA1, "changes_requested", true);
            r17_prerequisite_denied(dependent(&e));
            r18_review(&e, "dismiss", SHA1, "dismissed", true);
            r17_prerequisite_denied(dependent(&e));
            assert_ne!(judge(&e, "withdrawn", "01-01").1["outcome"], "accepted");
            r18_review(&e, "renew", SHA1, "approved", true);
            r17_prerequisite_denied(dependent(&e));
            let j = judge(&e, "j2", "01-01");
            assert_eq!(j.1["outcome"], "accepted", "{j:?}");
            if !before {
                turn(&e);
            }
            assert_eq!(changes(&e), 0);
            for pass in 0..2 {
                restart(&mut e, None);
                let next = dependent(&e);
                let stable = first_cut(&e) == cut;
                let n = changes(&e);
                let violations = flags(&e);
                println!(
                    "P07 R32-2 legacy={legacy} before={before} pass={pass} stable={stable} changes={n} violations={violations} next={}",
                    next.0
                );
                assert_eq!(
                    (stable, n, violations, next.0),
                    (true, 0, 0, expected(pass, true)),
                    "{next:?}"
                );
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM assignment_heads WHERE role='guardrail' AND assignment_id='G3'"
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
            }
        }
    }
}

fn delayed_handoff_observation(e: &Env) {
    transfer_both(e);
    turn(e);
    no_old_cursors(e);
    legacy_shape(
        e,
        "evidence",
        "UPDATE evidence SET stored_at=(SELECT issued_at-interval '1 millisecond' FROM assignments WHERE assignment_id='G3') WHERE evidence_id='away'",
        &[],
    );
    legacy_shape(e,"history","UPDATE history SET at=(SELECT stored_at FROM evidence WHERE evidence_id='away'),subject=subject-'repo_id'
      WHERE action='evidence.ingested' AND subject->>'evidence_id'='away'",&[]);
}

#[test]
fn p07_r32_3_handoff_observation_has_one_boundary() {
    let Some(mut e) = start() else { return };
    if !old(&mut e, "WAITMOVE") {
        delayed_handoff_observation(&e);
    }
    for pass in 0..2 {
        restart(&mut e, None);
        if pass == 0 {
            register_other(&e);
        }
        assert_eq!(count(&e,"SELECT count(*) FROM review_handoff_cut('repo-a','POC-01','01-01',repeat('1',40)) c
            JOIN evidence e ON e.evidence_id='away' WHERE c.e_cut IS NULL AND e.stored_at<c.until_time
            AND review_observation_seq(e.repo_id,e.seq,true)>c.h_cut"),1);
        let same = dependent(&e);
        let cross = next_repo(&e, true);
        let n = changes(&e);
        let violation = flags(&e);
        println!(
            "P07 R32-3 pass={pass} after_transfer=1 same={} cross={} changes={n} violations={violation}",
            same.0, cross.0
        );
        let ok = expected(pass, true);
        assert_eq!(
            (same.0, cross.0, n, violation),
            (ok, ok, 0, 0),
            "{same:?} {cross:?}"
        );
    }
}

fn explicit_cap(e: &Env, end: bool) {
    cap(e, end);
    let req = r10_event("proposal", "invalidate", SHA1, 3);
    legacy_shape(e,"review_transitions","UPDATE review_transitions SET request=$1,response=response||jsonb_build_object('outcome','recorded')
        WHERE event_id='proposal'", &[&req]);
}

#[test]
fn p07_r32_4_actual_stop_and_unused_proposal() {
    for explicit in [true, false] {
        for mode in [
            "active",
            "missing",
            "unknown",
            "accepted",
            "closed",
            "not_accepted",
        ] {
            let Some(mut e) = start() else { return };
            let end = mode != "active";
            let tag = match (explicit, end) {
                (true, true) => "INVALIDEND",
                (true, false) => "INVALIDRUN",
                (false, true) => "CAPEND",
                (false, false) => "CAPRUN",
            };
            if !old(&mut e, tag) {
                if explicit {
                    explicit_cap(&e, end);
                } else {
                    cap(&e, end);
                }
            }
            if !matches!(mode, "active" | "closed") {
                unclaimed(&e, "G1", 4, SHA1, mode);
            }
            let original: Value = e
                .db()
                .query_one(
                    "SELECT response FROM review_transitions WHERE event_id='proposal'",
                    &[],
                )
                .unwrap()
                .get(0);
            let allow = matches!(mode, "closed" | "not_accepted");
            for pass in 0..2 {
                restart(&mut e, None);
                stopped_once(&e);
                let event = if explicit {
                    r10_event("proposal", "invalidate", SHA1, 3)
                } else {
                    r10_event("proposal", "head_changed", SHA1, 4)
                };
                let replay = e.post("assigner", REVIEW, &event);
                assert_eq!(replay, (200, original.clone()));
                let fifth = e.post("assigner", REVIEW, &r10_event("extra", "submit", SHA1, 4));
                assert!(
                    fifth.0 == 409 || fifth.1["outcome"] == "blocked",
                    "{fifth:?}"
                );
                let next = assign(
                    &e,
                    "guardrail",
                    "G2",
                    0,
                    "01-02",
                    SHA2,
                    json!({"assignment_id":"G1","generation":4}),
                );
                let pins = handoffs(&e);
                println!(
                    "P07 R32-4 tag={tag} mode={mode} pass={pass} attempts=4 decisions=1 replay=200 fifth={} next={} pins={pins}",
                    fifth.0, next.0
                );
                assert_eq!(
                    (next.0, pins),
                    (expected(pass, allow), i64::from(allow)),
                    "{next:?}"
                );
                issued_once(&e, allow);
                stopped_once(&e);
            }
        }
    }
}

fn idle_approval(e: &Env) {
    review_four_rounds(e, false, 3);
    assert_eq!(
        r10_verdict(e, "yes", R16_LAST, 3, false)["approved_head"],
        R16_LAST
    );
    r11_evidence(e, R16_LAST, "all");
    let j = judge(e, "prior", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
}
#[test]
fn p07_r32_5_accepted_after_last_takeover() {
    for legacy in [true, false] {
        for mode in [
            "missing",
            "unknown",
            "accepted",
            "withdrawn",
            "closed",
            "not_accepted",
        ] {
            let Some(mut e) = start() else { return };
            if !legacy || !old(&mut e, "ACCEPTIDLE") {
                idle_approval(&e);
            }
            match mode {
                "closed" => {}
                "withdrawn" => {
                    if legacy {
                        restart(&mut e, None);
                    }
                    r18_review(&e, "withdraw", R16_LAST, "changes_requested", true);
                }
                _ => unclaimed(&e, "G1", 3, R16_LAST, mode),
            }
            let allow = matches!(mode, "closed" | "not_accepted");
            for pass in 0..2 {
                if legacy || pass > 0 {
                    restart(&mut e, None);
                }
                let next = r16_next(&e, true, false);
                let pins = handoffs(&e);
                let exact = count(
                    &e,
                    "SELECT count(*) FROM history WHERE action='guardrail.handoff' AND subject->>'seq'='6' AND subject->>'assignment_id'='G2'",
                );
                println!(
                    "P07 R32-5 legacy={legacy} mode={mode} pass={pass} next={} pins={pins} closed_seq_6={exact}",
                    next.0
                );
                assert_eq!(
                    (next.0, pins, exact),
                    (expected(pass, allow), i64::from(allow), i64::from(allow)),
                    "{next:?}"
                );
                issued_once(&e, allow);
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM role_takeovers WHERE assignment_id='G2'"
                    ),
                    0
                );
            }
            if allow {
                let digest: String = e
                    .db()
                    .query_one(
                        "SELECT spec_digest FROM role_checkpoints WHERE role='guardrail' AND seq=6",
                        &[],
                    )
                    .unwrap()
                    .get(0);
                assert_eq!(r16_next(&e, false, false).0, 201);
                let mut evt = r10_event("second", "submit", SHA2, 0);
                evt["assignment_id"] = json!("G2");
                evt["task_id"] = json!("01-02");
                evt["pull_request"] = json!(8);
                assert_eq!(e.post("assigner", REVIEW, &evt).0, 201);
                let result = r13_takeover(&e, &digest, 7, "G2", SHA2, "takeover");
                assert_eq!(result.0, 201, "{result:?}");
                assert_eq!(
                    count(
                        &e,
                        "SELECT count(*) FROM role_takeovers WHERE assignment_id='G2'"
                    ),
                    1
                );
            }
        }
    }
}

#[path = "r33.rs"]
mod r33;
