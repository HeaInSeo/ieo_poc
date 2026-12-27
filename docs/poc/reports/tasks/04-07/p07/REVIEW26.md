# 04-07 · PR #140 제26차 반려 교정

2026-12-22 KST. [직전 교정](REVIEW24.md)과 원장을 포함한 `5646132de6b31313816a6df568628db13d511d5a`에서 제25차 검토가 판정 전 중단됐다. 같은 커밋의 제26차 전체 독립 검토는 P1 6건과 P2 3건으로 반려됐다. 별도 인계 커밋 `17171f4837a12951b35de8c6e055ee6a75456787`에 보존한 원본의 SHA-256은 `e8b8aaf9ed6745c52470e70b697ce0b4ed40bd899fcb8e41b3dbce2176d42831`다. 사용자가 승인한 교정 1회에 9건을 묶었다. 코드·계약·시험 커밋은 `cc9d3df35f4add0369232d3b7b3fae4ec966027f`이다.

## 판정과 관측

격리 PostgreSQL 17, 코디네이터 HTTP, 로컬 임시 Git 저장소와 모의 GitHub 수신기를 사용했다. 같은 [고정 시험](../../../../../../crates/ieo-coord/tests/review_lifecycle/r26.rs) 9건을 교정 전후에 따로 빌드했다. [교정 전](evidence/review26-before.txt) 9건이 모두 실패했고 [교정 후](evidence/review26-after.txt) 검토 수명 주기 108건에 포함해 모두 통과했다. 아래 병합 관측에서 원격 2건은 head 조회와 병합 요청 각 1건의 합이다.

| 항목 | 교정 전 | 교정 후 |
| --- | --- | --- |
| R26-1 발급과 제출 사이 이탈 | 첫 브랜치 연결 후 옛 보고 유효, 재현 202, 병합 200 | 신규 DB와 이전 DB에서 첫 연결과 두 차례 재기동 뒤 모두 옛 보고 기여 없음, 재현·병합 409, 원격 0건이다. |
| R26-2 이전 병합 409 | 복귀 뒤 이탈 0건, 병합 200 | 이전·현재의 조건부 병합 충돌 모두 이탈 1건, 재병합 409, 원격 0건이다. 다른 PR의 409와 같은 PR의 403은 이탈 0건, 병합 200이다. 원 영수증 값은 유지된다. |
| R26-3 이전 검토 중 변경 | 다음 교정본의 병합 200 | 반려 전 이탈은 두 차례 재기동 뒤에도 위반 1건, 병합 409, 원격 0건이다. 반려 뒤 교정만 있으면 위반 0건, 병합 200, 반복 요청의 원격 쓰기 0건이다. |
| R26-4 선행 판정의 리비전 | 선행 반려에도 후속 배정 201 | 판정 시점에 유효한 상위 반려·보류는 모두 두 차례 재기동 뒤 후속 배정 409다. 뒤늦은 하위 리비전 대조도 유지했다. |
| R26-5 순서 미확정 push | 같은 후보 확인 뒤에도 이탈 1건, 병합 409 | 새 관측 전 두 경우 모두 병합 409, 원격 0건이다. 일치하면 이탈 0건과 병합 200, 변경되면 이탈 1건과 병합 409, 원격 0건이다. |
| R26-6 종결 뒤 인계 | 네 번째 반려 뒤 독립 배정 409 | 반려 한도와 timeout 모두 미해결 상태 409, 인계 뒤 배정 201이다. 복원 이력·종결 결정·outbox·인계가 각각 1건이다. |
| R26-7 교정 단계 | 옛 보고 유효, 재현 202 | 재기동 두 차례 모두 옛 보고는 preserved_late로 보존되고 기여하지 않는다. 재현은 409다. |
| R26-8 무효화 후 후임 | 복귀 확인 뒤 제출 409 | 복귀 관측과 재기동 순서를 나눠 확인했다. 재기동 1회와 2회 모두 확인 뒤 제출 201이다. |
| R26-9 이전 무효화 | 옛 소유자 1건, 보고 유효 | 두 차례 재기동 뒤 옛 소유자 0건, 보고 preserved_late다. |

## 전환과 복원

- 브랜치를 처음 연결하거나 이전 DB를 전환할 때 발급부터 제출까지의 이탈과 각 검토 구간의 위반을 복원한다. 전자는 해당 세대만 폐기한다. 이전 병합 충돌은 해당 PR과 개발 배정·세대·후보 SHA에 연결한다. 과거 push 순서가 불명확하면 새 브랜치 관측을 기다린다. 이전 DB에 순번이 없는 구간은 남은 저장 시각을 사용하므로 동시에 잠금을 기다렸던 요청들의 순서까지 입증하지 못한다.
- 선행 판정에는 사건 리비전과 판정·배정 시점의 이력을 대조한다. 무효화된 이전 검토자의 권한을 복원하지 않으며 후임이 현재 SHA 확인을 기다리는 동안 후임 배정을 유지한다.
- 누락된 종결 결정은 기존 결정·outbox 경로를 사용해 스키마 전환과 한 트랜잭션에서 연결한다. 원 응답은 보존한다. 공개 Rust 함수 `migrate`의 오류 타입이 `postgres::Error`에서 `Box<dyn std::error::Error + Send + Sync>`로 바뀐다. 저장소 내 호출부의 빌드를 확인했다. 외부에서 이전 오류 타입을 직접 지정한 호출부는 조정이 필요할 수 있다.

## 재현과 범위

[회귀 색인](evidence/review26-regression.json)에 실행 파일, 소스, 전후 로그, 제외한 예행의 지문을 남겼다. 최초 이전 DB 대조는 9건 통과했고 CI 모의 대조는 7건 통과, 2건 실패했다. 모의 데이터의 순번을 이전 스키마와 맞추고 종결 결정·outbox 단일 기록 검증을 보강한 뒤 최종 시험 파일로 전후 대조를 반복했다.

기준 main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7`의 격리 사본에 아래 소스를 `crates/ieo-coord/tests/legacy_seed.rs`로 추가했다. 이전 코디네이터 HTTP로 생성한 DB 21개를 각각 `IEO_TEST_P07_LEGACY_〈모드〉`로 전달했다. BASE는 `IEO_TEST_P07_LEGACY_TEMPLATE`에도 연결했다. 기존 10개에 MULTIPUSH, PRESUB, OLDROUND, ALLOWED, REJECT, HOLD, FOURTH, TIMEOUT, CORRECTION, INVALID, CONFLICT를 더했다. 각 시험에서 전용 사본을 전환했다. CI와 같이 사본이 없는 조건에서도 9건을 실행했다. 두 로그의 `P07 R26-`부터 각 줄 끝까지 추출해 바이트순으로 정렬하고 각 줄에 LF를 붙였다. 세부 관측 34개가 모두 일치했고 SHA-256은 `527e15553c1da16af6911300557e4137d74d15a6f1f8d216079a9011af28c58e`다.

통합 17개 대상 267건과 단위 14건이 통과했다. X-06 전용 kind 2건은 제외했다. Rust 형식·Clippy·OpenAPI 검사를 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 교정 전 실패와 교정 후 통과를 보존했다.

시험 역할 모델 전송과 실제 GitHub 쓰기는 0건이다. 04-07 부분 검증이며 시험 PR #4의 실제 독립 승인과 T08 A2 실행 여부·잔여량 확인은 별도다. 보고서와 원장을 포함한 최종 SHA에 전체 독립 검토 1회를 요청한다.

<details>
<summary>이전 DB 생성 시험 소스</summary>

```rust
mod common;
use common::*;
use serde_json::json;

#[test]
fn legacy_approval() {
    for mode in [
        "BASE",
        "LATE",
        "AFTER",
        "BEFORE",
        "RETURN",
        "ASSIGNED",
        "PREISSUED",
        "BEFOREISSUE",
    ] {
        let mut e = start().unwrap();
        ready_sprint(&e, 4);
        let path = "/v0/coordinator/review-transitions";
        let mut submit = json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
       "pull_request":7,"assignment_id":"G1","generation":0,"event_id":"submitted","action":"submit","head_sha":SHA1});
        let late = mode == "LATE";
        if late {
            assert_eq!(
                assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
                201
            );
            let mut open = submit.clone();
            open["action"] = json!("open");
            open["assignment_id"] = json!("D1");
            open["event_id"] = json!("opened");
            let got = e.post("assigner", path, &open);
            assert_eq!(got.0, 201, "{got:?}");
        }
        let previous = if late {
            json!({"assignment_id":"D1","generation":0})
        } else {
            json!(null)
        };
        let got = e.post(
            "assigner",
            "/v0/coordinator/assignments",
            &json!({
      "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":u64::from(late),
      "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
      "expected_current":previous,"branch_ref":"refs/heads/p07"}),
        );
        assert_eq!(got.0, 201, "{got:?}");
        let branch = |id: &str, sha: &str| {
            assert_eq!(
                evidence(
                    &e,
                    id,
                    "branch_head",
                    json!({"sha":sha,"ref":"refs/heads/p07","source_ref":id})
                )
                .0,
                201
            )
        };
        if mode == "BEFORE" || mode == "BEFOREISSUE" {
            branch("old", SHA2);
            branch("current", SHA1);
        }
        assert_eq!(
            assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
            201
        );
        if matches!(mode, "PREISSUED" | "BEFOREISSUE") {
            let mut open = submit.clone();
            open["action"] = json!("open");
            open["assignment_id"] = json!("D1");
            open["event_id"] = json!("opened");
            assert_eq!(e.post("assigner", path, &open).0, 201);
            assert_eq!(
                e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &report("guardrail", "claim-legacy", "G1", 0, "01-01", SHA1)
                )
                .0,
                202
            );
            if mode == "PREISSUED" {
                branch("left", SHA2);
                branch("returned", SHA1);
            }
            println!("LEGACY_DB_{mode}={} READY", e.dbname);
            e.base = None;
            continue;
        }
        assert_eq!(e.post("assigner", path, &submit).0, 201);
        assert_eq!(
            e.post(
                "gr-a",
                "/v0/agent/reports",
                &report("guardrail", "claim-legacy", "G1", 0, "01-01", SHA1)
            )
            .0,
            202
        );
        submit["event_id"] = json!("legacy");
        submit["action"] = json!("approve");
        submit["report_id"] = json!("claim-legacy");
        submit["report_revision"] = json!(1);
        let got = e.post("assigner", path, &submit);
        assert_eq!(got.1["approved_head"], SHA1, "{got:?}");
        if mode == "ASSIGNED" {
            for (n, s) in [(1, SHA2), (2, SHA1)] {
                let g=e.post("assigner","/v0/coordinator/assignments",&json!({
          "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":n,
          "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":s,
          "expected_current":{"assignment_id":"D1","generation":n-1},"branch_ref":"refs/heads/p07"}));
                assert_eq!(g.0, 201, "{g:?}");
            }
        }
        if matches!(mode, "AFTER" | "RETURN") {
            branch("legacy-away", SHA2);
        }
        if mode == "RETURN" {
            branch("returned", SHA1);
        }
        assert_eq!(
            e.db()
                .query_one(
                    "SELECT count(*) FROM history WHERE action='review.branch_bound'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            0
        );
        println!("LEGACY_DB_{mode}={} APPROVED", e.dbname);
        e.base = None;
    }
}
fn fixture_git(dir: &std::path::Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn confirmed_push() {
    for idx in 0..3 {
        let lost = idx == 1;
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("dev");
        let remote = dir.path().join("remote");
        for p in [&repo, &remote] {
            std::fs::create_dir(p).unwrap();
        }
        fixture_git(&repo, &["init", "-b", "p07"]);
        fixture_git(&remote, &["init", "--bare"]);
        let commit = |label: &str| {
            fixture_git(&repo, &["commit", "--allow-empty", "-m", label]);
            fixture_git(&repo, &["rev-parse", "HEAD"])
        };
        let a = commit("original");
        fixture_git(
            &repo,
            &["push", remote.to_str().unwrap(), "HEAD:refs/heads/p07"],
        );
        let b = commit("first");
        let c = commit("second");
        let token = dir.path().join("fixture");
        let bundle = dir.path().join("candidate.bundle");
        std::fs::write(&token, "fixture").unwrap();
        fixture_git(
            &repo,
            &["bundle", "create", bundle.to_str().unwrap(), "HEAD"],
        );
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let config = ieo_coord::github_write::Config::loopback(
            server.server_addr().to_ip().unwrap().port(),
            json!({"repo-a":{"repository":"example/fixture","push_token_file":token,
        "push_bundle_file":bundle,"merge_token_file":token,"required_checks":["fixture/check"]}}),
            remote.clone(),
        );
        let mut e = start_with_github(Some(config.clone())).unwrap();

        ready_sprint(&e, 4);
        assert_eq!(
            e.post(
                "assigner",
                "/v0/coordinator/assignments",
                &json!({
      "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":0,
      "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":a,
      "expected_current":null,"branch_ref":"refs/heads/p07"})
            )
            .0,
            201
        );
        assert_eq!(
            e.post(
                "assigner",
                "/v0/coordinator/review-transitions",
                &json!({
       "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","pull_request":7,
       "assignment_id":"D1","generation":0,"event_id":"opened","action":"open","head_sha":a})
            )
            .0,
            201
        );
        let reply = |url: &str, body: serde_json::Value, status: u16| {
            let req = server
                .recv_timeout(std::time::Duration::from_secs(8))
                .unwrap()
                .unwrap();
            assert_eq!(req.method(), &tiny_http::Method::Get);
            assert!(req.url().ends_with(url), "{}", req.url());
            req.respond(
                tiny_http::Response::from_string(body.to_string()).with_status_code(status),
            )
            .unwrap();
        };
        let pull = |pr: i32, branch: &str, head: &str| {
            reply(
                "/pulls/7",
                json!({"number":pr,"state":"open",
        "head":{"repo":{"full_name":"example/fixture"},"ref":branch,"sha":head},
        "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}}),
                200,
            )
        };
        let push = |e: &Env, key: &str, n: u64, prior: &str, sha: &str, lose: bool| {
            if lose {
                e.db().batch_execute("CREATE FUNCTION lose_result() RETURNS trigger LANGUAGE plpgsql AS
                $$ BEGIN RAISE EXCEPTION 'fixture lost result'; END; $$;
                CREATE TRIGGER drop_receipt BEFORE UPDATE ON github_write_intents FOR EACH ROW EXECUTE FUNCTION lose_result();").unwrap();
            }
            let got = std::thread::scope(|scope| {
                let send = scope.spawn(|| {
                    e.post_k(
                        "dev-a",
                        "/v0/coordinator/github/push",
                        key,
                        &json!({
                "repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":sha,
                "pull_request":7,"assignment_id":"D1","generation":n}),
                    )
                });
                pull(7, "p07", prior);
                send.join().unwrap()
            });
            assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), sha);
            if lose {
                assert_eq!(got.0, 500, "{got:?}");
                e.db()
                    .batch_execute("DROP TRIGGER drop_receipt ON github_write_intents")
                    .unwrap();
            } else {
                assert_eq!(got.1["outcome"], "pushed", "{got:?}");
            }
        };
        let reconcile = |e: &Env, key: &str, pr, branch: &str, head: &str, status: Option<u16>| {
            std::thread::scope(|scope| {
                let send = scope.spawn(|| {
                    e.post(
                        "judge",
                        "/v0/coordinator/github/reconcile",
                        &json!({"repo_id":"repo-a","request_id":key}),
                    )
                });
                pull(pr, branch, head);
                if let Some(status) = status {
                    reply(
                        "/git/ref/heads/p07",
                        json!({"ref":"refs/heads/p07","object":{"sha":head}}),
                        status,
                    );
                }
                send.join().unwrap()
            })
        };
        push(&e, "legacy-push", 0, &a, &b, lost);
        if lost {
            e.reopen_github_server(config);
            let got = reconcile(&e, "legacy-push", 7, "p07", &b, Some(200));
            assert_eq!(got.1["outcome"], "pushed", "{got:?}");
        }
        let mode = if idx == 2 {
            push(&e, "second-push", 0, &b, &c, false);
            r11_develop(&e, 1, &c);
            assert_eq!(r19_guard(&e, 0, &c).0, 201);
            submit(&e, 0, &c);
            assert_eq!(r10_verdict(&e, "ok", &c, 0, false)["phase"], "Approved");
            r11_evidence(&e, &c, "checks");
            "MULTIPUSH"
        } else if lost {
            "RECOVERED"
        } else {
            "PUSH"
        };
        println!("LEGACY_DB_{mode}={} READY", e.dbname);
        e.base = None;
    }
}
use serde_json::Value;
const REVIEW: &str = "/v0/coordinator/review-transitions";
const GUARD_CP: &str = "/v0/repos/repo-a/roles/guardrail/checkpoints";
const R16_LAST: &str = "5555555555555555555555555555555555555555";
fn r10_claim(
    id: &str,
    aid: &str,
    generation: u64,
    head: &str,
    revision: u64,
    rejected: bool,
) -> serde_json::Value {
    let mut r = report("guardrail", id, aid, generation, "01-01", head);
    r["event_revision"] = json!(revision);
    if rejected {
        r["body"]["verdict"] = json!("reject");
        r["body"]["findings"] = json!([{"finding_id":"F1","violated_condition":"fixture",
        "reproduction":{"command":"fixture","input":"fixture"},"expected":"yes","actual":"no",
        "severity":"P2","confidence":"reproduced","original_log_ref":"logs/1.txt"}]);
    }
    r
}
fn r10_event(id: &str, action: &str, head: &str, generation: u64) -> serde_json::Value {
    json!({"event_id":id,"action":action,"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
        "head_sha":head,"pull_request":7,"assignment_id":"G1","generation":generation})
}
fn r10_start(e: &Env, ceiling: u64) {
    ready_sprint(e, ceiling);
    for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
        let result = assign(e, role, id, 0, "01-01", SHA1, json!(null));
        assert_eq!(result.0, 201, "{result:?}");
    }
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("start", "submit", SHA1, 0))
            .0,
        201
    );
}
fn r10_verdict(e: &Env, id: &str, sha: &str, generation: u64, reject: bool) -> serde_json::Value {
    let mut event = r10_event(
        id,
        if reject { "reject" } else { "approve" },
        sha,
        generation,
    );
    let rid = format!("claim-{id}");
    let claim = r10_claim(&rid, "G1", generation, sha, 1, reject);
    let sent = e.post("gr-a", "/v0/agent/reports", &claim);
    assert_eq!(sent.0, 202, "{sent:?}");
    event["report_id"] = json!(rid);
    event["report_revision"] = json!(1);
    let result = e.post("assigner", REVIEW, &event);
    assert_eq!(result.0, 201, "{result:?}");
    result.1
}
fn r11_develop(e: &Env, generation: u64, sha: &str) {
    let prev = if generation == 0 {
        json!(null)
    } else {
        json!({"assignment_id":"D1","generation":generation-1})
    };
    let got = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({
        "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":generation,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":sha,
        "expected_current":prev,"branch_ref":"refs/heads/p07"}),
    );
    assert_eq!(got.0, 201, "{got:?}");
}
fn r11_evidence(e: &Env, sha: &str, tag: &str) {
    full_evidence(e, sha, tag);
    for (kind, body) in [
        (
            "ci_run",
            json!({"sha":sha,"source_ref":"fixture/check","conclusion":"success","pull_request":7}),
        ),
        (
            "merge",
            json!({"head_sha":sha,"merged_sha":MERGE,"source_ref":"pull/merge","pull_request":7}),
        ),
    ] {
        assert_eq!(evidence(e, &format!("{tag}-pr-{kind}"), kind, body).0, 201);
    }
}
fn r19_branch(e: &Env, id: &str, sha: &str) {
    let got = evidence(
        e,
        id,
        "branch_head",
        json!({"sha":sha,"ref":"refs/heads/p07","source_ref":id}),
    );
    assert_eq!(got.0, 201, "{got:?}");
}
fn r19_guard(e: &Env, n: u64, head: &str) -> (u16, serde_json::Value) {
    let prev = if n == 0 {
        json!(null)
    } else {
        json!({"assignment_id":"G1","generation":n-1})
    };
    assign(e, "guardrail", "G1", n, "01-01", head, prev)
}
fn r19_open(e: &Env) {
    let mut open = r10_event("open", "open", SHA1, 0);
    open["assignment_id"] = json!("D1");
    let got = e.post("assigner", REVIEW, &open);
    assert_eq!(got.0, 201, "{got:?}");
}
fn r18_plan(e: &Env, recorded: bool) {
    let mut s = spec("repo-a", 5, 4);
    s["tasks"][2]["prerequisites"] = json!([]);
    if recorded {
        s["tasks"][1]["prerequisites"][0]["required_state"] = json!("result_recorded");
    }
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    let reg = e.post_k("alice", "/v0/sprints?mode=executable", "r18-register", &s);
    assert_eq!(reg.0, 201, "{reg:?}");
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
    r11_develop(e, 0, SHA1);
}
fn r18_review(e: &Env, id: &str, sha: &str, state: &str, pr: bool) {
    let mut body =
        json!({"sha":sha,"reviewer":"peer","author":"dev","state":state,"source_ref":"fixture"});
    if pr {
        body["pull_request"] = json!(7);
    }
    let got = evidence(e, id, "review", body);
    assert_eq!(got.0, 201, "{got:?}");
}
fn r16_fourth(e: &Env, dependent: bool) -> String {
    review_four_rounds(e, dependent, 4)
}
fn review_four_rounds(e: &Env, dependent: bool, takeovers: u64) -> String {
    let digest = if dependent {
        let spec = ready_sprint(e, 4);
        for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
            assert_eq!(assign(e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
        }
        assert_eq!(
            e.post("assigner", REVIEW, &r10_event("first", "submit", SHA1, 0))
                .0,
            201
        );
        spec["digest"].as_str().unwrap().to_owned()
    } else {
        two_task_review(e, 4)
    };
    r17_open_fourth(e, digest, takeovers)
}
fn two_task_review(e: &Env, ceiling: u64) -> String {
    handoff_plan(e, ceiling, false)
}
fn handoff_plan(e: &Env, ceiling: u64, third_independent: bool) -> String {
    let mut s = spec("repo-a", 5, ceiling);
    s["tasks"][1]["prerequisites"] = json!([]);
    if third_independent {
        s["tasks"][2]["prerequisites"] = json!([]);
    }
    s["tasks"][1]["outputs"] =
        json!([{"artifact_id":"01-02-output","description":"required output","required":true}]);
    s["digest"] = json!(ieo_spec::spec_digest(&s));
    assert_eq!(
        e.post_k("alice", "/v0/sprints?mode=executable", "r13-register", &s)
            .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":s["digest"]})
        )
        .0,
        201
    );
    for (role, id) in [("development", "D1"), ("guardrail", "G1")] {
        assert_eq!(assign(e, role, id, 0, "01-01", SHA1, json!(null)).0, 201);
    }
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("start", "submit", SHA1, 0))
            .0,
        201
    );
    s["digest"].as_str().unwrap().into()
}
fn r17_open_fourth(e: &Env, digest: String, takeovers: u64) -> String {
    for (index, sha) in [SHA1, SHA2, SHA3, R16_LAST].into_iter().enumerate() {
        let n = index as u64;
        if n > 0 {
            r11_develop(e, n, sha);
            assert_eq!(
                assign(
                    e,
                    "guardrail",
                    "G1",
                    n,
                    "01-01",
                    sha,
                    json!({"assignment_id":"G1","generation":n-1})
                )
                .0,
                201
            );
            assert_eq!(
                e.post(
                    "assigner",
                    REVIEW,
                    &r10_event(&format!("submit-{n}"), "submit", sha, n)
                )
                .0,
                201
            );
        }
        if n < takeovers {
            let take = r16_checkpoint(e, &digest, n, sha, false);
            assert_eq!(take.0, 201, "{take:?}");
        }
        if n < 3 {
            assert_eq!(
                r10_verdict(e, &format!("no-{n}"), sha, n, true)["phase"],
                "Correction"
            );
            if n < takeovers {
                assert_eq!(r16_checkpoint(e, &digest, n, sha, true).0, 201);
            }
        }
    }
    digest
}
fn r16_checkpoint(e: &Env, digest: &str, n: u64, sha: &str, end: bool) -> (u16, serde_json::Value) {
    r17_checkpoint(e, digest, n, sha, end, 2 * n + 1)
}
fn r17_checkpoint(
    e: &Env,
    digest: &str,
    n: u64,
    sha: &str,
    end: bool,
    takeover: u64,
) -> (u16, serde_json::Value) {
    let seq = takeover + u64::from(end);
    let d = format!("D-t-r16-{n}");
    let raw = checkpoint(
        seq,
        n,
        digest,
        json!({"role":"guardrail","assignment_id":"G1",
        "phase":if end {"after_run"} else {"takeover"},"session_id":format!("r16-{n}"),
        "delivery_id":d,"target_sha":sha}),
    );
    if !end {
        ensure_delivery(e, raw.as_bytes());
        e.db().execute("INSERT INTO role_delivery_results(delivery_id,n,reasons,outcome) VALUES ($1,1,'[]','accepted')",&[&d]).unwrap();
    }
    e.post(
        "sup-gr-a",
        GUARD_CP,
        &json!({"seq":seq,"checkpoint_json":raw}),
    )
}
fn age_all_reviews(e: &Env) {
    e.db()
        .batch_execute(
            "ALTER TABLE review_transitions DISABLE TRIGGER review_transitions_append_only;
         UPDATE review_transitions SET recorded_at=clock_timestamp() - interval '61 minutes';
         ALTER TABLE review_transitions ENABLE TRIGGER review_transitions_append_only;",
        )
        .unwrap()
}
fn r16_queue(e: &Env, id: &str, generation: u64, sha: &str) -> (u16, serde_json::Value) {
    e.post(
        "gr-a",
        "/v0/agent/repro-requests",
        &json!({"request_id":id,"repo_id":"repo-a",
    "assignment_id":"G1","generation":generation,"target_sha":sha,"bundle_digest":"a".repeat(64),
    "command":["fixture"],"expected":"fixture"}),
    )
}
fn github_before_submit() -> Option<(
    Env,
    ieo_coord::github_write::Config,
    tempfile::TempDir,
    tiny_http::Server,
)> {
    base_config()?;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("fixture");
    std::fs::write(&file, "fixture").unwrap();
    let receiver = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let config = ieo_coord::github_write::Config::loopback(
        receiver.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","push_token_file":file,
        "merge_token_file":file,"required_checks":["fixture/check"]}}),
        dir.path().to_path_buf(),
    );
    let e = start_with_github(Some(config.clone())).unwrap();
    ready_sprint(&e, 4);
    r11_develop(&e, 0, SHA1);
    assert_eq!(
        assign(&e, "guardrail", "G1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    Some((e, config, dir, receiver))
}
fn count(e: &Env, query: &str) -> i64 {
    e.db().query_one(query, &[]).unwrap().get(0)
}

fn submit(e: &Env, n: u64, sha: &str) {
    let res = e.post(
        "assigner",
        REVIEW,
        &r10_event(&format!("start-{n}"), "submit", sha, n),
    );
    assert_eq!(res.0, 201, "{res:?}");
}

fn merge(e: &Env, key: &str, n: u64, sha: &str) -> (u16, Value) {
    e.post_k(
        "judge",
        "/v0/coordinator/github/merge",
        key,
        &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01","head_sha":sha,
        "pull_request":7,"assignment_id":"D1","generation":n}),
    )
}

// Explicitly count each GET and PUT. A denied merge must not even create
// an intent. The mock always returns the requested head for the GET.
fn remote(
    e: &Env,
    api: &tiny_http::Server,
    key: &str,
    n: u64,
    sha: &str,
    put: u16,
) -> (u16, usize) {
    let before = count(e, "SELECT count(*) FROM github_write_intents");
    let (result, calls) = std::thread::scope(|s| {
        let job = s.spawn(|| merge(e, key, n, sha));
        let mut calls = 0;
        while !job.is_finished() {
            let Some(r) = api
                .recv_timeout(std::time::Duration::from_millis(10))
                .unwrap()
            else {
                continue;
            };
            let (code, body) = match r.method() {
                tiny_http::Method::Get if calls == 0 && r.url().ends_with("/pulls/7") => (
                    200,
                    json!({"state":"open","number":7,"head":{"sha":sha,"ref":"p07","repo":{"full_name":"example/fixture"}},
                        "base":{"ref":"main","repo":{"full_name":"example/fixture"}}}),
                ),
                tiny_http::Method::Put if calls == 1 && r.url().ends_with("/pulls/7/merge") => {
                    (put, json!({"merged":put==200,"sha":MERGE}))
                }
                other => panic!("unexpected method {other:?}"),
            };
            r.respond(tiny_http::Response::from_string(body.to_string()).with_status_code(code))
                .unwrap();
            calls += 1;
        }
        (job.join().unwrap(), calls)
    });
    assert!(api.try_recv().unwrap().is_none());
    assert_eq!(
        count(e, "SELECT count(*) FROM github_write_intents") - before,
        i64::from(calls > 0)
    );
    if calls == 2 && put == 200 {
        assert_eq!(result.1["outcome"], "merged", "{result:?}");
    }
    (result.0, calls)
}

fn unbound(e: &Env) {
    ready_sprint(e, 4);
    assert_eq!(
        assign(e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    r19_open(e);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
}
fn turn(e: &Env) {
    r19_branch(e, "away", SHA2);
    r19_branch(e, "back", SHA1);
}
fn pre_submit(e: &Env) {
    unbound(e);
    let claim = r10_claim("early", "G1", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    turn(e);
    submit(e, 0, SHA1);
    let mut decision = r10_event("approve", "approve", SHA1, 0);
    decision["report_id"] = json!("early");
    decision["report_revision"] = json!(1);
    assert_eq!(
        e.post("assigner", REVIEW, &decision).1["approved_head"],
        SHA1
    );
    r11_evidence(e, SHA1, "early");
    r11_develop(e, 1, SHA1);
}

fn two_rounds(e: &Env, before_rejection: bool) {
    unbound(e);
    submit(e, 0, SHA1);
    if before_rejection {
        turn(e);
    }
    assert_eq!(r10_verdict(e, "no", SHA1, 0, true)["phase"], "Correction");
    if !before_rejection {
        turn(e);
    }
    assert_eq!(
        assign(
            e,
            "development",
            "D1",
            1,
            "01-01",
            SHA3,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(r19_guard(e, 1, SHA3).0, 201);
    submit(e, 1, SHA3);
    assert_eq!(r10_verdict(e, "yes", SHA3, 1, false)["phase"], "Approved");
    r11_evidence(e, SHA3, "final");
    r19_branch(e, "now", SHA3);
    r11_develop(e, 2, SHA3);
}

fn stopped(e: &Env, timeout: bool) {
    let digest = r16_fourth(e, false);
    assert_eq!(r16_checkpoint(e, &digest, 3, R16_LAST, true).0, 201);
    let result = if timeout {
        age_all_reviews(e);
        e.post(
            "assigner",
            REVIEW,
            &r10_event("stop", "timeout", R16_LAST, 3),
        )
        .1
    } else {
        r10_verdict(e, "stop", R16_LAST, 3, true)
    };
    assert_eq!(result["phase"], "Blocked", "{result:?}");
}

fn objection(e: &Env, hold: bool, simulate: bool) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    full_evidence(e, SHA1, "all");
    r18_review(e, "external", SHA1, "approved", false);
    let mut objection = r10_claim("vote", "G1", 0, SHA1, 3, !hold);
    if hold {
        objection["body"]["verdict"] = json!("needs_confirmation");
    }
    for n in [1, 3, 2] {
        let claim = if n == 3 && !simulate {
            objection.clone()
        } else {
            r10_claim("vote", "G1", 0, SHA1, n, false)
        };
        assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    }
    let decision = judge(e, "prior", "01-01");
    assert_eq!(decision.1["outcome"], "accepted", "{decision:?}");
    if simulate {
        // Model the old arrival-order verdict, which used revision 2.
        legacy_shape(
            e,
            "events",
            "UPDATE events SET report=$1 WHERE event_id='vote' AND event_revision=3",
            &[&objection],
        );
    }
}

fn correction(e: &Env) {
    r10_start(e, 4);
    assert_eq!(r16_queue(e, "waiting-a", 0, SHA1).0, 202);
    assert_eq!(r10_verdict(e, "no", SHA1, 0, true)["phase"], "Correction");
    r11_develop(e, 1, SHA2);
}

fn invalidate(e: &Env) {
    r10_start(e, 4);
    r11_develop(e, 1, SHA2);
    let got = e.post(
        "assigner",
        REVIEW,
        &r10_event("stop", "invalidate", SHA2, 0),
    );
    assert_eq!(got.1["phase"], "Blocked", "{got:?}");
}

// Test-only reconstruction of rows as saved by the single-checkout CI
// fixture. All real upgrade templates retain their original stored rows.
fn legacy_shape(e: &Env, table: &str, sql: &str, args: &[&(dyn postgres::types::ToSql + Sync)]) {
    let mut db = e.db();
    let mut tx = db.transaction().unwrap();
    tx.batch_execute(&format!("ALTER TABLE {table} DISABLE TRIGGER USER"))
        .unwrap();
    assert!(tx.execute(sql, args).unwrap() > 0);
    tx.batch_execute(&format!("ALTER TABLE {table} ENABLE TRIGGER USER"))
        .unwrap();
    tx.commit().unwrap();
}

#[test]
fn previous_release() {
    for tag in [
        "PRESUB",
        "OLDROUND",
        "ALLOWED",
        "REJECT",
        "HOLD",
        "FOURTH",
        "TIMEOUT",
        "CORRECTION",
        "INVALID",
        "CONFLICT",
    ] {
        let mut e = match tag {
            "CONFLICT" => {
                let (e, _cfg, _dir, api) = github_before_submit().unwrap();
                submit(&e, 0, SHA1);
                assert_eq!(r10_verdict(&e, "ok", SHA1, 0, false)["phase"], "Approved");
                r11_evidence(&e, SHA1, "ok");
                assert_eq!(remote(&e, &api, "conflict", 0, SHA1, 409), (409, 2));
                e
            }
            _ => {
                let e = start().unwrap();
                match tag {
                    "PRESUB" => pre_submit(&e),
                    "OLDROUND" | "ALLOWED" => two_rounds(&e, tag == "OLDROUND"),
                    "REJECT" | "HOLD" => objection(&e, tag == "HOLD", false),
                    "FOURTH" | "TIMEOUT" => stopped(&e, tag == "TIMEOUT"),
                    "CORRECTION" => correction(&e),
                    "INVALID" => invalidate(&e),
                    _ => unreachable!(),
                }
                e
            }
        };
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
```

</details>
