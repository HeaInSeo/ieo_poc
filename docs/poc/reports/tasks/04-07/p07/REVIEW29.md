# 04-07 · PR #140 제29차 반려 교정

2026-12-22 KST. [직전 교정](REVIEW28.md)과 원장을 포함한 `d33374dbf93f056c386e9238a57a5667e2ef4c04`의 제29차 독립 검토 결과는 P1 3건과 P2 5건으로 반려였다. 별도 인계 커밋 `8bdc2a121d84a94f6a49f8eb6994432d470ddecb`에 보존한 검토 원본 SHA-256은 `931ef8710127722579646baa8b86021554b559bcfe08eacc6d9ef0f0643c7d10`다. 승인된 교정 1회에 8건을 묶었다. 코드·계약·시험 커밋은 `337026a9f250613e75fdc2ad98983d9a6a7d261b`이다.

## 시험 결과

[같은 시험 소스](../../../../../../crates/ieo-coord/tests/review_lifecycle/r29.rs)를 교정 전후로 따로 빌드했다. 격리 PostgreSQL 17, 코디네이터 HTTP와 로컬 모의 GitHub에서 [교정 전](evidence/review29-before.txt) 8건 모두 반려 사유를 재현했다. [교정 후](evidence/review29-after.txt) 133건의 검토 흐름에 같은 8건을 포함했다.

| 항목 | 교정 전 | 교정 후 |
| --- | --- | --- |
| R29-1 · 제출 후 첫 브랜치 연결 전 이탈 | 전환 후 옛 승인 유효, 재현 202, 수용, 병합 200, 모의 HTTP 2건 | 새 DB와 이전 DB에서 최초 이탈 1건, 옛 승인 기여 0건, 재현·병합 409, 수용 불가, 병합 의도·원격 요청 0건이다. |
| R29-2 · 실제 검토자와 제안의 ID 분리 | 실제 검토자의 수락 후 미인수가 남아도 발급 201 | 두 ID 중 어느 쪽이든 수락 후 미인수·미확정·결과 누락이면 재기동 전후 409다. 미전송·명시적 미수락은 201, 재조회 200이다. |
| R29-3 · 수용 뒤 외부 변경 요청 | 철회 시 다른 저장소의 후속 배정 201 | 철회·새 승인만으로는 양쪽 저장소 모두 409다. 새 수용 판정 뒤 201과 재조회 200이다. 수용 전 해소, 무관한 이의와 결과 기록 조건을 구분했다. |
| R29-4 · 이전 버전의 교정 푸시 | 옛 보고가 현재 판정에 기여하고 재현 접수 202 | 직접 성공과 응답 유실 후 복구 모두 위반 0건, 옛 보고 기여 0건, 늦은 보고 보존, 새 재현 409, 기존 대기 건 실행 0건이다. |
| R29-5 · 폐기와 이의 도착 순서 | 폐기 뒤 이의로 발급 409 | 폐기 뒤 도착하면 201과 재조회 200이다. 유효한 이의가 먼저면 409를 유지한다. 도착 당시 상위 개정이 있던 하위 개정도 구분했다. |
| R29-6 · 다섯 번째 제안 뒤 실제 종료 | 종료 201, 인계 409 | 실제 인수와 일치하는 정상 종료 뒤 201, 재조회 200, 인계 총 1건이다. 오류·불일치·미인수는 409, 인계 0건이다. |
| R29-7 · 새 ID로 대체된 뒤 만료 | 추가 전송이 없어도 인계 409 | 원 검토의 종료와 대체의 만료를 연결했다. 미전송·명시적 미수락은 201, 재조회 200, 인계 1건이다. 수락 후 미인수·미확정·결과 누락은 409, 인계 0건이다. |
| R29-8 · 미확정 병합을 조회해 B에서 A로 복귀 | 관측 1건, A 발급 409 | 최초 이탈 B를 보존하고 최신 A까지 관측 2건이다. 재기동 여부와 무관하게 병합은 미확정, A 발급 201과 재조회 200, B 발급 409다. |

## 적용한 원칙

- 제출 시점부터 이탈의 효과를 판정한다. 관측할 브랜치는 검토자 발급부터 첫 연결까지의 명시적 브랜치와 이후 연결된 브랜치로 구분한다. 옛 교정 푸시의 순서를 복원할 때는 사전 PR 개시 없이 직접 제출해 반려된 경우의 유일한 확정 푸시만 인정한다.
- 외부 변경 요청과 수용 판정의 순서를 구분하기 위해 새 판정에 검토 증거 순번을 기록한다. 이전 판정은 기존 사건 기록과 대조한다. 보고가 도착했을 때 이미 효력이 끝난 검토자였는지도 원래 이탈 시점으로 판단한다.
- 종료 체크포인트가 없는 ID 교체 시에는 저장소 내 이전 검토자 ID별로 0세대부터 확인한다. 이력에 비례해 조회 비용이 늘 수 있다. 체크포인트가 있으면 실제 종료와 인수, 대체 전후의 미인수 범위를 대조한다. 병합 확인 때 현재 SHA가 요청과 같아도 관측을 남기며 원 요청을 별도로 대조한다.

## 재현과 증거

[회귀 색인](evidence/review29-regression.json)에 원본 로그·시험 실행 파일·소스 지문과 제외한 예행을 기록했다. 최초의 이전 버전 빌드 캐시를 갱신했고 요청 키 길이를 맞춘 다음 전후 대조 입력을 고정했다. 첫 격리 이미지의 Git 기본 파일과 종료 도구 누락으로 검토 흐름 3건과 체크포인트 2건이 실패했고 종료 시험이 대기했다. 해당 집단은 제외하고 도구를 읽기 전용으로 연결해 다시 시험했다. 계약 변경이 반영된 코디네이터 시험 86건도 다시 통과했다.

기준 main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7` 사본에 아래 소스를 `crates/ieo-coord/tests/legacy_seed.rs`로 추가했다. 이전 코디네이터와 시험용 상태 설정으로 만든 DB 52개를 `IEO_TEST_P07_LEGACY_〈모드〉`로 전달해 각 시험에서 복제했다. BASE는 `IEO_TEST_P07_LEGACY_TEMPLATE`에도 연결했다. 직전 43개에 BETWEEN, SPLITCAP, LATEVOTE, VALIDVOTE, NEWID, DISMISSED, NEWAPPROVAL, FIXLOST, FIXOK를 추가했다. CI 방식에서는 현재 코드와 모의 이전 행으로 대조했다. 두 방식의 단독 시험 및 전체 회귀에서 `P07 R29-`부터 줄 끝까지 추출하고 바이트순 정렬한 각 줄에 LF를 붙였다. 80개 관측의 SHA-256은 모두 `8f87317290ce8592f10d2e1331138f770fc4f861e69cace62256aaf12e3ee112`였다. R28의 66개 관측도 기존 지문과 일치했다.

통합 17개 대상 292건과 단위 14건이 통과했다. 별도 환경이 필요한 X-06 kind 2건은 제외했다. Rust 형식 검사, Clippy와 OpenAPI 검사도 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 실패와 통과를 각각 기록했다.

실제 GitHub 쓰기와 시험 역할 모델 전송은 0건이다. 시험 PR #4는 독립 승인 대기, T08 A2는 과거 실행·잔여량 미확정으로 재전송 보류다. 04-07 부분 검증이며 보고서·원장을 포함한 최종 SHA의 전체 독립 검토 1회가 남았다.

<details>
<summary>이전 DB 재현에 사용한 시험 소스</summary>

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
    for idx in 0..5 {
        let lost = idx == 1 || idx == 4;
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
        if idx >= 3 {
            assert_eq!(r19_guard(&e, 0, &a).0, 201);
            submit(&e, 0, &a);
            assert_eq!(r16_queue(&e, "waiting-a", 0, &a).0, 202);
            assert_eq!(r10_verdict(&e, "no", &a, 0, true)["phase"], "Correction");
        } else {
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
        }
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
        let mode = if idx >= 3 {
            if lost { "FIXLOST" } else { "FIXOK" }
        } else if idx == 2 {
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
fn r22_reissue(e: &Env, n: u64, other: bool) {
    let mut issue = json!({"repo_id":"repo-a","role":"development","assignment_id":"D1","generation":n,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
        "expected_current":{"assignment_id":"D1","generation":n-1}});
    if other {
        issue["branch_ref"] = json!("refs/heads/other");
    }
    let got = e.post("assigner", "/v0/coordinator/assignments", &issue);
    assert_eq!(got.0, 201, "{got:?}");
}
fn swap(e: &Env, change: bool) {
    unbound(e);
    submit(e, 0, SHA1);
    age_all_reviews(e);
    if change {
        turn(e);
    }
    let expired = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
    assert_eq!(expired.1["replacement_candidate"], true, "{expired:?}");
    let issue = assign(e, "guardrail", "G2", 0, "01-01", SHA1, json!(null));
    assert_eq!(issue.0, 201, "{issue:?}");
    let claim = r10_claim("claim-second", "G2", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut event = r10_event("second", "approve", SHA1, 0);
    event["assignment_id"] = json!("G2");
    event["report_id"] = json!("claim-second");
    event["report_revision"] = json!(1);
    let result = e.post("assigner", REVIEW, &event);
    assert_eq!(result.1["approved_head"], SHA1, "{result:?}");
    r11_evidence(e, SHA1, "replacement");
    r11_develop(e, 1, SHA1);
}

fn old_ref(e: &Env) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    let claim = r10_claim("claim-ok", "G1", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    r22_reissue(e, 1, true);
    turn(e);
    submit(e, 0, SHA1);
    let mut event = r10_event("yes", "approve", SHA1, 0);
    event["report_id"] = json!("claim-ok");
    event["report_revision"] = json!(1);
    assert_eq!(e.post("assigner", REVIEW, &event).1["approved_head"], SHA1);
    r11_evidence(e, SHA1, "all");
}

fn paired(e: &Env, mode: &str, api: Option<&tiny_http::Server>) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    assert_eq!(
        r10_verdict(e, "pass", SHA1, 0, false)["approved_head"],
        SHA1
    );
    r11_evidence(e, SHA1, "all");
    if mode == "PRECLOSE" {
        turn(e);
    }
    if let Some(api) = api {
        assert_eq!(remote(e, api, "prior-409", 0, SHA1, 409), (409, 2));
        r19_branch(e, "back", SHA1);
        assert_eq!(remote(e, api, "prior-return", 0, SHA1, 200), (200, 2));
    }
    let result = judge(e, "prior-accepted", "01-01");
    assert_eq!(result.1["outcome"], "accepted", "{result:?}");
    for (role, id, next) in [("development", "D1", "D3"), ("guardrail", "G1", "G3")] {
        let got = assign(
            e,
            role,
            next,
            0,
            "01-03",
            SHA3,
            json!({"assignment_id":id,"generation":0}),
        );
        assert_eq!(got.0, 201, "{got:?}");
    }
    if mode == "POSTCLOSE" {
        turn(e);
    }
}

fn stale(e: &Env, returned: bool) {
    ready_sprint(e, 4);
    r19_branch(e, "away", SHA2);
    if returned {
        r19_branch(e, "early-return", SHA1);
    }
    assert_eq!(
        assign(e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
        201
    );
    r19_open(e);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    submit(e, 0, SHA1);
    assert_eq!(r10_verdict(e, "ok", SHA1, 0, false)["approved_head"], SHA1);
    r11_develop(e, 1, SHA1);
    r11_evidence(e, SHA1, "all");
}

fn retired_stop(e: &Env) {
    let digest = two_task_review(e, 4);
    turn(e);
    r17_open_fourth(e, digest.clone(), 4);
    assert_eq!(r16_checkpoint(e, &digest, 3, R16_LAST, true).0, 201);
    assert_eq!(
        r10_verdict(e, "stop", R16_LAST, 3, true)["phase"],
        "Blocked"
    );
}
fn cap_change(e: &Env) {
    review_four_rounds(e, true, 0);
    r11_develop(e, 4, SHA1);
    let got = r19_guard(e, 4, SHA1);
    assert_eq!(got.0, 201, "{got:?}");
    let result = e.post(
        "assigner",
        REVIEW,
        &r10_event("cap-change", "head_changed", SHA1, 4),
    );
    assert_eq!(result.1["outcome"], "blocked", "{result:?}");
    assert_eq!(result.1["phase"], "Blocked");
}
#[test]
fn r27_cases() {
    for tag in [
        "SWAP",
        "SWAPOK",
        "OLDREF",
        "PRECLOSE",
        "POSTCLOSE",
        "POST409",
        "STALE",
        "STALERETURN",
        "RETIREDSTOP",
        "CAPCHANGE",
    ] {
        let mut e = match tag {
            "POST409" => {
                let (init, cfg, _dir, api) = github_before_submit().unwrap();
                drop(init);
                let e = start_with_github(Some(cfg)).unwrap();
                paired(&e, tag, Some(&api));
                e
            }
            _ => {
                let e = start().unwrap();
                match tag {
                    "SWAP" | "SWAPOK" => swap(&e, tag == "SWAP"),
                    "OLDREF" => old_ref(&e),
                    "PRECLOSE" | "POSTCLOSE" => paired(&e, tag, None),
                    "STALE" | "STALERETURN" => stale(&e, tag == "STALERETURN"),
                    "RETIREDSTOP" => retired_stop(&e),
                    "CAPCHANGE" => cap_change(&e),
                    _ => unreachable!(),
                }
                e
            }
        };
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
fn split_refs(e: &Env, when: &str) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    assert_eq!(
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("first", "G1", 0, SHA1, 1, false)
        )
        .0,
        202
    );
    if when == "before" {
        turn(e);
    }
    r22_reissue(e, 1, true);
    let mut open = r10_event("open", "open", SHA1, 1);
    open["assignment_id"] = json!("D1");
    let opened = e.post("assigner", REVIEW, &open);
    assert_eq!(opened.0, 201, "{opened:?}");
    if when == "after" {
        turn(e);
    }
}

fn pre_vote(e: &Env, objection: bool) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    for n in [1, 3, 2] {
        let report = r10_claim("history", "G1", 0, SHA1, n, n == 3 && objection);
        let got = e.post("gr-a", "/v0/agent/reports", &report);
        assert_eq!(got.0, 202, "{got:?}");
    }
    full_evidence(e, SHA1, "all");
}
fn move_dev(e: &Env) {
    r11_develop(e, 1, SHA2);
    r11_develop(e, 2, SHA1);
}
fn move_guard(e: &Env) {
    let x = assign(
        e,
        "guardrail",
        "G3",
        0,
        "01-03",
        SHA3,
        json!({"assignment_id":"G1","generation":0}),
    );
    assert_eq!(x.0, 201, "{x:?}");
}
fn end_timeout(e: &Env, early: bool) {
    unbound(e);
    submit(e, 0, SHA1);
    age_all_reviews(e);
    let expired = e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0));
    assert_eq!(expired.1["replacement_candidate"], true, "{expired:?}");
    let next = assign(e, "guardrail", "G2", 0, "01-01", SHA1, json!(null));
    assert_eq!(next.0, 201, "{next:?}");
    age_all_reviews(e);
    if early {
        turn(e);
    }
    let mut event = r10_event("last", "timeout", SHA1, 0);
    event["assignment_id"] = json!("G2");
    let stop = e.post("assigner", REVIEW, &event);
    assert_eq!(stop.1["phase"], "Blocked", "{stop:?}");
    if !early {
        turn(e);
    }
    r11_develop(e, 1, SHA1);
}
fn reversed_ids(e: &Env) {
    unbound(e);
    submit(e, 0, SHA1);
    r19_branch(e, "z-first", SHA2);
    r19_branch(e, "a-second", SHA3);
    r19_branch(e, "return", SHA1);
    r11_develop(e, 1, SHA1);
}
#[test]
fn r28_cases() {
    for tag in [
        "OPENWAIT",
        "RETMOVE",
        "RETSTAY",
        "HONEST",
        "BEFOREV",
        "AFTERV",
        "OPENOK",
        "CAPEND",
        "CAPRUN",
        "LASTTIMEOUT",
        "LASTAFTER",
        "REVERSE",
    ] {
        let mut e = start().unwrap();
        println!("seed {tag}");
        match tag {
            "OPENWAIT" => split_refs(&e, "before"),
            "OPENOK" => {
                split_refs(&e, "after");
                submit(&e, 0, SHA1);
                r10_verdict(&e, "approved", SHA1, 0, false);
            }
            "RETMOVE" | "RETSTAY" | "HONEST" | "BEFOREV" | "AFTERV" => {
                let ext = matches!(tag, "BEFOREV" | "AFTERV");
                pre_vote(&e, ext);
                if ext {
                    r18_review(&e, "outside", SHA1, "approved", false);
                }
                if !matches!(tag, "HONEST" | "AFTERV") {
                    move_dev(&e);
                }
                let v = judge(&e, "original", "01-01");
                assert_eq!(v.1["outcome"], "accepted", "{v:?}");
                if tag == "AFTERV" {
                    move_dev(&e);
                }
                if matches!(tag, "RETMOVE" | "HONEST") {
                    move_guard(&e);
                }
            }
            "CAPEND" | "CAPRUN" => {
                let digest = r16_fourth(&e, false);
                if tag == "CAPEND" {
                    assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
                }
                r11_develop(&e, 4, SHA1);
                let got = r19_guard(&e, 4, SHA1);
                assert_eq!(got.0, 201, "{got:?}");
                let x = e.post(
                    "assigner",
                    REVIEW,
                    &r10_event("proposal", "head_changed", SHA1, 4),
                );
                assert_eq!(x.1["outcome"], "blocked", "{x:?}");
            }
            "LASTTIMEOUT" | "LASTAFTER" => end_timeout(&e, tag == "LASTTIMEOUT"),
            "REVERSE" => reversed_ids(&e),
            _ => unreachable!(),
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
#[test]
fn r29_cases() {
    for mode in [
        "BETWEEN",
        "SPLITCAP",
        "LATEVOTE",
        "VALIDVOTE",
        "NEWID",
        "DISMISSED",
        "NEWAPPROVAL",
    ] {
        let mut e = start().unwrap();
        println!("seed {mode}");
        match mode {
            "BETWEEN" => {
                ready_sprint(&e, 4);
                r11_develop(&e, 0, SHA1);
                assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
                r22_reissue(&e, 1, false);
                let mut open = r10_event("open", "open", SHA1, 1);
                open["assignment_id"] = json!("D1");
                assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
                submit(&e, 0, SHA1);
                turn(&e);
                r10_verdict(&e, "ok", SHA1, 0, false);
                r22_reissue(&e, 2, true);
                r11_evidence(&e, SHA1, "all");
            }
            "SPLITCAP" => {
                let digest = two_task_review(&e, 5);
                r17_open_fourth(&e, digest, 0);
                r11_develop(&e, 4, SHA1);
                let got = assign(
                    &e,
                    "guardrail",
                    "G5",
                    0,
                    "01-01",
                    SHA1,
                    json!({"assignment_id":"G1","generation":3}),
                );
                assert_eq!(got.0, 201, "{got:?}");
                let mut event = r10_event("proposal", "head_changed", SHA1, 0);
                event["assignment_id"] = json!("G5");
                let got = e.post("assigner", REVIEW, &event);
                assert_eq!(got.1["outcome"], "blocked", "{got:?}");
            }
            "LATEVOTE" | "VALIDVOTE" => {
                r18_plan(&e, false);
                assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
                full_evidence(&e, SHA1, "all");
                r18_review(&e, "ext", SHA1, "approved", false);
                assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
                if mode == "LATEVOTE" {
                    move_dev(&e);
                }
                let got = e.post(
                    "gr-a",
                    "/v0/agent/reports",
                    &r10_claim("obj", "G1", 0, SHA1, 1, true),
                );
                assert_eq!(got.1["disposition"], "current", "{got:?}");
                if mode == "VALIDVOTE" {
                    move_dev(&e);
                }
            }
            "NEWID" => {
                let digest = two_task_review(&e, 4);
                for end in [false, true] {
                    assert_eq!(r16_checkpoint(&e, &digest, 0, SHA1, end).0, 201);
                }
                age_all_reviews(&e);
                assert_eq!(
                    e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0))
                        .1["replacement_candidate"],
                    true
                );
                let got = assign(&e, "guardrail", "G2", 0, "01-01", SHA1, json!(null));
                assert_eq!(got.0, 201, "{got:?}");
                age_all_reviews(&e);
                let mut event = r10_event("last", "timeout", SHA1, 0);
                event["assignment_id"] = json!("G2");
                let got = e.post("assigner", REVIEW, &event);
                assert_eq!(got.1["phase"], "Blocked", "{got:?}");
            }
            "DISMISSED" | "NEWAPPROVAL" => {
                r10_start(&e, 4);
                r10_verdict(&e, "ok", SHA1, 0, false);
                r11_evidence(&e, SHA1, "all");
                assert_eq!(judge(&e, "prior", "01-01").1["outcome"], "accepted");
                r18_review(&e, "objection", SHA1, "changes_requested", true);
                r18_review(
                    &e,
                    "update",
                    SHA1,
                    if mode == "DISMISSED" {
                        "dismissed"
                    } else {
                        "approved"
                    },
                    true,
                );
            }
            _ => unreachable!(),
        }
        println!("LEGACY_DB_{mode}={} READY", e.dbname);
        e.base = None;
    }
}
```

</details>
