//! Cross the order boundaries explicitly. The fixture from main uses
//! real HTTP receipts, including a developer waiting on submission.
use super::*;

fn initial_unbound(e: &Env) {
    direct(e, true);
    // Reconstruct the old submit after two unlabelled issuances. The
    // current coordinator would already have retired the first guard.
    submit(e, 0, SHA1);
    for (generation, sha) in [(1, SHA2), (2, SHA1)] {
        assert_eq!(
            assign(
                e,
                "development",
                "D1",
                generation,
                "01-01",
                sha,
                json!({"assignment_id":"D1","generation":generation-1})
            )
            .0,
            201
        );
    }
    omit_departure(e);
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET recorded_at=clock_timestamp() WHERE request->>'action'='submit'",
        &[],
    );
    clear_legacy_cursors(e);
}

#[test]
fn p07_r40_1_first_binding_around_reassignment() {
    check_first_binding(false);
}

fn check_first_binding(pending: bool) {
    let (tag, round) = if pending {
        ("NOPINPENDING", "R41")
    } else {
        ("NOPINRETURN", "R40")
    };
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (bind_first, reported, reboot) in [
        (false, true, false),
        (false, true, true),
        (true, true, true),
        (false, false, true),
        (true, false, false),
    ] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            initial_unbound(&e);
            if pending {
                r41::preissue(&e);
            }
        }
        restart(&mut e, Some(&cfg));
        let invalidate =
            |e: &Env, id, n| e.post("assigner", REVIEW, &r10_event(id, "invalidate", SHA1, n));
        let reassign =
            |e: &Env, id, n| e.post("assigner", REVIEW, &r10_event(id, "reassign", SHA1, n));
        assert_eq!(invalidate(&e, "first-stop", 0).0, 201);
        if !pending {
            assert_eq!(
                assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
                201
            );
        }
        let early = r10_claim("early-again", "G1", 1, SHA1, 1, false);
        let report = |e: &Env| e.post("gr-a", "/v0/agent/reports", &early);
        if reported {
            assert_eq!(report(&e).0, 202);
        }
        turn(&e);
        if !reported {
            assert_eq!(report(&e).0, 202);
        }
        if bind_first {
            r11_develop(&e, 3, SHA1);
        }
        let issued = reassign(&e, "second-turn", 1);
        if !bind_first {
            r11_develop(&e, 3, SHA1);
        }
        r11_evidence(&e, SHA1, "checks");
        for pass in 0..=if reboot { 2 } else { 0 } {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            let mut approval = r10_event("reuse-report", "approve", SHA1, 1);
            approval["report_id"] = json!("early-again");
            approval["report_revision"] = json!(1);
            let got = e.post("assigner", REVIEW, &approval);
            let active = report(&e).1["counts_for_current_judgment"].clone();
            let judgment = judge(&e, &format!("first-bind-{pass}"), "01-01").1["outcome"].clone();
            let merge = remote(&e, &api, "first-bind-merge", 3, SHA1, 200);
            let approved = got.1["approved_head"] == SHA1;
            println!(
                "P07 {round}-1 bind_first={bind_first} reported={reported} reboot={reboot} pass={pass} reassign={} active={active} approved={approved} judgment={judgment} merge={merge:?}",
                issued.0
            );
            assert_eq!(flags(&e), 0);
            if !reported {
                assert_eq!(
                    (issued.0, active, approved, judgment, merge),
                    (201, json!(true), true, json!("accepted"), (200, 2))
                );
                break;
            }
            assert_eq!(issued.0, if bind_first { 409 } else { 201 });
            assert_eq!(
                (active, approved, judgment, merge),
                (json!(false), false, json!("not_accepted"), (409, 0))
            );
            assert_eq!(count(&e, "SELECT count(*) FROM github_write_intents"), 0);
            if !bind_first {
                assert_eq!(count(&e, "SELECT count(*) FROM review_transitions d
                    JOIN review_transitions r ON r.seq::text=d.request->>'review_seq'
                    JOIN evidence b ON b.seq::text=d.request->>'cause_seq'
                    WHERE d.request->>'action'='development_changed' AND d.request->>'pre_submission'='true'
                    AND d.request->>'reviewer_id'='G1' AND d.request->>'reviewer_generation'='1'
                    AND r.event_id='second-turn' AND b.evidence_id='away'"),1);
            }
        }
        if reported {
            if !bind_first {
                assert_eq!(invalidate(&e, "second-stop", 1).0, 201);
            }
            // Invalidation revokes the slot. An unsubmitted retirement
            // instead retains the original CAS pointer.
            let fresh = if bind_first {
                r19_guard(&e, 2, SHA1)
            } else {
                assign(&e, "guardrail", "G1", 2, "01-01", SHA1, json!(null))
            };
            assert_eq!(fresh.0, 201, "{fresh:?}");
            assert_eq!(reassign(&e, "fresh-review", 2).0, 201);
            assert_eq!(
                r10_verdict(&e, "fresh-report", SHA1, 2, false)["approved_head"],
                SHA1
            );
            assert_eq!(
                judge(&e, "fresh-judgment", "01-01").1["outcome"],
                "accepted"
            );
            assert_eq!(report(&e).1["counts_for_current_judgment"], false);
            assert_eq!(flags(&e), 0);
        }
    }
}

#[test]
fn p07_r40_2_correction_after_waiting_developer() {
    check_head_correction(&["OPENWAITHEAD", "OPENWAITHEADLOST"], "R40");
}

#[test]
fn p07_r40_3_branch_hold_at_second_transfer() {
    check_handoff(false);
}

fn check_handoff(reuse: bool) {
    let round = if reuse { "R41" } else { "R40" };
    for (confirm_first, reboot, legacy) in [
        (false, false, false),
        (false, true, false),
        (true, true, false),
        (false, true, true),
        (true, true, true),
    ] {
        let Some(mut e) = start() else { return };
        r18_register(&e, false);
        r19_branch(&e, "pre-existing", SHA2);
        assert_eq!(
            assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
            201
        );
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        submit(&e, 0, SHA1);
        assert_eq!(
            r10_verdict(&e, "good", SHA1, 0, false)["approved_head"],
            SHA1
        );
        r11_evidence(&e, SHA1, "all");
        assert_eq!(
            judge(&e, "accepted-first", "01-01").1["outcome"],
            "accepted"
        );
        assert_eq!(transfer(&e).0, 201);
        r11_develop(&e, 1, SHA1);
        r17_prerequisite_denied(assign(
            &e,
            "development",
            "D2",
            0,
            "01-02",
            SHA2,
            json!({"assignment_id":"D1","generation":1}),
        ));
        if confirm_first {
            r19_branch(&e, "resolved", SHA1);
        }
        assert_eq!(
            assign(
                &e,
                "development",
                "D3",
                0,
                "01-03",
                SHA3,
                json!({"assignment_id":"D1","generation":1})
            )
            .0,
            201
        );
        let saved = |e: &Env| {
            count(
                e,
                "SELECT count(*) FROM history h JOIN evidence b ON
            h.subject->'departing_branch'->>'evidence_seq'=b.seq::text
            AND h.subject->'departing_branch'->>'head_sha'=b.sha
            AND h.subject->'departing_branch'->>'branch_ref'=b.body->>'ref'
            WHERE h.action='assignment.issued' AND h.subject->>'assignment_id'='D3'
              AND h.subject->'departing_branch'->>'task_id'='01-01'
              AND h.subject->'departing_branch'->>'sprint_id'='POC-01'",
            )
        };
        if legacy && saved(&e) > 0 {
            legacy_shape(
                &e,
                "history",
                "UPDATE history SET subject=subject-'departing_branch'
                WHERE action='assignment.issued' AND subject->>'assignment_id'='D3'",
                &[],
            );
        }
        if reboot {
            restart(&mut e, None);
        }
        let closed = first_cut(&e) > 0;
        if confirm_first {
            r19_branch(&e, "other-task", SHA2);
        } else {
            r17_prerequisite_denied(dependent(&e));
            r19_branch(&e, "resolved", SHA1);
            if reuse {
                if reboot {
                    restart(&mut e, None);
                }
                r19_branch(&e, "other-task", SHA2);
            }
        }
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, None);
            }
            let next = dependent(&e);
            let v = flags(&e);
            if reuse {
                println!(
                    "P07 R41-3 legacy={legacy} early={confirm_first} reboot={reboot} pass={pass} violations={v} next={} departures={}",
                    next.0,
                    changes(&e)
                );
                assert_eq!(changes(&e), 0);
            }
            println!(
                "P07 {round}-3 legacy={legacy} confirm_first={confirm_first} reboot={reboot} pass={pass} closed={closed} next={} violations={v}",
                next.0
            );
            assert_eq!(saved(&e), i64::from(!legacy));
            assert_eq!(
                (closed, first_cut(&e) > 0, next.0, v),
                (confirm_first, true, if pass == 0 { 201 } else { 200 }, 0)
            );
        }
    }
}

#[path = "r41.rs"]
mod r41;
