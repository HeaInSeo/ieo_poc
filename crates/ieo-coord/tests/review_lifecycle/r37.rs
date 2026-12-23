//! Compare the legacy API's committed rows with the CI reconstruction.
//! Only the disposable CI database needs simulated older row shapes.
use super::*;

// Start the judgment after submission but before approval. Execute the
// approval over HTTP before the judgment obtains the repo locks.
fn r37_prior(e: &Env, tag: &str) {
    let rev = if tag == "CLAIMHIGH" { 3 } else { 1 };
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    let yes = r10_claim("claim-pass", "G1", 0, SHA1, rev, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &yes).0, 202);
    r11_evidence(e, SHA1, "all");
    let approve = || {
        let mut a = r10_event("pass", "approve", SHA1, 0);
        a["report_id"] = json!("claim-pass");
        a["report_revision"] = json!(rev);
        let r = e.post("assigner", REVIEW, &a);
        assert_eq!(r.1["approved_head"], SHA1, "{r:?}");
    };
    let verdict = if tag == "POSTWAIT" {
        let path = "/v0/coordinator/judgments";
        let bytes=serde_json::to_vec(&json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","judgment_id":"prior"})).unwrap();
        let who = e
            .app
            .creds
            .authenticate(Some(&format!("Bearer {}", e.tokens["judge"])));
        let req = api::Req {
            method: "POST",
            path,
            query: "",
            idempotency_key: None,
            body: &bytes,
        };
        api::dispatch(
            &mut e.db(),
            &e.app.ctx,
            who,
            api::route("POST", path),
            &req,
            &Between(&approve),
        )
        .unwrap()
        .body
    } else {
        approve();
        judge(e, "prior", "01-01").1
    };
    assert_eq!(verdict["outcome"], "accepted", "{verdict}");
    let dev = assign(
        e,
        "development",
        "D3",
        0,
        "01-03",
        SHA3,
        json!({"assignment_id":"D1","generation":0}),
    );
    assert_eq!(dev.0, 201, "{dev:?}");
    let reject = || {
        let r = e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("claim-pass", "G1", 0, SHA1, 2, true),
        );
        assert_eq!(r.0, 202, "{r:?}");
    };
    if matches!(tag, "CLAIMSTOP" | "CLAIMHIGH") {
        reject();
    }
    // Current code won't relinquish a disputed review. Temporarily
    // exclude the claim to reproduce the prior release's transfer.
    let disposition = |state: &str| {
        legacy_shape(
            e,
            "events",
            "UPDATE events SET disposition=$1 WHERE event_id='claim-pass' AND event_revision=2",
            &[&state],
        )
    };
    if tag == "CLAIMSTOP" {
        disposition("preserved_late");
    }
    let guard = assign(
        e,
        "guardrail",
        "G3",
        0,
        "01-03",
        SHA3,
        json!({"assignment_id":"G1","generation":0}),
    );
    assert_eq!(guard.0, 201, "{guard:?}");
    if tag == "CLAIMSTOP" {
        disposition("current");
    }
    if tag == "CLAIMLATE" {
        reject();
    }
    no_old_cursors(e);
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'approval_seq'-'review_cut'-'sprint_id'-'repo_id' WHERE action='verdict.recorded'",
        &[],
    );
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'role'-'repo_id' WHERE action='claim.stored'",
        &[],
    );
}

fn guard_cut(e: &Env) -> i64 {
    count(
        e,
        "SELECT seq FROM history WHERE action='assignment.issued' AND subject->>'assignment_id'='G3'",
    )
}
#[test]
fn p07_r37_1_current_objection_during_transfer() {
    for tag in ["CLAIMSTOP", "CLAIMHIGH", "CLAIMLATE"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            r37_prior(&e, tag);
        }
        restart(&mut e, None);
        let deny = tag == "CLAIMSTOP";
        let end = guard_cut(&e);
        let cut = first_cut(&e);
        let claim = count(
            &e,
            "SELECT seq FROM history WHERE action='claim.stored' AND subject->>'event_id'='claim-pass' AND subject->>'event_revision'='2'",
        );
        assert_eq!(claim < end, tag != "CLAIMLATE");
        if deny {
            r17_prerequisite_denied(dependent(&e));
            issued_once(&e, false);
        }
        turn(&e);
        if deny {
            r18_review(&e, "dispute", SHA1, "changes_requested", true);
            r18_review(&e, "fresh", SHA1, "approved", true);
        }
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, None);
            }
            let j = if deny {
                judge(&e, &format!("renew-{pass}"), "01-01").1["outcome"].clone()
            } else {
                json!("accepted")
            };
            let n = changes(&e);
            let v = flags(&e);
            let next = dependent(&e);
            println!(
                "P07 R37-1 tag={tag} pass={pass} closed={} departures={n} violations={v} judgment={j} next={}",
                cut == end,
                next.0
            );
            let expected_cut = if deny { 0 } else { end };
            assert_eq!(
                (cut, first_cut(&e), n, v),
                (expected_cut, expected_cut, i64::from(deny), i64::from(deny))
            );
            if deny {
                assert_eq!(j, "not_accepted");
                r17_prerequisite_denied(next);
            } else {
                assert_eq!(next.0, expected(pass, true), "{next:?}");
            }
            issued_once(&e, !deny);
        }
    }
}

#[test]
fn p07_r37_2_second_submission_replacement() {
    swap_cases("R37-2", ["SECONDSWAP", "SECONDSWAPLOST"], false, true);
}

#[test]
fn p07_r37_3_accepted_after_waiting_for_approval() {
    for tag in ["POSTWAIT", "POSTSEQ"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            r37_prior(&e, tag);
        }
        restart(&mut e, None);
        let row=e.db().query_one("SELECT s.recorded_at<j.judged_at,j.judged_at<a.recorded_at
        FROM judgments j CROSS JOIN review_transitions s CROSS JOIN review_transitions a
        WHERE j.judgment_id='prior' AND j.outcome='accepted' AND s.event_id='start-0' AND a.event_id='pass'
          AND s.history_cut IS NULL AND a.history_cut IS NULL",&[]).unwrap();
        assert_eq!(
            (row.get::<_, bool>(0), row.get::<_, bool>(1)),
            (true, tag == "POSTWAIT")
        );
        let end = guard_cut(&e);
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, None);
            }
            let current = count(
                &e,
                "SELECT count(*) FROM judgments WHERE judgment_id='prior' AND review_judgment_current(repo_id,sprint_id,task_id,event_seq)",
            );
            let cut = first_cut(&e);
            let next = dependent(&e);
            println!(
                "P07 R37-3 tag={tag} pass={pass} current={current} closed={} next={} violations={}",
                cut == end,
                next.0,
                flags(&e)
            );
            assert_eq!(
                (current, cut == end, next.0, changes(&e), flags(&e)),
                (1, true, expected(pass, true), 0, 0),
                "{next:?}"
            );
            issued_once(&e, true);
            if pass == 0 {
                turn(&e);
            }
        }
    }
}

#[test]
fn p07_r37_4_revoked_unused_proposal() {
    proposal_cases(false, true);
}

#[path = "r38.rs"]
mod r38;
