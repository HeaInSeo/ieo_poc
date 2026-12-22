# 04-07 · PR #140 제24차 반려 교정

2026-12-22 KST. [직전 교정](REVIEW22.md)과 원장을 포함한 `0608754b9d9649a0f5ce4cb3371d3fce16082f77`에서 제23차 검토는 판정 전 중단됐다. 같은 SHA의 제24차 전체 독립 검토는 P1 6건과 P2 2건으로 반려됐다. 별도 인계 기록 `f166a595b65ef6174520f3f3c21a288f0f780b6a`의 원본 SHA-256은 `e5a51e24eed3bb7a3abeb88f2bdd397748cec1d1346faf3ffef79f942bd00fcb`다. 사용자가 승인한 교정 1회에 8건을 묶었다. 코드·계약·시험 커밋은 `ecc3bd6afc27906b82271eb96cff76ffaa9a9af3`이다.

## 같은 입력으로 확인한 판정

[고정 시험](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)의 `p07_r24_` 8건을 교정 전과 후 각각 빌드했다. 격리 PostgreSQL 17, 코디네이터 HTTP, 임시 Git 번들·bare 저장소와 루프백 모의 GitHub를 사용했다. [교정 전](evidence/review24-before.txt)에 8건이 모두 실패했다. [교정 후](evidence/review24-after.txt) 검토 수명 주기 99건에 8건이 포함된다.

| 항목 | 교정 전 | 교정 후 |
| --- | --- | --- |
| R24-1 승인 뒤 첫 브랜치 연결 | 연결 직후 이탈 0건, 옛 보고 유효 | B만 관측하거나 B→A로 돌아온 경우 모두 첫 연결 직후와 재기동 뒤 이탈 1건이다. 옛 보고 기여 없음, 병합 409, 의도와 원격 요청 0건이다. 검토 전 복귀와 같은 SHA 유지에서는 이탈 0건이다. |
| R24-2 배정만 바뀐 A→B→A | 전환 뒤 옛 승인 유지 | 이전 DB와 신규 DB에서 이탈 1건, 옛 보고 기여 없음, 병합 409, 의도와 원격 요청 0건이다. 같은 SHA 재발급은 원 승인을 보존한다. |
| R24-3 다른 작업이 먼저 push | 옛 SHA 검토자 발급 201 | 직접 성공과 응답 유실 뒤 대조 성공 모두 옛 SHA 발급 409다. 현재 B로 바꾸거나 새 관측으로 A 복귀를 확인한 뒤 발급과 제출 201이다. |
| R24-4 체크포인트 없는 대체 만료 | 수락 후 미인수인데 독립 작업에 새 배정 1건 | 수락 후 미인수의 최종 만료는 201이지만 후속 배정은 409다. 결과 누락·미확정은 만료부터 409다. 세 경우 모두 재기동 전후 신규 배정 0건이다. 미전송·미수락 확정은 201과 재조회 200, 신규 배정 1건이다. |
| R24-5 발급 후 첫 제출 전 이탈 | 전환 뒤 옛 제출 201 | 기존 DB와 신규 DB에서 옛 세대 폐기 1건, 보고 기여 없음, 제출·재현 409, 새 세대 제출 201이다. 늦게 브랜치를 지정한 경우도 확인했다. 발급 전에 끝난 복귀는 폐기 0건, 제출 201이다. |
| R24-6 이전 버전의 확정 push | 전환 뒤 옛 SHA 발급 201 | 직접·복구 영수증 모두 옛 SHA는 409, 확정된 SHA는 발급·제출 201이다. 서로 다른 성공의 순서를 모르는 경우 새 ref 관측 전 409, 관측 뒤 201이다. |
| R24-7 첫 PR 이전의 공유 push | 다른 명시적 브랜치에서 시작한 새 세대까지 409 | 다른 브랜치 첫 제출과 재기동 후 후속 교정본 제출 모두 201이다. 이전 ref를 유지하거나 생략한 경우에는 복귀 확인 전 409, 확인 뒤 201이다. |
| R24-8 뒤늦은 하위 리비전 | 승인 3을 사용한 뒤 반려 2가 도착하면 후속 배정 409 | 같은 사건의 반려 또는 확인 보류 2가 3 뒤에 도착하면 배정 201과 재조회 200이다. 2가 실제로 유효했다면 이후 3이 도착해도 재판정 전까지 409가 유지되고 새 수용 뒤 201이다. |

## 관측 순서와 재기동

- 새 검토의 시작과 검토자 발급 시점에 이력과 브랜치 증거의 순번을 기록한다. 처음 ref를 연결할 때와 DB 전환 때 같은 SQL로 제출된 검토의 이탈과 미제출 세대의 폐기를 복원한다. 이미 확정된 응답은 수정하지 않는다. 순번이 없는 이전 검토는 기존 저장 시각을 사용하므로 동시 요청이 잠금을 기다린 순서까지 확정하지는 못한다.
- 직접 쓰기와 결과 대조가 확인한 원격 SHA를 저장소와 ref에 연결한다. 해당 시점 이전의 ref 증거가 뒤늦게 복귀를 입증하지 않도록 관측 직전의 증거 순번도 기록한다. 순서를 확인할 수 없는 과거 성공 기록은 새 관측이 있어야 해제한다.
- 빈 역할 슬롯은 마지막 발급 ID의 0세대부터 전송 결과를 대조한다. 선행 판정은 같은 배정·세대·SHA·사건의 상위 리비전이 이의 제기 시점에 이미 있었는지 확인한다.

## 회귀 시험과 재현

[회귀 색인](evidence/review24-regression.json)에 소스, 실행 파일, 교정 전후 로그, 기존 DB 생성기와 추가 대조의 SHA-256을 기록했다. 최초 집중 시험도 교정 전 8건 실패, 교정 후 8건 통과였다. 첫 제출 전 뒤늦은 ref 연결과 새 PR에 대한 후속 교정 대조를 보강한 뒤 최종 시험 소스로 전후 대조를 반복했다. 최초 실행의 지문은 별도로 보존했다.

기준 main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7`의 격리 사본에 아래 소스를 `crates/ieo-coord/tests/legacy_seed.rs`로 추가했다. 로컬 PostgreSQL에서 생성한 10개 DB 이름을 각각 `IEO_TEST_P07_LEGACY_〈모드〉`로 전달했고 BASE는 기존 `IEO_TEST_P07_LEGACY_TEMPLATE`에도 연결했다. 각 시험은 전용 DB 사본에서 전환했다. ASSIGNED는 배정만 변경, PREISSUED와 BEFOREISSUE는 발급 전후 이탈, PUSH와 RECOVERED는 로컬 Git의 직접 성공과 응답 유실 후 복구다. 모드 AMBIGUOUS는 합성 영수증으로 구성했다. CI와 같이 이전 사본이 없는 조건에서도 8건을 별도로 실행해 판정을 비교했다. 두 로그에서 `P07 R24-`로 시작하는 관측 내용만 줄 끝까지 추출해 정렬하고 줄마다 LF를 붙였다. 상태·응답·건수 44개가 전부 일치했다. 정렬한 관측의 SHA-256은 `302ec6e65093b761541cb4375a84578cb5b5f6fc6a6207487882a2649169846c`이다. 44개는 시험 8건의 세부 관측이다. 이전 DB와 신규 DB의 같은 사건 대조에는 배정 이탈과 미제출 세대의 이탈을 포함한다.

통합 17개 대상 258건, 단위 14건 통과. X-06 전용 kind 2건은 제외했다. Rust 형식·Clippy·OpenAPI 검사도 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 실패와 통과를 모두 보존했다.

시험 역할의 모델 전송·실제 GitHub 쓰기는 0건이다. 04-07 부분 검증으로, 시험 PR #4의 실제 독립 승인과 T08 A2의 실행 여부·잔여량 확인은 별개다. 독립 검토는 보고서와 원장을 포함해 고정한 최종 SHA에 1회 요청한다.

<details>
<summary>이전 DB 준비용 Rust 시험</summary>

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
    for lost in [false, true] {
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
        let _c = commit("second");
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
        let mode = if lost { "RECOVERED" } else { "PUSH" };
        println!("LEGACY_DB_{mode}={} READY", e.dbname);
        e.base = None;
    }
}
```

</details>
