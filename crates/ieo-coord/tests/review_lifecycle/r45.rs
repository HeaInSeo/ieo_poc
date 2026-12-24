//! R45. Keep the push receipt, not a synthetic branch read, as the
//! only evidence of B. The isolated upgrade suite uses main's HTTP DB.
use super::*;

fn push_interval(e: &Env, tag: &str, a: &str, b: &str, push: impl FnOnce(&str, &str, u64)) {
    x_plan(e);
    r11_develop(e, 0, a);
    if matches!(tag, "UNSENT" | "PREISSUE") {
        let mut open = r10_event("open", "open", a, 0);
        open["assignment_id"] = json!("D1");
        assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
        let guard = || {
            assert_eq!(r19_guard(e, 0, a).0, 201);
            let vote = e.post(
                "gr-a",
                "/v0/agent/reports",
                &r10_claim("early", "G1", 0, a, 1, false),
            );
            assert_eq!(vote.0, 202, "{vote:?}");
        };
        if tag == "UNSENT" {
            guard();
        }
        r11_develop(e, 1, a);
        push("01-01", "D1", 1);
        if tag == "PREISSUE" {
            guard();
        }
        return;
    }
    assert_eq!(r19_guard(e, 0, a).0, 201);
    submit(e, 0, a);
    let reject = || assert_eq!(r10_verdict(e, "no", a, 0, true)["phase"], "Correction");
    let replace = || {
        let r = assign(e, "guardrail", "G2", 0, "01-01", a, json!(null));
        assert_eq!(r.0, 201, "{r:?}");
    };
    let y = || {
        dev(
            e,
            "D2",
            "01-02",
            json!({"assignment_id":"D1","generation":0}),
            a,
        )
    };
    let replacement = matches!(tag, "SWAPWAIT" | "SWAPDONE");
    if replacement {
        legacy_shape(
            e,
            "assignments",
            "UPDATE assignments SET issued_at=issued_at-interval '61 minutes'",
            &[],
        );
        legacy_shape(
            e,
            "history",
            "UPDATE history SET at=at-interval '61 minutes'",
            &[],
        );
        age_all_reviews(e);
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("expire", "timeout", a, 0))
                .1["replacement_candidate"],
            true
        );
    }
    if tag == "POSTNO" {
        reject();
    }
    if tag == "SWAPWAIT" {
        // Single-checkout alternative to two HTTP transactions queued
        // on the same lock in the base-version upgrade suite.
        replace();
        y();
        legacy_shape(
            e,
            "assignments",
            "UPDATE assignments SET issued_at=(SELECT recorded_at-interval '1 microsecond' FROM review_transitions WHERE request->>'action'='replace') WHERE assignment_id='D2'",
            &[],
        );
        legacy_shape(
            e,
            "history",
            "UPDATE history SET at=(SELECT issued_at FROM assignments WHERE assignment_id='D2') WHERE action='assignment.issued' AND subject->>'assignment_id'='D2'",
            &[],
        );
    } else {
        y();
    }
    let mut open = r10_event("open-y", "open", a, 0);
    open["assignment_id"] = json!("D2");
    open["task_id"] = json!("01-02");
    let r = e.post("assigner", REVIEW, &open);
    assert_eq!(r.0, 201, "{r:?}");
    push("01-02", "D2", 0);
    dev(
        e,
        "D4",
        "01-01",
        json!({"assignment_id":"D2","generation":0}),
        a,
    );
    if replacement {
        if tag == "SWAPDONE" {
            replace();
        }
        let claim = r10_claim("swap", "G2", 0, a, 1, false);
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
        let mut evt = r10_event("swap-ok", "approve", a, 0);
        evt["assignment_id"] = json!("G2");
        evt["report_id"] = json!("swap");
        evt["report_revision"] = json!(1);
        let vote = e.post("assigner", REVIEW, &evt);
        assert_eq!(vote.1["approved_head"], a, "{vote:?}");
    } else {
        if tag == "PRENO" {
            reject();
        }
        let r=e.post("assigner","/v0/coordinator/assignments",&json!({
            "repo_id":"repo-a","role":"development","assignment_id":"D4","generation":1,
            "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":b,
            "expected_current":{"assignment_id":"D4","generation":0},"branch_ref":"refs/heads/p07"}));
        assert_eq!(r.0, 201, "{r:?}");
        assert_eq!(r19_guard(e, 1, b).0, 201);
        submit(e, 1, b);
        assert_eq!(r10_verdict(e, "yes", b, 1, false)["approved_head"], b);
    }
}

fn fixture(e: &mut Env, tag: &str) -> (String, String) {
    if !old(e, tag) {
        push_interval(e, tag, SHA1, SHA2, |task, developer, n| {
            let req = json!({"branch":"p07","merge":false,"repository":"example/fixture",
                "candidate":{"repo_id":"repo-a","sprint_id":"POC-01","task_id":task,
                "assignment_id":developer,"generation":n,"pull_request":7,"head_sha":SHA2}});
            let pushed = json!({"outcome":"pushed","head_sha":SHA2});
            e.db().execute("INSERT INTO github_write_intents VALUES('repo-a','shared-branch',7,'dev-a',$1,$2)",&[&req,&pushed]).unwrap();
        });
        no_old_cursors(e);
        legacy_shape(
            e,
            "history",
            "UPDATE history SET subject=subject-'departing_branch' WHERE action='assignment.issued'",
            &[],
        );
    }
    let row=e.db().query_one("SELECT a.target_sha,w.result->>'head_sha' FROM assignments a CROSS JOIN github_write_intents w
        WHERE a.assignment_id='G1' AND a.generation=0 AND w.result->>'outcome'='pushed' AND w.pull_request=7 AND w.request->>'branch'='p07'
        AND w.result->>'head_sha'<>a.target_sha AND NOT EXISTS (SELECT FROM evidence WHERE kind='branch_head' AND sha=w.result->>'head_sha')",&[]).unwrap();
    (row.get(0), row.get(1))
}

fn publication(
    e: &Env,
    api: &tiny_http::Server,
    target: &str,
    generation: u64,
) -> ((u16, usize), i64) {
    let m = observe_merge(e, api, target, 200, "p07", || {
        e.post_k(
            "judge",
            "/v0/coordinator/github/merge",
            "merge-x",
            &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":target,
            "pull_request":7,"assignment_id":"D4","generation":generation}),
        )
    });
    (
        m,
        count(
            e,
            "SELECT count(*) FROM github_write_intents WHERE request->'merge'='true'",
        ),
    )
}

#[test]
fn p07_r45_1_push_bounded_by_cited_rejection() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for tag in ["PRENO", "POSTNO"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        let (_, b) = fixture(&mut e, tag);
        let before = tag == "PRENO";
        let ordering=e.db().query_one("SELECT d4.seq<v.seq,v.seq<d2.seq FROM history d2 JOIN history d4 ON d2.seq<d4.seq
            CROSS JOIN history v JOIN review_transitions t ON t.request->>'report_id'=v.subject->>'event_id' AND t.request->'report_revision'=v.subject->'event_revision'
            WHERE d2.action='assignment.issued' AND d2.subject->>'assignment_id'='D2'
            AND d4.action='assignment.issued' AND d4.subject->>'assignment_id'='D4' AND d4.subject->>'generation'='0'
            AND v.action='claim.stored' AND t.request->>'action'='reject' AND t.response->>'outcome'='recorded'",&[]).unwrap();
        assert_eq!(
            (ordering.get::<_, bool>(0), ordering.get::<_, bool>(1)),
            (before, !before)
        );
        for pass in 0..3 {
            restart(&mut e, Some(&cfg));
            if pass == 0 {
                r19_branch(&e, "back-b", &b);
                r11_evidence(&e, &b, "checks");
            }
            let v = flags(&e);
            let prior=count(&e,"SELECT count(*) FROM review_transitions t JOIN review_transitions s ON t.request->>'review_seq'=s.seq::text
                WHERE t.request->>'action'='prior_violation' AND s.event_id='start-0'");
            let j = judge(&e, &format!("check-{pass}"), "01-01").1["outcome"].clone();
            let m = publication(&e, &api, &b, 1);
            println!(
                "P07 R45-1 tag={tag} pass={pass} violations={v} prior={prior} judgment={j} merge={m:?}"
            );
            assert_eq!(
                (v, prior, j, m),
                if before {
                    (1, 1, json!("not_accepted"), ((409, 0), 0))
                } else {
                    (
                        0,
                        0,
                        json!("accepted"),
                        ((200, if pass == 0 { 2 } else { 0 }), 1),
                    )
                }
            );
        }
    }
}

#[test]
fn p07_r45_2_push_after_issue_before_submission() {
    for tag in ["UNSENT", "PREISSUE"] {
        let Some(mut e) = start() else { return };
        let (a, _) = fixture(&mut e, tag);
        let stale = tag == "UNSENT";
        let after=count(&e,"SELECT count(*) FROM history v JOIN history d ON d.seq>v.seq
            WHERE v.action='claim.stored' AND v.subject->>'event_id'='early' AND d.action='assignment.issued'
            AND d.subject->>'assignment_id'='D1' AND d.subject->>'generation'='1'");
        assert_eq!(after, i64::from(stale));
        for pass in 0..3 {
            restart(&mut e, None);
            if pass == 0 {
                r19_branch(&e, "back-a", &a);
            }
            let current=replay(&e,r10_claim("early","G1",0,&a,1,false))["counts_for_current_judgment"].clone();
            let (r, v) = (retired(&e), flags(&e));
            let sub = e
                .post("assigner", REVIEW, &r10_event("prior", "submit", &a, 0))
                .0;
            let q = r16_queue(&e, &format!("new-r45-{pass}"), 0, &a).0;
            println!(
                "P07 R45-2 tag={tag} pass={pass} retired={r} violations={v} current={current} submit={sub} queue={q}"
            );
            assert_eq!(
                (r, v, current, sub, q),
                if stale {
                    (1, 0, json!(false), 409, 409)
                } else {
                    (0, 0, json!(true), if pass == 0 { 201 } else { 200 }, 202)
                }
            );
        }
        if stale {
            assert_eq!(r19_guard(&e, 1, &a).0, 201);
            submit(&e, 1, &a);
            assert_eq!(r10_verdict(&e, "fresh", &a, 1, false)["approved_head"], a);
            assert_eq!((retired(&e), flags(&e)), (1, 0));
        }
    }
}
#[test]
fn p07_r45_3_push_queued_behind_replacement() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for tag in ["SWAPWAIT", "SWAPDONE"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        let (a, _) = fixture(&mut e, tag);
        let later = tag == "SWAPWAIT";
        let order=e.db().query_one("SELECT g.seq<d.seq,x.seq<g.seq FROM history g CROSS JOIN history d CROSS JOIN history x CROSS JOIN review_transitions t
          WHERE g.action='assignment.issued' AND g.subject->>'assignment_id'='G2'
          AND d.action='assignment.issued' AND d.subject->>'assignment_id'='D2'
          AND x.action='assignment.issued' AND x.subject->>'assignment_id'='D4'
          AND t.request->>'action'='replace' AND d.at<t.recorded_at",&[]).unwrap();
        assert_eq!(
            (order.get::<_, bool>(0), order.get::<_, bool>(1)),
            (later, !later)
        );
        for pass in 0..3 {
            restart(&mut e, Some(&cfg));
            if pass == 0 {
                r19_branch(&e, "back-a", &a);
                r11_evidence(&e, &a, "checks");
            }
            let current =
                replay(&e, r10_claim("swap", "G2", 0, &a, 1, false))["counts_for_current_judgment"]
                    .clone();
            let v = flags(&e);
            let q = if later {
                Some(queue_swap(&e, &format!("swap-r45-{pass}"), &a).0)
            } else {
                None
            };
            let m = publication(&e, &api, &a, 0);
            println!(
                "P07 R45-3 tag={tag} pass={pass} violations={v} current={current} queue={q:?} merge={m:?}"
            );
            assert_eq!(
                (v, current, q, m),
                (1, json!(!later), later.then_some(409), ((409, 0), 0))
            );
        }
    }
}

#[path = "r46.rs"]
mod r46;
