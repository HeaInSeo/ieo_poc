# 04-07 · PR #140 제31차 반려 교정

2026-12-23 KST. [직전 교정](REVIEW30.md)을 포함한 `753ce996bc5036648c318acf37e5384a555dae9c`의 독립 검토에서 P1 3건과 P2 6건이 지적됐다. 별도 인계 커밋 `b72849f153d33d513ee62193f13f249bf2ea3d19`에 보존한 원본의 SHA-256은 `4b80e3f6c9ebd7ddd00d2394f36b0fdc50e3a6564bbc017ac42df5a5d992cde8`다. 사용자 승인에 따라 아홉 항목을 한 번에 교정했다. 코드·계약·시험 커밋은 `eb57757f75bc4cf4441d542cf69c9195f3d709f5`이다.

## 교정 전후 대조

[시험 소스](../../../../../../crates/ieo-coord/tests/review_lifecycle/r31.rs)와 [공유 브랜치 시험](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)을 고정하고 교정 전후 각각 빌드했다. 격리 PostgreSQL 17과 코디네이터 HTTP, 로컬 모의 GitHub 및 일회용 Git 저장소를 사용했다. [교정 전](evidence/review31-before.txt)에는 9건 모두 실패했다. [교정 후 검토 흐름](evidence/review31-after.txt)에서는 이 9건을 포함한 149건이 통과했다.

| 항목 | 교정 전 | 교정 후 |
| --- | --- | --- |
| R31-1 · 대체 검토 만료 후 재배정 | 기존 응답 조회 200, 새 판정 500 | 두 번 기동해 재조회 200과 새 판정 201을 확인했다. 기존 네 회차와 대체 1건, 위반과 실제 소유자를 유지한다. 예전 규칙으로 기록한 재배정은 이력 복원에만 적용한다. |
| R31-2 · 잠금 대기 중 발급 | 이탈 뒤 옛 보고가 기여하고 제출 201, 재현 접수 202 | 이전 버전에서 관측을 잠금 대기시켰다. 발급 후 기록된 이탈은 실제 기록 순번으로 복원해 옛 보고 기여 0건, 제출·재현 409다. 발급 전에만 관측하면 유효하다. |
| R31-3 · 푸시 복구 중 같은 SHA 재관측 | 발급 전후의 같은 값이 합쳐져 옛 보고가 기여하고 제출 201, 재현 202 | 로컬 Git 푸시 후 DB 응답 기록을 실패시켰다. 미확정 요청의 복구 중 발급 전 한 번만 관측하면 제출 201이다. 발급 뒤 재관측하면 재기동 전후 옛 보고 기여 0건, 제출과 재현 409다. 폐기 1건, 새 세대 제출 201, 푸시 영수증 1건이다. |
| R31-4 · 양쪽 인계 후 복귀 | 복귀 직후 브랜치 변경을 옛 검토에 반영해 후속 배정 409 | 최초 양쪽 인계로 관측을 끝낸다. 개발자의 복귀 후 유지와 재인계를 새 DB와 이전 DB에서 확인했다. 추가 이탈과 위반 0건, 배정 201과 재조회 200이다. |
| R31-5 · 첫 연결 전 다른 브랜치 | 반려 뒤 옛 브랜치를 관측하면 정상 교정 발급 409 | 브랜치 수집과 공유 푸시 모두 새로 연결한 교정 브랜치가 일치하면 발급·제출 201, 재조회 200이다. 실제 불일치 시 발급 409다. |
| R31-6 · 최초 연결과 후보 변경 | 뒤늦은 이의로 다른 저장소의 후속 배정 409 | 기존 폐기 기록을 유지하고 실제 이탈 시점을 대조한다. 이탈 뒤 이의는 같은 저장소와 다른 저장소 모두 201과 재조회 200이다. 이의가 먼저면 409다. 폐기 1건이다. |
| R31-7 · 마지막 제출 전 이탈 | 최종 반려 뒤에도 보고가 현재 판정에 기여 | 이전 DB 전환과 마지막 반려 뒤 최초 연결에서 그 세대만 폐기한다. 옛 보고 기여와 추가 위반은 0건이다. 늦은 보고 보존, 네 번의 제출, 종료 결정과 발송 대기열, 인계 가능 여부를 확인했다. |
| R31-8 · 검토자 인계 후 외부 이의 | 해소 후 새 독립 승인이 있어도 미수용 | 인계 후 해당 PR·SHA의 변경 요청을 해소해도 철회만으로는 미수용이다. 새 외부 독립 승인도 재판정 전에는 선행 배정 409다. 재판정에서 수용하면 후속 배정 201과 재조회 200이다. 다른 작업의 소유권을 유지하고 옛 검토자에게 보고나 병합 권한을 돌려주지 않는다. |
| R31-9 · 최종 이탈 후 늦은 판정 | 늦은 보고를 보존했으나 판정 전이 409 | 마지막 검토 중 이탈과 첫 검토에도 이탈이 있던 경우 모두 시도 참조를 담아 늦은 판정을 201로 보존한다. 재기동 뒤 같은 응답 200, 잘못된 개정 409다. 승인 효력은 없고 종료 결정과 인계는 유지된다. |

## 재현과 증거

[회귀 색인](evidence/review31-regression.json)에 원본 로그와 소스·실행 파일의 지문을 기록했다. 첫 교정 예행에서는 두 환경 모두 8/9였다. 인계 이력에 배열로 기록된 이전 배정 ID·세대를 객체로 조회해 R31-8이 남았다. 조회를 고치고 마지막 반려 뒤 처음 브랜치를 연결하는 대조군도 추가했다. 변경된 시험으로 두 환경 모두 교정 전 9건 실패, 교정 후 9건 통과를 확인했다.

새 전환 사례의 최초 준비 시험에서 이전 회차의 단독 준비용 임시 로그 `out/seed-legacy-seed.txt`가 덮어써졌다. 이후 출력 경로를 분리했다. 이전 회귀 색인에 연결된 출력 로그 28개의 지문은 모두 일치했다. 이번 회차는 별도 디렉터리에서 생성한 이전 DB와 전후 로그만 판정 근거로 사용했다.

기준 main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7` 사본에 아래 소스를 `crates/ieo-coord/tests/legacy_seed.rs`로 추가했다. 이전 코디네이터에서 생성한 DB 65개를 `IEO_TEST_P07_LEGACY_〈모드〉`로 전달해 각 시험에서 복제했다. BASE는 `IEO_TEST_P07_LEGACY_TEMPLATE`에도 연결했다. 직전 59개에 REISSUE, WAITOUT, WAITIN, PREFINAL, OUTBACK, OUTAWAY를 추가했다. CI 방식에서는 현재 코드와 모의 이전 행으로 대조했다.

단독 시험 두 환경과 전체 회귀에서 `P07 R31-`부터 각 줄 끝까지 추출해 바이트순으로 정렬하고 줄마다 LF를 붙였다. 47개 관측의 SHA-256은 모두 `15c27410c68fb1bc944033e3cf885ab4714e5f717e2628f75e9601bcbcf537a7`이다. R30의 52개, R29의 80개, R28의 66개 관측도 기존 지문과 일치했다.

통합 17개 대상 308건과 단위 14건이 통과했다. 별도 환경이 필요한 X-06 kind 2건은 제외했다. Rust 형식 검사, Clippy와 OpenAPI 검사도 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 실패와 통과를 각각 기록했다.

실제 GitHub 쓰기와 시험 역할 모델 전송은 0건이다. 시험 PR #4는 독립 승인 대기, T08 A2는 과거 실행·잔여량 미확정으로 재전송 보류다. 04-07 부분 검증이며 보고서와 원장을 포함한 최종 SHA의 전체 독립 검토 1회가 남았다.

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
    for idx in 0..7 {
        let lost = matches!(idx, 1 | 4 | 6);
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
            if idx >= 5 {
                replacement_reject(&e, &a);
            } else {
                assert_eq!(r16_queue(&e, "waiting-a", 0, &a).0, 202);
                assert_eq!(r10_verdict(&e, "no", &a, 0, true)["phase"], "Correction");
            }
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
        let mode = if idx >= 5 {
            if lost { "SWAPLOST" } else { "SWAPFIX" }
        } else if idx >= 3 {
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

fn replacement_reject(e: &Env, a: &str) {
    // Keep the original ordering in the timeout fixture. In the old
    // schema the developer at submission is located by issued_at.
    for (table, sql) in [
        (
            "assignments",
            "UPDATE assignments SET issued_at=issued_at-interval '61 minutes'",
        ),
        ("history", "UPDATE history SET at=at-interval '61 minutes'"),
    ] {
        legacy_shape(e, table, sql, &[]);
    }
    age_all_reviews(e);
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("expire", "timeout", a, 0))
            .1["replacement_candidate"],
        true
    );
    let issue = assign(e, "guardrail", "G2", 0, "01-01", a, json!(null));
    assert_eq!(issue.0, 201, "{issue:?}");
    let queued = e.post(
        "gr-a",
        "/v0/agent/repro-requests",
        &json!({"request_id":"waiting-swap","repo_id":"repo-a",
    "assignment_id":"G2","generation":0,"target_sha":a,"bundle_digest":"a".repeat(64),
    "command":["fixture"],"expected":"fixture"}),
    );
    assert_eq!(queued.0, 202, "{queued:?}");
    let claim = r10_claim("claim-swap", "G2", 0, a, 1, true);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut evt = r10_event("reject-swap", "reject", a, 0);
    evt["assignment_id"] = json!("G2");
    evt["report_id"] = json!("claim-swap");
    evt["report_revision"] = json!(1);
    let result = e.post("assigner", REVIEW, &evt);
    assert_eq!(result.1["phase"], "Correction", "{result:?}");
}
#[test]
fn r30_cases() {
    for tag in ["FIRSTFAIL", "FINALFAIL", "BOTHFAIL", "BACK", "RELEASE"] {
        let mut e = start().unwrap();
        if matches!(tag, "BACK" | "RELEASE") {
            paired(&e, "POSTCLOSE", None);
            let got=e.post("assigner","/v0/coordinator/assignments",&json!({"repo_id":"repo-a","role":"development","assignment_id":"D4","generation":0,"task_id":"01-01","target_sha":SHA1,"expected_current":{"assignment_id":"D3","generation":0},"branch_ref":"refs/heads/p07","sprint_id":"POC-01","sprint_revision":5}));
            assert_eq!(got.0, 201, "{got:?}");
            if tag == "RELEASE" {
                assert_eq!(
                    assign(
                        &e,
                        "development",
                        "D5",
                        0,
                        "01-03",
                        SHA3,
                        json!({"assignment_id":"D4","generation":0})
                    )
                    .0,
                    201
                );
            }
        } else {
            let digest = two_task_review(&e, 4);
            if tag != "FINALFAIL" {
                turn(&e);
            }
            let digest = r17_open_fourth(&e, digest, 4);
            if tag != "FIRSTFAIL" {
                r19_branch(&e, "final-away", SHA2);
                r19_branch(&e, "final-back", R16_LAST);
            }
            assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
            let got = r10_verdict(&e, "blocked", R16_LAST, 3, true);
            assert_eq!(got["phase"], "Blocked", "{got:?}");
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
fn pre_final(e: &Env, digest: String, takeovers: u64) -> String {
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
            if n == 3 {
                r19_branch(e, "last-out", SHA2);
                r19_branch(e, "last-back", sha);
            }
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
fn issued_and_report(e: &Env) {
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    let sent = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("approved", "G1", 0, SHA1, 1, false),
    );
    assert_eq!(sent.1["disposition"], "current", "{sent:?}");
}
fn prior_reassign(e: &Env) {
    r10_start(e, 4);
    assert_eq!(
        assign(
            e,
            "development",
            "D1",
            1,
            "01-01",
            SHA2,
            json!({"assignment_id":"D1","generation":0})
        )
        .0,
        201
    );
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
    let out = e.post(
        "assigner",
        REVIEW,
        &r10_event("second", "head_changed", SHA2, 1),
    );
    assert_eq!(out.0, 201, "{out:?}");
    age_all_reviews(e);
    let t = e.post(
        "assigner",
        REVIEW,
        &r10_event("expired", "timeout", SHA2, 1),
    );
    assert_eq!(t.1["replacement_candidate"], true, "{t:?}");
    let g2 = assign(e, "guardrail", "G2", 0, "01-01", SHA2, json!(null));
    assert_eq!(g2.0, 201, "{g2:?}");
    age_all_reviews(e);
    let mut timeout = r10_event("terminal", "timeout", SHA2, 0);
    timeout["assignment_id"] = json!("G2");
    let result = e.post("assigner", REVIEW, &timeout);
    assert_eq!(result.1["phase"], "Blocked", "{result:?}");
    assert_eq!(
        assign(
            e,
            "development",
            "D1",
            2,
            "01-01",
            SHA3,
            json!({"assignment_id":"D1","generation":1})
        )
        .0,
        201
    );
    let g3 = assign(e, "guardrail", "G3", 0, "01-01", SHA3, json!(null));
    assert_eq!(g3.0, 201, "{g3:?}");
    let mut evt = r10_event("fourth", "reassign", SHA3, 0);
    evt["assignment_id"] = json!("G3");
    let result = e.post("assigner", REVIEW, &evt);
    assert_eq!(result.1["phase"], "Pending", "{result:?}");
}
#[test]
fn r31_cases() {
    for tag in [
        "REISSUE", "WAITOUT", "WAITIN", "PREFINAL", "OUTBACK", "OUTAWAY",
    ] {
        let mut e = start().unwrap();
        match tag {
            "REISSUE" => prior_reassign(&e),
            "PREFINAL" => {
                let digest = two_task_review(&e, 4);
                let digest = pre_final(&e, digest, 4);
                assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
                assert_eq!(
                    r10_verdict(&e, "blocked", R16_LAST, 3, true)["phase"],
                    "Blocked"
                );
            }
            "OUTBACK" | "OUTAWAY" => {
                paired(&e, "quiet", None);
                let got=e.post("assigner","/v0/coordinator/assignments",&json!({"repo_id":"repo-a","role":"development","assignment_id":"D4","generation":0,"task_id":"01-01","target_sha":SHA1,"expected_current":{"assignment_id":"D3","generation":0},"branch_ref":"refs/heads/p07","sprint_id":"POC-01","sprint_revision":5}));
                assert_eq!(got.0, 201, "{got:?}");
                turn(&e);
                if tag == "OUTAWAY" {
                    assert_eq!(
                        assign(
                            &e,
                            "development",
                            "D5",
                            0,
                            "01-03",
                            SHA3,
                            json!({"assignment_id":"D4","generation":0})
                        )
                        .0,
                        201
                    );
                }
            }
            _ => {
                ready_sprint(&e, 4);
                r11_develop(&e, 0, SHA1);
                if tag == "WAITIN" {
                    let mut barrier = e.db();
                    barrier.batch_execute("BEGIN; SELECT pg_advisory_xact_lock(hashtextextended('delivery-evidence:repo-a',0))").unwrap();
                    std::thread::scope(|s| {
                        let job = s.spawn(|| r19_branch(&e, "late-observation", SHA2));
                        let started = std::time::Instant::now();
                        while !barrier.query_one("SELECT EXISTS(SELECT FROM pg_locks WHERE NOT granted AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",&[]).unwrap().get::<_,bool>(0){
 assert!(!job.is_finished()&&started.elapsed().as_secs()<6);
 std::thread::sleep(std::time::Duration::from_millis(5));
 }
                        issued_and_report(&e);
                        barrier.batch_execute("COMMIT").unwrap();
                        job.join().unwrap();
                    });
                    r19_branch(&e, "back", SHA1);
                } else {
                    r19_branch(&e, "late-observation", SHA2);
                    r19_branch(&e, "back", SHA1);
                    issued_and_report(&e);
                }
            }
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
```

</details>
