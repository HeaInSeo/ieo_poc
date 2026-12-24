//! Confirmed writes across tasks. Keep prior-vote eligibility separate
//! from the current remote-head gate at issuance and first submission.
use super::*;

#[test]
fn p07_r47_1_other_task_returned_before_submit() {
    let Some((init, cfg, _dir, api)) = github_before_submit() else {
        return;
    };
    drop(init);
    for tag in ["XBOTH", "XREF"] {
        let mut e = start_with_github(Some(cfg.clone())).unwrap();
        let a = import_push(&mut e, tag);
        assert_eq!(count(&e,"SELECT count(*) FROM review_transitions y JOIN review_transitions x ON x.seq>y.seq
                JOIN history d ON d.action='assignment.issued' AND d.subject->>'assignment_id'='D2'
                JOIN history v ON v.action='claim.stored' AND v.subject->>'event_id'='early' AND v.seq<d.seq
                JOIN history back ON back.action='assignment.issued' AND back.subject->>'assignment_id'='D4' AND d.seq<back.seq
                WHERE x.event_id='start-0' AND y.event_id='open-y' AND y.request->>'assignment_id'='D2'
                AND x.response->>'outcome'='recorded' AND y.response->>'developer_push_allowed'='true'
                AND NOT EXISTS(SELECT FROM review_transitions z WHERE z.task_id=y.task_id AND z.seq>y.seq)"),1);
        for pass in 0..3 {
            restart(&mut e, Some(&cfg));
            if pass == 0 {
                r19_branch(&e, "back-a", &a);
                r11_evidence(&e, &a, "checks");
            }
            let pre = count(
                &e,
                "SELECT count(*) FROM review_transitions WHERE request->>'pre_submission'='true'",
            );
            let v = flags(&e);
            let current=replay(&e,r10_claim("early","G1",0,&a,1,false))["counts_for_current_judgment"].clone();
            let q = r16_queue(&e, &format!("r47-repro-{pass}"), 0, &a).0;
            let j = judge(&e, &format!("check-{pass}"), "01-01").1["outcome"].clone();
            let m = publication(&e, &api, &a, 0);
            println!(
                "P07 R47-1 tag={tag} pass={pass} pre={pre} violations={v} current={current} queue={q} judgment={j} merge={m:?}"
            );
            assert_eq!(
                (pre, v, current, q, j, m),
                (
                    1,
                    0,
                    json!(false),
                    409,
                    json!("not_accepted"),
                    ((409, 0), 0)
                )
            );
        }
    }
}

fn pr_holds(tag: &str) {
    let Some(mut e) = start() else {
        return;
    };
    let a = import_push(&mut e, tag);
    let fresh = tag == "PRNEW";
    let request = r10_event("first-submit", "submit", &a, 0);
    let submit_count = |e: &Env| {
        count(
            e,
            "SELECT count(*) FROM review_transitions WHERE task_id='01-01' AND request->>'action'='submit' AND response->>'outcome'='recorded'",
        )
    };
    for pass in 0..3 {
        restart(&mut e, None);
        assert_eq!(
            count(
                &e,
                "SELECT count(*) FROM history WHERE action='review.branch_bound' AND subject->>'task_id'='01-01'"
            ),
            0
        );
        let response = if fresh {
            r19_guard(&e, 0, &a)
        } else {
            e.post("assigner", REVIEW, &request)
        };
        let (n, r, v) = (submit_count(&e), retired(&e), flags(&e));
        let issued = count(
            &e,
            "SELECT count(*) FROM assignments WHERE role='guardrail' AND task_id='01-01'",
        );
        println!(
            "P07 R47-2 tag={tag} pass={pass} before={} reviews={n} retired={r} violations={v} issued={issued}",
            response.0
        );
        assert_eq!(
            (response.0, n, r, v, issued),
            (409, 0, 0, 0, i64::from(!fresh)),
            "{response:?}"
        );
        assert_eq!(response.1["rejections"][0]["code"], "REVIEW_HEAD_MISMATCH");
    }
    r19_branch(&e, "back-a", &a);
    restart(&mut e, None);
    if fresh {
        assert_eq!(r19_guard(&e, 0, &a).0, 201);
    }
    let first = e.post("assigner", REVIEW, &request);
    assert_eq!(first.0, 201, "{first:?}");
    for pass in 0..3 {
        if pass > 0 {
            restart(&mut e, None);
        }
        let again = e.post("assigner", REVIEW, &request);
        let (n, r, v) = (submit_count(&e), retired(&e), flags(&e));
        println!(
            "P07 R47-2 tag={tag} pass={pass} after={} replay={} reviews={n} retired={r} violations={v}",
            first.0, again.0
        );
        assert_eq!((again.0, n, r, v), (200, 1, 0, 0), "{again:?}");
    }
}

#[test]
fn p07_r47_2_pr_only_first_assignment() {
    pr_holds("PRNEW");
}

#[test]
fn p07_r47_2_pr_only_first_submission() {
    pr_holds("PRFIRST");
}

#[path = "r48.rs"]
mod r48;
