//! Standalone repro workers can start before the service knows a legacy PR's scope.
use super::*;
use ieo_supervisor::repro::Runner;

const REPRO: &str = "/v0/agent/repro-requests";
const G4: &str = "request-g4";
const G6: &str = "request-g6";

fn request(id: &str, assignment: &str, sha: &str) -> serde_json::Value {
    json!({"request_id":id,"repo_id":"repo-a","assignment_id":assignment,"generation":0,
           "target_sha":sha,"bundle_digest":"c2cbacb579cac11f3ede30cd31db1e5cf2de144705444f7c63f6a21a8dcf2be8",
           "command":["/bin/echo",id],"expected":"fixture","timeout_seconds":15})
}

fn fixture(e: &mut Env, cfg: &ieo_coord::github_write::Config, case: &str) -> &'static str {
    if old(e, case) {
        // Fixed empty Git commit used by the isolated rootless runner as well.
        return "0229478dc883352745b6631faff3b7da5a26c860";
    }
    prepare(e, cfg, "NEW");
    assert_eq!(e.post("gr-a", REPRO, &request(G4, "G4", SHA1)).0, 202);
    match case {
        "QUEUEAWAY" => {
            r19_branch(e, "queue-away", SHA2);
            // Main collected the branch evidence without retiring the review.
            legacy_shape(
                e,
                "review_transitions",
                "DELETE FROM review_transitions WHERE request->>'action' IN ('development_changed','prior_violation')",
                &[],
            );
        }
        "QUEUEOTHER" => {
            assert_eq!(
                assign(e, "guardrail", "G6", 0, "01-03", SHA1, previous("G4")).0,
                201
            );
            assert_eq!(e.post("gr-a", REPRO, &request(G6, "G6", SHA1)).0, 202);
        }
        _ => assert_eq!(case, "QUEUEOK"),
    }
    pre_policy(e);
    SHA1
}

fn row(e: &Env, id: &str) -> Value {
    e.db()
        .query_one(
            "SELECT to_jsonb(q) FROM repro_requests q WHERE repo_id='repo-a' AND request_id=$1",
            &[&id],
        )
        .unwrap()
        .get(0)
}

fn worker(e: &Env, runner: &Runner) {
    let mut db = e.db();
    ieo_coord::api::migrate(&mut db).unwrap();
    ieo_coord::repro::tick(&mut db, "repo-a", runner).unwrap();
}

fn verify(e: &Env, id: &str, aid: &str, sha: &str, status: &str) {
    let post = e.post("gr-a", REPRO, &request(id, aid, sha));
    assert_eq!(post.0, 200, "{post:?}");
    assert_eq!(post.1["state"], status);
    let read = e.get("gr-a", &format!("{REPRO}/{id}"));
    assert_eq!(read, post);
}

fn track_starts(e: &Env) {
    e.db()
        .batch_execute(
            "CREATE TABLE repro_starts(id text, key text);
      CREATE FUNCTION track_start() RETURNS trigger LANGUAGE plpgsql AS
      $$ BEGIN INSERT INTO repro_starts VALUES (NEW.request_id,NEW.run_key); RETURN NEW; END; $$;
      CREATE TRIGGER track_start AFTER UPDATE ON repro_requests FOR EACH ROW
      WHEN(OLD.state='queued' AND NEW.state='running') EXECUTE FUNCTION track_start()",
        )
        .unwrap();
}

fn queue_case(case: &str) {
    let (cfg, _dir, _api) = checks();
    let mut bad = Vec::new();
    for first in ["service", "worker"] {
        let Some(mut e) = start_with_github(Some(cfg.clone())) else {
            return;
        };
        let sha = fixture(&mut e, &cfg, case);
        drop(e.http_server.take());
        let original = receipts(&e);
        let q = row(&e, G4);
        assert_eq!(q["state"], "queued");
        assert_eq!(q["body"], request(G4, "G4", sha));
        let other = case == "QUEUEOTHER";
        let away = case == "QUEUEAWAY";
        let active = if other { G6 } else { G4 };
        let dir = tempfile::tempdir().unwrap();
        // Without a pinned image, an attempted prepare hits an intentionally
        // missing bundle. In the isolated container test use the same requests
        // with the actual Git object and bundle, and reconcile the echo output.
        let repo = std::env::var_os("IEO_TEST_P07_REPRO_REPO").map(std::path::PathBuf::from);
        let live = repo.is_some();
        let image = if live {
            assert_ne!(sha, SHA1);
            std::fs::write(
                dir.path()
                    .join(q["body"]["bundle_digest"].as_str().unwrap()),
                b"r58",
            )
            .unwrap();
            std::env::var("IEO_TEST_REPRO_IMAGE").unwrap()
        } else {
            format!("sha256:{}", "1".repeat(64))
        };
        let runner = Runner::new(
            repo.as_deref().unwrap_or(dir.path()),
            dir.path(),
            dir.path(),
            image,
        )
        .unwrap();
        track_starts(&e);
        let keys = || count(&e, "SELECT count(*) FROM repro_starts");
        if first == "worker" {
            worker(&e, &runner);
            assert_eq!(count(&e, "SELECT count(*) FROM review_pending_pr_scope"), 1);
            assert_eq!(changes(&e), (0, 0));
            let held = row(&e, G4) == q;
            let progressed = other && !row(&e, G6)["run_key"].is_null();
            println!(
                "P07 R58-1 case={case} pre held={held} other_reserved={progressed} keys={}",
                keys()
            );
            if !held || progressed != other || keys() != i64::from(other) {
                bad.push((first, "before service"));
            }
            // Relaunch while still unresolved. A running job is only observed.
            worker(&e, &runner);
            if row(&e, G4) != q || keys() != i64::from(other) {
                bad.push((first, "second worker"));
            }
        }
        restart(&mut e, Some(&cfg));
        assert_eq!(count(&e, "SELECT count(*) FROM review_pending_pr_scope"), 0);
        assert_eq!(changes(&e).0, i64::from(away));
        worker(&e, &runner);
        if other {
            worker(&e, &runner);
        }
        let until = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while count(
            &e,
            "SELECT count(*) FROM repro_requests WHERE state='running'",
        ) > 0
        {
            assert!(std::time::Instant::now() < until);
            std::thread::sleep(std::time::Duration::from_millis(130));
            ieo_coord::repro::tick(&mut e.db(), "repo-a", &runner).unwrap();
        }
        let state = if live { "finished" } else { "runner_failed" };
        let expected = if away || other {
            "rejected_stale_generation"
        } else {
            state
        };
        let after = row(&e, G4);
        let job = row(&e, active);
        let n = count(&e, "SELECT count(*) FROM repro_starts");
        println!(
            "P07 R58-1 case={case} first={first} restored={} q4={} active={} keys={n}",
            changes(&e).0,
            after["state"],
            job["state"]
        );
        if after["state"] != expected || n != i64::from(!away) {
            bad.push((first, "restored"));
            continue;
        }
        if away || other {
            assert!(after["run_key"].is_null() && after["runner_image"].is_null());
        }
        if !away {
            let key = job["run_key"].as_str().unwrap();
            assert_eq!(
                e.db()
                    .query_one("SELECT key FROM repro_starts WHERE id=$1", &[&active])
                    .unwrap()
                    .get::<_, String>(0),
                key
            );
            if live {
                assert_eq!(job["result"]["exit_code"], 0);
                assert_eq!(job["result"]["stdout"], hex::encode(format!("{active}\n")));
            } else {
                assert!(
                    job["result"]["reason"]
                        .as_str()
                        .unwrap()
                        .contains("os error 2")
                );
            }
        }
        for boot in 0..2 {
            if boot == 1 {
                restart(&mut e, Some(&cfg));
            }
            verify(&e, G4, "G4", sha, expected);
            if other {
                verify(&e, G6, "G6", sha, state);
            }
            worker(&e, &runner);
            assert_eq!(row(&e, G4), after);
            assert_eq!(row(&e, active), job);
            assert_eq!(receipts(&e), original);
            assert_eq!(count(&e, "SELECT count(*) FROM repro_starts"), n);
        }
        println!(
            "P07 R58-1 case={case} first={first} replay=200 restart=200 unchanged=true rootless={live}"
        );
    }
    assert!(bad.is_empty(), "{case} {bad:?}");
}

#[test]
fn p07_r58_1_old_departure_never_reserves() {
    queue_case("QUEUEAWAY");
}

#[test]
fn p07_r58_1_valid_request_waits_for_service() {
    queue_case("QUEUEOK");
}

#[test]
fn p07_r58_1_same_repo_other_task_can_progress() {
    queue_case("QUEUEOTHER");
}

// Two external acceptances of PR 7 were already on disk when the service
// migrated. A first internal submit must not turn either into pending work.
fn external_receipts(e: &Env) -> Value {
    e.db()
        .query_one(
            "SELECT jsonb_agg(jsonb_build_array(to_jsonb(j),to_jsonb(v)) ORDER BY j.event_seq)
         FROM judgments j JOIN history v ON v.action='verdict.recorded'
           AND v.subject->>'judgment_id'=j.judgment_id
         WHERE j.outcome='accepted' AND NOT (v.subject ? 'approval_seq')",
            &[],
        )
        .unwrap()
        .get(0)
}

#[test]
fn p07_r61_1_first_pr_after_migration_keeps_external_verdicts_resolved() {
    let (cfg, _dir, _api) = checks();
    let ids = ["before-submit", "after-submit"];
    for pr in [7, 8] {
        let Some(mut e) = start_with_github(Some(cfg.clone())) else {
            return;
        };
        if !old(&mut e, "EXTERNALDOUBLE") {
            external_start(&mut e, false, Some(&cfg));
            assert_eq!(judge(&e, "J2", "01-01").1["outcome"], "accepted");
            legacy_shape(&e, "history",
                "UPDATE history SET subject=subject-'pr_checks'-'external_pr'-'approval_seq'-'repo_id'-'sprint_id'-'review_cut'
                 WHERE action='verdict.recorded'", &[]);
        }
        let original = external_receipts(&e);
        assert_eq!(original.as_array().unwrap().len(), 2);
        assert_eq!(count(&e, "SELECT count(*) FROM review_transitions"), 0);
        restart(&mut e, Some(&cfg));
        let pending = |e: &Env| count(e, "SELECT count(*) FROM review_pending_pr_scope");
        assert_eq!(pending(&e), 0);
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM judgments j WHERE review_input_pr(j)=7"
            ),
            2
        );
        let post = |e: &Env, id: &str| e.post("gr-a", REPRO, &request(id, "G1", SHA1));
        assert_eq!(post(&e, ids[0]).0, 202);
        let mut event = r10_event("first-submit", "submit", SHA1, 0);
        event["pull_request"] = json!(pr);
        assert_eq!(e.post("assigner", REVIEW, &event).0, 201);
        let after = pending(&e);
        let digest: String = e
            .db()
            .query_one(
                "SELECT digest FROM sprint_revisions WHERE sprint_id='POC-01' AND revision=5",
                &[],
            )
            .unwrap()
            .get(0);
        let take = r13_takeover(&e, &digest, 1, "G1", SHA1, "takeover");
        let late = post(&e, ids[1]);
        let dir = tempfile::tempdir().unwrap();
        let runner = Runner::new(
            dir.path(),
            dir.path(),
            dir.path(),
            format!("sha256:{}", "1".repeat(64)),
        )
        .unwrap();
        track_starts(&e);
        for _ in ids {
            worker(&e, &runner);
        }
        let keys = count(&e, "SELECT count(*) FROM repro_starts");
        println!(
            "P07 R61-1 pr={pr} accepted=2 before=0 submit=201 after={after} takeover={} new={} keys={keys}",
            take.0, late.0
        );
        assert_eq!(
            (after, take.0, late.0, keys),
            (0, 201, 202, 2),
            "{take:?} {late:?}"
        );
        let jobs = |e: &Env| ids.map(|id| row(e, id));
        let initial = jobs(&e);
        assert_ne!(initial[0]["run_key"], initial[1]["run_key"]);
        for boot in 0..2 {
            if boot > 0 {
                restart(&mut e, Some(&cfg));
            }
            for id in ids {
                verify(&e, id, "G1", SHA1, "runner_failed");
            }
            worker(&e, &runner);
            assert_eq!(jobs(&e), initial);
            assert_eq!(count(&e, "SELECT count(*) FROM repro_starts"), 2);
            assert_eq!(
                count(
                    &e,
                    "SELECT count(DISTINCT q.request_id) FROM repro_requests q
                JOIN repro_starts s ON (s.id,s.key)=(q.request_id,q.run_key)"
                ),
                2
            );
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM role_takeovers WHERE assignment_id='G1' AND generation=0"
                ),
                1
            );
            assert_eq!(pending(&e), 0);
            assert_eq!(external_receipts(&e), original);
            println!(
                "P07 R61-1 pr={pr} boot={boot} pending=0 takeovers=1 replay=200x2 keys=2 immutable=true"
            );
        }
    }
}

// Single-checkout CI recreates the two old receipts. Upgrade runs instead
// import the original HTTP judgments, including their exact evidence lists.
fn external_pair(e: &mut Env, tag: &str, pr: u64) -> Value {
    if !old(e, tag) {
        external_start(e, false, None);
        assert_eq!(transfer(e).0, 201);
        if pr == 8 {
            let merged = evidence(
                e,
                "eight",
                "merge",
                json!({"head_sha":SHA1,"merged_sha":MERGE,"pull_request":8,"source_ref":"pull/8"}),
            );
            assert_eq!(merged.0, 201);
            for id in ["build", "check"] {
                let ci = evidence(
                    e,
                    &format!("{id}8"),
                    "ci_run",
                    json!({"sha":SHA1,"pull_request":8,"source_ref":format!("fixture/{id}"),"conclusion":"success"}),
                );
                assert_eq!(ci.0, 201);
            }
        }
        review(e, pr, "x", "peer", "approved");
        if tag != "CLEAR" {
            review(e, pr, "no", "q", "changes_requested");
            review(e, pr, "clear", "q", "dismissed");
        }
        // As in R57, emulate the pre-renewal judge only while building J2.
        legacy_shape(
            e,
            "history",
            "UPDATE history SET action='fixture.first' WHERE action='verdict.recorded'",
            &[],
        );
        let accepted = judge(e, "J2", "01-01");
        assert_eq!(accepted.1["outcome"], "accepted", "{accepted:?}");
        legacy_shape(e,"history",
            "UPDATE history SET action='verdict.recorded',
              subject=subject-'pr_checks'-'external_pr'-'approval_seq'-'repo_id'-'sprint_id'-'review_cut'
             WHERE action IN ('fixture.first','verdict.recorded')",&[]);
        legacy_shape(
            e,
            "history",
            "UPDATE history SET subject=subject-'departing_branch'-'review_cut'-'evidence_cut'
             WHERE action='assignment.issued'",
            &[],
        );
    }
    let original = external_receipts(e);
    assert_eq!(original.as_array().unwrap().len(), 2);
    for (i, vote) in ["evidence:yes", "evidence:x"].into_iter().enumerate() {
        let inputs = original[i][0]["facts"]["inputs"].as_array().unwrap();
        assert!(inputs.contains(&json!(vote)));
        assert!(original[i][1]["subject"].get("pr_checks").is_none());
    }
    assert_eq!(count(e, "SELECT count(*) FROM review_transitions"), 0);
    original
}

#[test]
fn p07_r62_1_legacy_external_pr_scope_survives_handoff_and_restart() {
    let (cfg, _dir, _api) = checks();
    let mut unexpected = Vec::new();
    for standalone in [false, true] {
        for (tag, configured, withdraw) in [
            ("CLEAR", true, false),
            ("CLEAR", false, false),
            ("SAME", true, false),
            ("SAME", false, false),
            ("DIFF", false, false),
            ("DIFF", true, true),
            ("DIFF", true, false),
        ] {
            let Some(mut e) = start() else { return };
            let pr = if tag == "SAME" { 7 } else { 8 };
            let original = external_pair(&mut e, tag, pr);
            drop(e.http_server.take());
            if standalone {
                ieo_coord::api::migrate(&mut e.db()).unwrap();
            }
            let github = configured.then_some(&cfg);
            restart(&mut e, github);
            let inputs: Value = e
                .db()
                .query_one(
                    "SELECT jsonb_agg(review_input_pr(j) ORDER BY j.event_seq) FROM judgments j",
                    &[],
                )
                .unwrap()
                .get(0);
            assert_eq!(inputs, json!([7, pr]));
            if withdraw {
                review(&e, pr, "withdraw", "peer", "dismissed");
            }
            let renew = tag != "CLEAR" && (pr == 7 || !configured);
            let case = format!(
                "tag={tag} configured={configured} withdraw={withdraw} standalone={standalone}"
            );
            for boot in 0..2 {
                if boot > 0 {
                    restart(&mut e, github);
                }
                let got = r13_next(&e, false);
                let allow = !withdraw && !renew;
                println!(
                    "P07 R62-1 {case} inputs={inputs} boot={boot} next={}",
                    got.0
                );
                assert_eq!(external_receipts(&e), original);
                assert_eq!(count(&e, "SELECT count(*) FROM review_transitions"), 0);
                if got.0 != expected(boot, allow) {
                    unexpected.push((case.clone(), boot, got));
                    continue;
                }
                if !allow {
                    r17_prerequisite_denied(got);
                }
                issued_once(&e, allow);
            }
            if renew {
                review(&e, pr, "fresh", "z", "approved");
                r17_prerequisite_denied(r13_next(&e, false));
                issued_once(&e, false);
                let j = judge(&e, "J3", "01-01");
                assert_eq!(j.1["outcome"], "accepted", "{j:?}");
                assert!(
                    j.1["facts"]["inputs"]
                        .as_array()
                        .unwrap()
                        .contains(&json!("evidence:fresh"))
                );
                assert_eq!(r13_next(&e, false).0, 201);
                restart(&mut e, github);
                assert_eq!(r13_next(&e, false).0, 200);
                issued_once(&e, true);
                assert_eq!(external_receipts(&e), original);
                println!(
                    "P07 R62-1 {case} approval_only=409 renewed=201 replay=200 issued=1 attempts=1"
                );
            }
        }
    }
    assert!(unexpected.is_empty(), "{unexpected:?}");
}

#[test]
fn p07_r63_1_legacy_external_scope_is_fixed_before_first_issuance() {
    let (cfg, _dir, _api) = checks();
    let mut unexpected = Vec::new();
    for standalone in [false, true] {
        for (first, withdraw) in [(false, false), (true, false), (true, true)] {
            let Some(mut e) = start() else { return };
            let original = external_pair(&mut e, "DIFF", 8);
            drop(e.http_server.take());
            let policies = |e: &Env| -> Value {
                e.db()
                    .query_one(
                        "SELECT coalesce(jsonb_object_agg(judgment_id,pr_checks),'{}')
                       FROM review_legacy_pr_scope WHERE repo_id='repo-a'",
                        &[],
                    )
                    .unwrap()
                    .get(0)
            };
            if standalone {
                ieo_coord::api::migrate(&mut e.db()).unwrap();
            }
            if standalone {
                assert_eq!(policies(&e), json!({}));
            }
            let pinned = json!({"prior-external":first,"J2":first});
            let case = format!("standalone={standalone} first={first} withdraw={withdraw}");
            let allow = first && !withdraw;
            let mut valid = true;
            for (boot, configured) in [first, !first, !first].into_iter().enumerate() {
                restart(&mut e, configured.then_some(&cfg));
                let saved = policies(&e);
                valid &= saved == pinned;
                assert_eq!(external_receipts(&e), original);
                assert_eq!(count(&e, "SELECT count(*) FROM review_transitions"), 0);
                if first && boot == 0 {
                    // Delay the first request so replay cannot mask a bad refusal.
                    issued_once(&e, false);
                    continue;
                }
                if withdraw && boot == 1 {
                    review(&e, 8, "withdraw", "peer", "dismissed");
                }
                let got = r13_next(&e, false);
                let issued = count(
                    &e,
                    "SELECT count(*) FROM assignments WHERE assignment_id='D2'",
                );
                let attempts = count(
                    &e,
                    "SELECT coalesce(sum(issued),0)::bigint FROM task_attempts WHERE task_id='01-02'",
                );
                println!(
                    "P07 R63-1 {case} boot={boot} configured={configured} saved={saved} next={} issued={issued} attempts={attempts}",
                    got.0
                );
                if got.0 != expected(u64::from(boot == 2), allow) {
                    valid = false;
                    continue;
                }
                if !allow {
                    r17_prerequisite_denied(got);
                }
                issued_once(&e, allow);
            }
            if !valid {
                unexpected.push(case);
                continue;
            }
            if !first {
                // Both external merges exist. Under configured checks a new
                // G3 must not arbitrarily pick one. Renew in SHA-only mode.
                restart(&mut e, None);
                review(&e, 8, "fresh", "z", "approved");
                r17_prerequisite_denied(r13_next(&e, false));
                issued_once(&e, false);
                let j = judge(&e, "J3", "01-01");
                assert_eq!(j.1["outcome"], "accepted", "{j:?}");
                assert!(
                    j.1["facts"]["inputs"]
                        .as_array()
                        .unwrap()
                        .contains(&json!("evidence:fresh"))
                );
                assert_eq!(r13_next(&e, false).0, 201);
                restart(&mut e, None);
                assert_eq!(r13_next(&e, false).0, 200);
                issued_once(&e, true);
                println!(
                    "P07 R63-1 {case} approval_only=409 renewed=201 replay=200 issued=1 attempts=1"
                );
            }
            assert_eq!(policies(&e), pinned);
            assert_eq!(external_receipts(&e), original);
            assert_eq!(count(&e, "SELECT count(*) FROM review_transitions"), 0);
        }
    }
    assert!(unexpected.is_empty(), "{unexpected:?}");
}

fn prior_policy(e: &Env) -> Option<bool> {
    e.db()
        .query_one(
            "SELECT (SELECT pr_checks FROM review_legacy_pr_scope
         WHERE repo_id='repo-a' AND judgment_id='prior-external')",
            &[],
        )
        .unwrap()
        .get(0)
}

#[test]
fn p07_r64_1_modern_external_scope_survives_policy_switch() {
    let (cfg, _dir, _api) = checks();
    let mut mismatches = Vec::new();
    for (first, pr) in [(false, 8), (true, 8), (true, 7)] {
        let Some(mut e) = start_with_github(first.then_some(cfg.clone())) else {
            return;
        };
        r18_plan(&e, false);
        external_evidence(&e, "configured");
        assert_eq!(
            judge(&e, "prior-external", "01-01").1["outcome"],
            "accepted"
        );
        let original = prior_record(&e);
        assert_eq!(original.1.get("approval_seq"), Some(&Value::Null));
        assert_eq!(original.1["external_pr"].as_u64(), first.then_some(7));
        review(&e, pr, "later", "q", "changes_requested");
        let allow = first && pr == 8;
        for boot in 0..3 {
            if boot == 0 {
                if allow {
                    // Issue for the first time only after changing the policy.
                    issued_once(&e, false);
                    continue;
                }
            } else {
                restart(&mut e, (!first).then_some(&cfg));
            }
            assert_eq!(prior_policy(&e), None);
            assert_eq!(count(&e, "SELECT count(*) FROM review_transitions"), 0);
            let next = r13_next(&e, false);
            let issued = count(
                &e,
                "SELECT count(*) FROM assignments WHERE assignment_id='D2'",
            );
            let attempts = count(
                &e,
                "SELECT coalesce(sum(issued),0)::bigint FROM task_attempts WHERE task_id='01-02'",
            );
            println!(
                "P07 R64-1 first={first} objection={pr} boot={boot} next={} issued={issued} attempts={attempts}",
                next.0
            );
            assert_eq!(prior_record(&e), original);
            if next.0 != expected(u64::from(boot == 2), allow) {
                mismatches.push((first, pr, boot));
                continue;
            }
            if !allow {
                r17_prerequisite_denied(next);
            }
            issued_once(&e, allow);
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

#[test]
fn p07_r64_2_handoff_uses_each_prior_verdict_scope() {
    let (cfg, _dir, _api) = checks();
    let mut mismatches = Vec::new();
    for legacy in [false, true] {
        for first in [false, true] {
            let Some(mut e) = start_with_github(first.then_some(cfg.clone())) else {
                return;
            };
            external_start(&mut e, legacy, first.then_some(&cfg));
            let original = prior_record(&e);
            let pin = legacy.then_some(first);
            assert_eq!(prior_policy(&e), pin);
            return_to_pr(&e, 8);
            review(&e, 8, "x", "x", "approved");
            review(&e, 8, "no", "q", "changes_requested");
            review(&e, 8, "clear", "q", "dismissed");
            let current = (!first).then_some(&cfg);
            restart(&mut e, current);
            assert_eq!(prior_policy(&e), pin);
            let j = judge(&e, "J2", "01-01");
            assert_eq!(j.0, 201, "{j:?}");
            let used = j.1["facts"]["inputs"].as_array().unwrap();
            assert!(used.contains(&json!("claim:returned-yes")));
            let x = used.contains(&json!("evidence:x"));
            let g = release(&e);
            let d = r13_next(&e, false);
            let case = format!("legacy={legacy} first={first}");
            println!(
                "P07 R64-2 {case} pin={pin:?} J2={} x={x} G6={} D2={}",
                j.1["outcome"], g.0, d.0
            );
            assert_eq!(prior_record(&e), original);
            let outcome = if first { "accepted" } else { "not_accepted" };
            if j.1["outcome"] != outcome
                || x != first
                || (g.0, d.0) != (expected(0, first), expected(0, first))
            {
                mismatches.push(case);
                continue;
            }
            issued_once(&e, first);
            if !first {
                retained(&e);
                r17_prerequisite_denied(d);
                review(&e, 8, "fresh", "z", "approved");
                retained(&e);
                r17_prerequisite_denied(r13_next(&e, false));
                issued_once(&e, false);
                let new = judge(&e, "J3", "01-01");
                assert_eq!(new.1["outcome"], "accepted", "{new:?}");
                let used = new.1["facts"]["inputs"].as_array().unwrap();
                assert!(
                    used.contains(&json!("evidence:fresh"))
                        && used.contains(&json!("claim:returned-yes"))
                        && !used.contains(&json!("evidence:x"))
                );
                assert_eq!((release(&e).0, r13_next(&e, false).0), (201, 201));
                issued_once(&e, true);
            }
            restart(&mut e, current);
            assert_eq!((release(&e).0, r13_next(&e, false).0), (200, 200));
            assert_eq!(
                count(
                    &e,
                    "SELECT count(*) FROM assignments WHERE assignment_id='G6' AND generation=0"
                ),
                1
            );
            issued_once(&e, true);
            assert_eq!(prior_record(&e), original);
            assert_eq!(prior_policy(&e), pin);
            println!(
                "P07 R64-2 {case} renewed={} G6=201/200 D2=201/200 issued=1 attempts=1",
                !first
            );
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}
