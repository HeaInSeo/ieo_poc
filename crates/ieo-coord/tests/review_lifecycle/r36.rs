//! R36. Compare what was known at a handoff with what is still supported
//! at issuance. Include legacy rows and the two orders of concurrent writes.
use super::*;
use ieo_coord::api;

fn opinion(e: &Env, name: &str, reviewer: &str, state: &str) {
    let got = evidence(
        e,
        name,
        "review",
        json!({"sha":SHA1,"pull_request":7,
        "reviewer":reviewer,"author":"dev","state":state,"source_ref":name}),
    );
    assert_eq!(got.0, 201, "{got:?}");
}

#[test]
fn p07_r36_1_renewal_requires_remaining_support() {
    for keep in [false, true] {
        let Some(mut e) = start() else { return };
        r18_plan(&e, false);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        submit(&e, 0, SHA1);
        r10_verdict(&e, "pass", SHA1, 0, false);
        r11_evidence(&e, SHA1, "all");
        opinion(&e, "old-x", "x", "approved");
        assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
        assert_eq!(transfer(&e).0, 201);
        opinion(&e, "dispute-y", "y", "changes_requested");
        opinion(&e, "renew-y", "y", "approved");
        if keep {
            opinion(&e, "renew-z", "z", "approved");
        }
        assert_eq!(judge(&e, "renewed", "01-01").1["outcome"], "accepted");
        opinion(&e, "dismiss-y", "y", "dismissed");
        let issued = |e: &Env| {
            (
                count(e, "SELECT count(*) FROM assignments"),
                count(e, "SELECT sum(issued)::bigint FROM task_attempts"),
            )
        };
        let initial = issued(&e);
        for pass in 0..2 {
            if pass > 0 {
                restart(&mut e, None);
            }
            let got = next_repo(&e, false);
            let spent = issued(&e);
            println!(
                "P07 R36-1 keep={keep} pass={pass} next={} before={initial:?} after={spent:?}",
                got.0
            );
            if keep {
                assert_eq!(got.0, expected(pass, true));
            } else {
                r17_prerequisite_denied(got);
                assert_eq!(spent, initial);
            }
        }
        if !keep {
            opinion(&e, "fresh-z", "z", "approved");
            r17_prerequisite_denied(next_repo(&e, false));
            assert_eq!(issued(&e), initial);
            assert_eq!(judge(&e, "fresh", "01-01").1["outcome"], "accepted");
            assert_eq!(next_repo(&e, false).0, 201);
            restart(&mut e, None);
            assert_eq!(next_repo(&e, false).0, 200);
        }
    }
}

// CI-only reconstruction. The previous coordinator had no departure
// trigger. Keep the order of HTTP requests but materialize the old branch
// value and transaction start after the two reviews are complete.
fn delayed_observation(e: &Env, during: bool) {
    direct(e, false);
    r19_open(e);
    submit(e, 0, SHA1);
    let reject = |e: &Env| {
        let no = prepared_reject(e);
        assert_eq!(e.post("assigner", REVIEW, &no).1["phase"], "Correction");
    };
    if !during {
        reject(e);
    }
    let marker = r10_claim("marker", "G1", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &marker).0, 202);
    r19_branch(e, "away-b", SHA1);
    if during {
        reject(e);
    }
    r19_branch(e, "confirmed-b", SHA2);
    r11_develop(e, 1, SHA2);
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
    submit(e, 1, SHA2);
    assert_eq!(
        r10_verdict(e, "ok-b", SHA2, 1, false)["approved_head"],
        SHA2
    );
    r11_evidence(e, SHA2, "all-b");
    if changes(e) > 0 {
        omit_departure(e);
    }
    no_old_cursors(e);
    let cut = if during { "start-0" } else { "reject" };
    legacy_shape(e,"evidence","UPDATE evidence SET sha=repeat('2',40),body=jsonb_set(body,'{sha}',to_jsonb(repeat('2',40))),
      stored_at=(SELECT recorded_at-interval '1 microsecond' FROM review_transitions WHERE event_id=$1)
      WHERE evidence_id='away-b'",&[&cut]);
    legacy_shape(
        e,
        "history",
        "UPDATE history SET at=(SELECT stored_at FROM evidence WHERE evidence_id='away-b'),
       subject=jsonb_set(subject,'{sha}',to_jsonb(repeat('2',40)))
       WHERE action='evidence.ingested' AND subject->>'evidence_id'='away-b'",
        &[],
    );
}

#[test]
fn p07_r36_2_legacy_branch_order_across_review() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for (tag, during) in [("BRWAIT", true), ("BRAFTER", false)] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        if !old(&mut e, tag) {
            delayed_observation(&e, during);
        }
        for pass in 0..2 {
            restart(&mut e, Some(&cfg));
            let order=e.db().query_one("SELECT b.stored_at<t.recorded_at AND t.recorded_at<m.at,
               m.seq<review_observation_seq('repo-a',b.seq,true),
               review_observation_seq('repo-a',b.seq,true)<n.seq
               FROM evidence b CROSS JOIN review_transitions t CROSS JOIN history m CROSS JOIN history n
               WHERE b.evidence_id='away-b' AND t.event_id=$1 AND m.action='claim.stored'
                 AND m.subject->>'event_id'='marker' AND n.action='claim.stored' AND n.subject->>'event_id'='no'",
               &[&if during {"start-0"} else {"reject"}]).unwrap();
            assert_eq!(
                (
                    order.get::<_, bool>(0),
                    order.get::<_, bool>(1),
                    order.get::<_, bool>(2)
                ),
                (true, true, during)
            );
            let v = flags(&e);
            let j = judge(&e, &format!("j-b-{pass}"), "01-01").1["outcome"].clone();
            let m = remote(&e, &api, "merge-b", 1, SHA2, 200);
            let writes = count(&e, "SELECT count(*) FROM github_write_intents");
            println!(
                "P07 R36-2 tag={tag} pass={pass} reversed=true violations={v} judgment={j} merge={m:?} intents={writes}"
            );
            assert_eq!(
                (v, j, m, writes),
                if during {
                    (1, json!("not_accepted"), (409, 0), 0)
                } else {
                    (
                        0,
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
fn p07_r36_3_objection_between_transfers() {
    for dismissed in [false, true] {
        let Some(mut e) = start() else { return };
        accepted(&e, false);
        assert_eq!(transfer(&e).0, 201);
        r18_review(&e, "dispute", SHA1, "changes_requested", true);
        if dismissed {
            r18_review(&e, "clear", SHA1, "dismissed", true);
        }
        r17_prerequisite_denied(next_repo(&e, false));
        assert_eq!(
            assign(
                &e,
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
        let cut = first_cut(&e);
        turn(&e);
        r18_review(&e, "fresh", SHA1, "approved", true);
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, None);
            }
            let n = changes(&e);
            let v = flags(&e);
            let j = judge(&e, &format!("retry-{pass}"), "01-01").1["outcome"].clone();
            let next = dependent(&e);
            println!(
                "P07 R36-3 dismissed={dismissed} pass={pass} closed={} changes={n} violations={v} judgment={j} next={}",
                cut > 0,
                next.0
            );
            assert_eq!(
                (cut, first_cut(&e), n, v, j),
                (0, 0, 1, 1, json!("not_accepted"))
            );
            r17_prerequisite_denied(next);
        }
    }
}

#[test]
fn p07_r36_4_explicit_open_before_replacement() {
    check_swap(true);
}

// Run the other HTTP operation after BEGIN and before this request
// obtains its role lock. No edits to the two resulting journal rows.
struct Between<'a>(&'a dyn Fn());
impl api::TxGuard for Between<'_> {
    fn statement_timeout(&self) -> Option<std::time::Duration> {
        (self.0)();
        Some(api::HTTP_STATEMENT_TIMEOUT)
    }
}

#[test]
fn p07_r36_5_late_reference_uses_storage_order() {
    let mut actual = vec![];
    for takeover_first in [false, true] {
        let Some(mut e) = start() else { return };
        let spec = ready_sprint(&e, 3);
        let digest = spec["digest"].as_str().unwrap();
        r11_develop(&e, 0, SHA1);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        submit(&e, 0, SHA1);
        let raw = checkpoint(
            1,
            0,
            digest,
            json!({"role":"guardrail","assignment_id":"G1","phase":"takeover","session_id":"r16-0","delivery_id":"D-t-r16-0","target_sha":SHA1}),
        );
        ensure_delivery(&e, raw.as_bytes());
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ('D-t-r16-0',1,'[]','accepted')",&[]).unwrap();
        let cp = json!({"seq":1,"checkpoint_json":raw});
        let mut claim = r10_claim("approval", "G1", 0, SHA1, 1, false);
        claim["evidence"] = json!(["ieo-delivery:D-t-r16-0", "ieo-attempt:D-t-r16-0"]);
        let t = ("sup-gr-a", GUARD_CP, &cp, 201);
        let c = ("gr-a", "/v0/agent/reports", &claim, 202);
        let ((user, path, body, status), other) = if takeover_first { (c, t) } else { (t, c) };
        let bytes = serde_json::to_vec(body).unwrap();
        let who = e
            .app
            .creds
            .authenticate(Some(&format!("Bearer {}", e.tokens[user])));
        let req = api::Req {
            method: "POST",
            path,
            query: "",
            idempotency_key: None,
            body: &bytes,
        };
        let r = api::dispatch(
            &mut e.db(),
            &e.app.ctx,
            who,
            api::route("POST", path),
            &req,
            &Between(&|| {
                let got = e.post(other.0, other.1, other.2);
                assert_eq!(got.0, other.3, "{got:?}");
            }),
        )
        .unwrap();
        assert_eq!(r.status, status, "{r:?}");
        let order=e.db().query_one("SELECT t.seq<c.seq, t.at>c.at, t.at<>c.at FROM history t CROSS JOIN history c WHERE t.action='checkpoint.report' AND c.action='claim.stored' AND c.subject->>'event_id'='approval'",&[]).unwrap();
        assert_eq!(
            (
                order.get::<_, bool>(0),
                order.get::<_, bool>(1),
                order.get::<_, bool>(2)
            ),
            (takeover_first, takeover_first, true)
        );
        assert_eq!(r16_checkpoint(&e, digest, 0, SHA1, true).0, 201);
        age_pending_review(&e, 3600);
        let expired = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
        assert_eq!(expired.0, 201, "{expired:?}");
        assert_eq!(
            assign(&e, "guardrail", "G1", 1, "01-01", SHA1, json!(null)).0,
            201
        );
        let mut late = r10_event("late", "approve", SHA1, 0);
        late["report_id"] = json!("approval");
        late["report_revision"] = json!(1);
        let (status, receipt) = e.post("assigner", REVIEW, &late);
        assert_eq!(status, 201, "{receipt}");
        assert_eq!(receipt["outcome"], "preserved_late");
        assert!(receipt["approved_head"].is_null());
        restart(&mut e, None);
        assert_eq!(e.post("assigner", REVIEW, &late), (200, receipt.clone()));
        let reference = receipt["attempt_reference"].clone();
        println!(
            "P07 R36-5 takeover_first={takeover_first} reversed=true late=preserved_late replay=stable reference={reference}"
        );
        actual.push(reference);
    }
    assert_eq!(
        actual,
        [
            json!({"status":"unknown"}),
            json!({"status":"matched_claim","delivery_id":"D-t-r16-0","attempt_id":"D-t-r16-0","request_id":"D-t-r16-0","session_id":"r16-0"})
        ]
    );
}

#[path = "r37.rs"]
mod r37;
