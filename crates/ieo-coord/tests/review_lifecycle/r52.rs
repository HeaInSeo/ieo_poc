//! R51. X and Y share a PR, but only Y can name the remote branch.
use super::*;

fn previous(id: &str) -> Value {
    json!({"assignment_id":id,"generation":0})
}

fn x(e: &Env, id: &str, head: &str, prior: Value) {
    let r = assign(e, "development", id, 0, "01-01", head, prior);
    assert_eq!(r.0, 201, "{r:?}");
}

fn y_event(action: &str, id: &str, head: &str) -> Value {
    let mut ev = r10_event(&format!("y-{action}"), action, head, 0);
    ev["task_id"] = json!("01-02");
    ev["assignment_id"] = json!(id);
    ev
}

fn refused_read(e: &Env, api: &tiny_http::Server, merging: bool) {
    let (actor, path, sha, reason) = if merging {
        ("judge", "merge", SHA1, "observed_head_changed")
    } else {
        ("dev-a", "push", SHA3, "candidate_bundle_unavailable")
    };
    dev(e, "D2", "01-02", previous("D1"), sha);
    let open = e.post("assigner", REVIEW, &y_event("open", "D2", sha));
    assert_eq!(open.0, 201, "{open:?}");
    if merging {
        let guard = assign(e, "guardrail", "GY", 0, "01-02", sha, Value::Null);
        assert_eq!(guard.0, 201, "{guard:?}");
        let sub = e.post("assigner", REVIEW, &y_event("submit", "GY", sha));
        assert_eq!(sub.0, 201, "{sub:?}");
        let claim = report("guardrail", "y-vote", "GY", 0, "01-02", sha);
        let r = e.post("gr-a", "/v0/agent/reports", &claim);
        assert_eq!(r.0, 202, "{r:?}");
        let mut yes = y_event("approve", "GY", sha);
        yes["report_id"] = json!("y-vote");
        yes["report_revision"] = json!(1);
        let approved = e.post("assigner", REVIEW, &yes);
        assert_eq!(approved.1["approved_head"], sha, "{approved:?}");
        assert_eq!(evidence(e,"ci-y","ci_run",json!({"sha":sha,"source_ref":"fixture/check","conclusion":"success","pull_request":7})).0,201);
    }
    let (status, calls) = observe_merge(e, api, SHA2, 500, "p07", || {
        let r = e.post_k(
            actor,
            &format!("/v0/coordinator/github/{path}"),
            "shared-refusal",
            &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-02","head_sha":sha,
                "pull_request":7,"assignment_id":"D2","generation":0}),
        );
        assert_eq!(r.1["reason"], reason, "{r:?}");
        r
    });
    assert_eq!((status, calls), (409, 1));
    println!("P07 R52 {path} reason={reason} GET=1 PUT=0");
}

fn correction_read(e: &Env, api: &tiny_http::Server, target: &str) {
    x_plan(e);
    let r = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
        "repo_id":"repo-a","role":"development","assignment_id":"D0","generation":0,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
        "expected_current":null,"branch_ref":"refs/heads/other"}),
    );
    assert_eq!(r.0, 201, "{r:?}");
    x(e, "D1", SHA1, previous("D0"));
    r19_open(e);
    reject_unbound(e, SHA1);
    refused_read(e, api, false);
    assert_eq!(flags(e), 0);
    assert_eq!(
        count(
            e,
            "SELECT count(*) FROM review_transitions WHERE task_id='01-01'
        AND request->>'action'='development_changed' AND request->>'source'='push:shared-refusal'
        AND request->>'branch_ref'='refs/heads/p07'"
        ),
        1
    );
    x(e, "D4", target, previous("D2"));
}

#[test]
fn p07_r52_1_first_departure_pins_shared_ref_for_reissue() {
    let Some((_init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    let mut e = start_with_github(Some(cfg.clone())).unwrap();
    correction_read(&e, &api, SHA3);
    for pass in 0..3 {
        if pass > 0 {
            restart(&mut e, Some(&cfg));
        }
        let guard = r19_guard(&e, 1, SHA3);
        println!(
            "P07 R52-1 issue pass={pass} stale={} flags={}",
            guard.0,
            flags(&e)
        );
        r19_mismatch(guard);
        assert_eq!(flags(&e), 0);
    }
    r19_branch(&e, "confirmed", SHA3);
    let fresh = r19_guard(&e, 1, SHA3);
    assert_eq!(fresh.0, 201, "{fresh:?}");
    submit(&e, 1, SHA3);
    assert_eq!(flags(&e), 0);
    println!("P07 R52-1 confirmed issue=201 submit=201 flags=0");
}

#[test]
fn p07_r52_1_ref_from_refused_push_survives_resubmission_and_replay() {
    let Some((_init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    for restore in [false, true] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        correction_read(&e, &api, SHA2);
        if restore {
            restart(&mut e, Some(&cfg));
        }
        assert_eq!(r19_guard(&e, 1, SHA2).0, 201);
        submit(&e, 1, SHA2);
        let claim = r10_claim("current", "G1", 1, SHA2, 1, false);
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
        assert_eq!(flags(&e), 0);
        r19_branch(&e, "away", SHA3);
        r19_branch(&e, "back", SHA2);
        if restore {
            legacy_shape(
                &e,
                "review_transitions",
                "DELETE FROM review_transitions
            WHERE task_id='01-01' AND request->>'action'='development_changed'
             AND request->>'source' LIKE 'branch_head:%'",
                &[],
            );
            restart(&mut e, Some(&cfg));
        }
        let mut yes = r10_event("approve-b", "approve", SHA2, 1);
        yes["report_id"] = json!("current");
        yes["report_revision"] = json!(1);
        let vote = e.post("assigner", REVIEW, &yes);
        r11_evidence(&e, SHA2, "checks");
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            let valid = replay(&e, claim.clone())["counts_for_current_judgment"].clone();
            let j = judge(&e, &format!("after-{pass}"), "01-01");
            let n = flags(&e);
            println!(
                "P07 R52-1 return restore={restore} pass={pass} flags={n} valid={valid} outcome={}",
                j.1["outcome"]
            );
            assert_eq!(
                (
                    n,
                    valid,
                    vote.1["approved_head"] == SHA2,
                    j.1["outcome"].clone()
                ),
                (1, json!(false), false, json!("not_accepted"))
            );
        }
    }
}

#[test]
fn p07_r52_2_refused_merge_tracks_only_already_open_same_pr() {
    let Some((_init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    for mode in ["other", "late", "shared"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        x_plan(&e);
        x(&e, "D1", SHA1, Value::Null);
        let pr = if mode == "other" { 8 } else { 7 };
        let mut open = r10_event("open-x", "open", SHA1, 0);
        open["pull_request"] = json!(pr);
        open["assignment_id"] = json!("D1");
        if mode != "late" {
            assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
        }
        refused_read(&e, &api, true);
        dev(&e, "D3", "01-02", previous("D2"), SHA2);
        let release = e.post("assigner", REVIEW, &y_event("invalidate", "GY", SHA2));
        assert_eq!(release.0, 201, "{release:?}");
        x(&e, "D4", SHA1, previous("D3"));
        if mode == "late" {
            open["assignment_id"] = json!("D4");
            assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
        }
        for pass in 0..3 {
            if pass > 0 {
                restart(&mut e, Some(&cfg));
            }
            if mode == "shared" {
                let guard = r19_guard(&e, 0, SHA1);
                let n = count(
                    &e,
                    "SELECT count(*) FROM assignments WHERE task_id='01-01' AND role='guardrail'",
                );
                let v = count(
                    &e,
                    "SELECT count(*) FROM review_transitions WHERE task_id='01-01' AND (request->>'action'='submit' OR response->>'unauthorized_head_change'='true')",
                );
                println!(
                    "P07 R52-2 pass={pass} stale={} issued={n} submits_or_violations={v}",
                    guard.0
                );
                r19_mismatch(guard);
                assert_eq!((n, v), (0, 0));
            }
        }
        if mode == "shared" {
            r19_branch(&e, "confirmed", SHA1);
        }
        let guard = r19_guard(&e, 0, SHA1);
        assert_eq!(guard.0, 201, "{guard:?}");
        let mut start = r10_event("start-x", "submit", SHA1, 0);
        start["pull_request"] = json!(pr);
        let sub = e.post("assigner", REVIEW, &start);
        assert_eq!(sub.0, 201, "{sub:?}");
        println!("P07 R52-2 mode={mode} issue=201 submit=201");
    }
}

#[path = "r53.rs"]
mod r53;
