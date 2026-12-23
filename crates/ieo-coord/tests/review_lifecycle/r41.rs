//! Each control pairs the previous release's HTTP receipts with the
//! equivalent rows for fresh single-checkout test environments.
use super::*;

pub(super) fn preissue(e: &Env) {
    // The current API does not issue a successor to a pending review.
    // Copy that issuance from the first generation in the disposable DB.
    e.db().batch_execute("BEGIN;
        INSERT INTO assignments
        SELECT assignment_id,1,repo_id,role,sprint_id,sprint_revision,task_id,target_sha,issued_by,
            policy_digest,request || '{\"generation\":1,\"expected_current\":{\"assignment_id\":\"G1\",\"generation\":0}}',now()
        FROM assignments WHERE assignment_id='G1' AND generation=0;
        INSERT INTO history(actor,action,subject)
        SELECT actor,action,jsonb_set(subject-'evidence_cut','{generation}','1')
        FROM history WHERE action='assignment.issued' AND subject->>'assignment_id'='G1';
        UPDATE assignment_heads SET generation=1 WHERE assignment_id='G1';
        UPDATE task_attempts SET issued=2 WHERE task_id='01-01' AND role='guardrail';
        COMMIT;").unwrap();
}

#[test]
fn p07_r41_1_successor_precedes_invalidation() {
    check_first_binding(true);
}

fn moved(e: &Env, tag: &str) {
    push_fixture(e, tag, true, true, false);
}

fn push_fixture(e: &Env, tag: &str, guard_away: bool, dev_away: bool, before_succession: bool) {
    r18_plan(e, false);
    r19_open(e);
    let target = if tag == "SAMEMOVED" { SHA2 } else { SHA3 };
    if before_succession {
        r19_branch(e, "early", target);
    }
    r11_develop(e, 1, target);
    assert_eq!(r19_guard(e, 0, target).0, 201);
    submit(e, 0, target);
    r10_verdict(e, "ok", target, 0, false);
    r11_evidence(e, target, "checks");
    assert_eq!(judge(e, "old-ok", "01-01").1["outcome"], "accepted");
    if guard_away {
        assert_eq!(transfer(e).0, 201);
    }
    if dev_away {
        assert_eq!(
            assign(
                e,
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
    }
    no_old_cursors(e);
    legacy_shape(
        e,
        "history",
        "UPDATE history SET subject=subject-'departing_branch' WHERE action='assignment.issued'",
        &[],
    );
    for (id, sha) in [("legacy-push", SHA2), ("second-push", SHA3)] {
        if id == "second-push" && tag != "MULTIMOVED" {
            break;
        }
        let request = json!({"branch":"p07","merge":false,"repository":"example/fixture",
            "candidate":{"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","assignment_id":"D1",
            "generation":0,"pull_request":7,"head_sha":sha}});
        let result = json!({"outcome":"pushed","head_sha":sha});
        e.db()
            .execute(
                "INSERT INTO github_write_intents VALUES('repo-a',$1,7,'dev-a',$2,$3)",
                &[&id, &request, &result],
            )
            .unwrap();
    }
}

#[test]
fn p07_r41_2_push_precedes_both_transfers() {
    for tag in ["PUSHMOVED", "MULTIMOVED", "SAMEMOVED"] {
        let Some(mut e) = start() else { return };
        if !old(&mut e, tag) {
            moved(&e, tag);
        }
        let attempts = |e: &Env| {
            count(
                e,
                "SELECT coalesce(sum(issued),0)::bigint FROM task_attempts WHERE task_id='01-02'",
            )
        };
        for pass in 0..2 {
            restart(&mut e, None);
            if tag != "SAMEMOVED" {
                let reply = dependent(&e);
                println!(
                    "P07 R41-2 tag={tag} pass={pass} before={} attempts={}",
                    reply.0,
                    attempts(&e)
                );
                r17_prerequisite_denied(reply);
                assert_eq!(attempts(&e), 0);
            }
        }
        if tag != "SAMEMOVED" {
            let target: String = e
                .db()
                .query_one(
                    "SELECT target_sha FROM assignments WHERE assignment_id='D1' AND generation=1",
                    &[],
                )
                .unwrap()
                .get(0);
            r19_branch(&e, "resolved", &target);
        }
        for pass in 0..2 {
            if pass > 0 {
                restart(&mut e, None);
            }
            let next = dependent(&e);
            println!(
                "P07 R41-2 tag={tag} pass={pass} after={} attempts={} violations={}",
                next.0,
                attempts(&e),
                flags(&e)
            );
            assert_eq!(
                (next.0, attempts(&e), flags(&e)),
                (if pass == 0 { 201 } else { 200 }, 1, 0),
                "{next:?}"
            );
        }
    }
}

#[test]
fn p07_r41_3_confirm_then_reuse() {
    check_handoff(true);
}

#[path = "r42.rs"]
mod r42;
