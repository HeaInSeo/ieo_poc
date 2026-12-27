# 04-07 · PR #140 제56차 반려 후 두 수용 판정의 이관과 인계 복원

2026-12-25 KST. [제56차 후보](REVIEW56.md) `1c68f740e8399b2482d45ef77a15fb7311a70619`의 독립 판정은 REQUEST_CHANGES였다. 원본 SHA-256은 `b30bcb675b97ac3f3cdae740ea3c572c6a1ee3329ef735c20aa9412cf931fa9a`이고 인계 커밋은 `fd302f462a83987d89fa3b66a3886e00516b9bd4`이다. [교정 전 대조표](R57-MATRIX.md)를 고정하고 R56-1에 한해 교정했다. 제46차 이후 교정 3/3과 R48·R49·R50·R51·R52·R53·R54·R55의 추가 교정 각 1/1, 검토 4/4 및 R50·R51·R52·R53·R54·R55의 추가 검토 각 1/1을 보존한다. 이번 지적의 추가 교정은 1/1 사용했다. 이 기록 동결 시점에 제57차 독립 검토 1회는 미사용이다.

구현 커밋은 `f0f2b023c3de95043326e2080372edbc06f4f7ab`이다. [교정 전](evidence/review57-before.txt) 두 실패와 한 대조 통과, [교정 후](evidence/review57-after.txt) 세 통과는 동일한 [HTTP 시험](../../../../../../crates/ieo-coord/tests/review_lifecycle/r57.rs)을 썼다. [회귀 색인](evidence/review57-regression.json)에 소스, 시험 실행 파일과 원본 로그의 지문을 남겼다.

## 두 판정의 원래 PR과 인계 시점

구버전에서 개발자 D1과 검토자 G1을 배정하고 외부 PR 7의 독립 승인과 병합으로 J1을 수용했다. G1에서 독립 작업의 G3으로 인계한 뒤 G4가 원래 작업으로 복귀했다. 같은 SHA의 PR 8을 처음 제출하고 G4의 승인, X의 독립 승인, Q의 이의와 철회 뒤 J2를 수용했다. 구버전의 J2에는 필수 검사 설정을 나타내는 `pr_checks`가 없다. 교정 전에는 이 값을 항상 false로 읽어 PR 7을 PR 8의 수용 이력으로 처리했다.

코디네이터는 서비스 시작 시 요청 처리와 동일한 저장소별 필수 검사 설정을 읽는다. 이전 수용의 병합·승인 입력이 현재 제출과 다른 PR을 가리키며 구버전 판정에 설정이 없는 경우에 해당 저장소와 판정 ID를 기준으로 설정 여부를 한 번 기록한다. 이 기록은 갱신하거나 삭제할 수 없다. 이관 대상에 설정 파일 경로나 자격을 넣지 않는다. 단독 이관과 재현 작업자는 이 정보가 필요한 작업의 관측 복원을 서비스 시작까지 미룬다. 서비스는 설정 연결과 이탈 복원을 한 트랜잭션에서 끝내고 요청을 받는다. 구버전에는 원래 설정 이력이 없으므로 최초 서비스 시작 시 해당 저장소에 적용한 설정이 기준이다.

| 필수 검사 설정과 이관 시점 | 교정 전 인계·종속 배정 | 교정 후 인계·종속 배정 | 재기동 후 같은 두 요청 |
| --- | --- | --- | --- |
| 신규 DB | 201·201 | 201·201 | 200·200 |
| J1만 구버전 | 201·201 | 201·201 | 200·200 |
| J1과 J2 모두 구버전 | 409·409 | 201·201 | 200·200 |
| G6까지 구버전에서 인계 | 200·409 | 200·201 | 200·200 |

교정 후 위 네 경우 모두 새 판정 없이 G6과 D2가 각각 한 건이었다. 판정 두 건과 각 이력 행의 전체 내용을 이관 전과 대조했다. 양쪽 인계 뒤 다른 작업에서 같은 브랜치를 쓴 경우 서비스 직접 시작과 단독 이관 후 시작을 각각 비교했다. 교정 전 두 경우 모두 이탈 1건과 위반 1건이 복원됐다. 교정 후 두 값이 모두 0건이었고, 재기동 후에도 0건이었다. 한쪽만 인계된 동안 브랜치가 바뀌면 이탈 1건과 위반 1건이 남고 종속 배정은 409로 거절됐다.

같은 PR 7로 복귀한 경우와 검사 미설정으로 SHA 범위를 적용하는 PR 7·8에서는 옛 X 승인이 J2에 남아 있어도 인계와 종속 발급을 거절했다. 이의 이후 새 독립 승인만 추가해도 409였다. J3 수용 후 각각 201, 재기동 뒤 200이었고 발급은 한 건씩이었다.

## 검증 범위와 보존

PostgreSQL 17과 로컬 HTTP, 모의 GitHub를 사용했다. 기준 main `57fa7cb`에서 아래 소스로 이전 DB 158개를 만들었다. 기존 154개에 BOTH7, BOTH8, HALF8, DONE8을 추가했다. 각 DB를 `IEO_TEST_P07_LEGACY_〈모드〉`로 연결하고 BASE는 `IEO_TEST_P07_LEGACY_TEMPLATE`에도 지정했다. 이관 시험에서는 main의 API로 만든 DB를 복제했다. 단일 체크아웃 시험은 별도 DB에서 구버전 이력 형태를 합성했다. 이때 같은 PR의 옛 J2를 만들기 위해 J1 이력의 작업명을 일시 변경하고 J2 직후 복원했다. 재기동 도우미는 교정 후 실제 서비스와 같은 설정을 이관 함수에 넘긴다.

두 집중 시험 환경과 전체 회귀에서 `P07 R57-`부터 줄 끝까지 추출해 바이트순으로 정렬하고 각각 LF를 붙였다. 26개 관측의 SHA-256은 `6778442d7468f5c0ff8786b7066f0e6c6d041664353d6284799879f58dd105f8`로 일치했다. 기존 1,044개 관측의 회차별 지문도 같았다. 교정 후 수명 주기 로그 뒤에 R21-4·R53-3·R54-2·R56-2 전송 관측을 붙였다. 저장소 사본은 앞뒤 빈 줄과 줄 끝 공백을 정리하고 마지막 LF를 붙였다. 원본과 실행 파일은 `/tmp/ieo-0407-r57.sxPHruIy/archive`에 보존했다.

추가로 동결된 구현의 임시 사본에서 다른 저장소에만 필수 검사를 설정하거나 양쪽에 설정한 경우를 대조했다. 전자에서 409·409, 후자에서 201·201이었다. 설정을 바꿔 재기동한 뒤에도 최초 복원 기록이 한 건이었고 원래 설정으로 돌아와 인계와 종속 배정을 확인했다. 이 대조의 추가 소스와 실행 파일, 로그는 관측 보관본에 따로 보관했다. 첫 자료 준비에서 임시 확인 스크립트의 읽기 권한 문제로 DB 생성 전 종료되어 해당 임시 스크립트의 권한을 조정하고 네 사례 생성을 확인했다.

통합 390건과 단위 14건을 통과했다. 별도 설정 대조 한 건은 이 합계에서 뺐고 별도 kind 환경 X-06 두 건은 제외했다. Rust 형식, ieo-coord Clippy와 OpenAPI 검사를 통과했다. [결과 색인](../../../../progress/RESULTS.md)에서 교정 전후를 구분한다. 이번 검증은 04-07의 일부다. 시험 역할 모델 전송과 원격 쓰기는 0건이다. 동일 SHA 독립 승인 뒤에만 제출한다. 시험 PR #4 외부 검토 대기와 T08 A2의 HOLD=NO_RETRY를 유지한다.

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
    for idx in 0..31 {
        let handoff = idx >= 22;
        let lost = matches!(idx, 1 | 4 | 6 | 10 | 13 | 15 | 17 | 19 | 21);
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

        if handoff {
            r18_register(&e, false);
        } else {
            ready_sprint(&e, 4);
        }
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
        if (9..14).contains(&idx) || (18..22).contains(&idx) {
            let mut open = r10_event("opened", "open", &a, 0);
            open["assignment_id"] = json!("D1");
            assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
        }
        if idx >= 3 && !handoff {
            assert_eq!(r19_guard(&e, 0, &a).0, 201);
            if idx >= 20 {
                race(&e, || submit(&e, 0, &a), || r11_develop(&e, 1, &b), None);
            } else {
                submit(&e, 0, &a);
            }
            if idx >= 16 {
                // B is issued while A is still pending. Neither the
                // developer nor the guard is replaced during correction.
                fixture_git(
                    &repo,
                    &[
                        "push",
                        remote.to_str().unwrap(),
                        &format!("{b}:refs/heads/p07"),
                    ],
                );
                if idx < 20 {
                    r11_develop(&e, 1, &b);
                }
                assert_eq!(r19_guard(&e, 1, &b).0, 201);
                let changed = e.post(
                    "assigner",
                    REVIEW,
                    &r10_event("changed-b", "head_changed", &b, 1),
                );
                assert_eq!(changed.1["phase"], "Pending", "{changed:?}");
            } else if idx >= 14 {
                assert_eq!(
                    r10_verdict(&e, "reject-a", &a, 0, true)["phase"],
                    "Correction"
                );
                fixture_git(
                    &repo,
                    &[
                        "push",
                        remote.to_str().unwrap(),
                        &format!("{b}:refs/heads/p07"),
                    ],
                );
                r11_develop(&e, 1, &b);
                assert_eq!(r19_guard(&e, 1, &b).0, 201);
                submit(&e, 1, &b);
                r11_develop(&e, 2, &b);
            } else if idx >= 11 {
                r11_develop(&e, 1, &a);
            }
            if idx >= 16 {
                assert_eq!(r16_queue(&e, "waiting-b", 1, &b).0, 202);
                assert_eq!(r10_verdict(&e, "no-b", &b, 1, true)["phase"], "Correction");
            } else if (5..7).contains(&idx) || idx >= 12 {
                replacement_reject(&e, if idx >= 14 { &b } else { &a }, u64::from(idx >= 14));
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
        if matches!(idx, 9 | 10) {
            r11_develop(&e, 1, &a);
        }
        let (n, prior, after) = if handoff {
            (0, &a, &b)
        } else if idx >= 16 {
            (1, &b, &c)
        } else if idx >= 14 {
            (2, &b, &c)
        } else {
            (u64::from(idx >= 9), &a, &b)
        };
        push(&e, "legacy-push", n, prior, after, lost);
        if lost {
            e.reopen_github_server(config);
            let got = reconcile(&e, "legacy-push", 7, "p07", after, Some(200));
            assert_eq!(got.1["outcome"], "pushed", "{got:?}");
        }
        let mode = if handoff {
            if idx == 23 || idx >= 26 {
                push(&e, "second-push", 0, &b, &c, false);
            }
            let target = if idx == 24 { &b } else { &c };
            if idx == 29 {
                r19_branch(&e, "early", target);
            }
            r11_develop(&e, 1, target);
            assert_eq!(r19_guard(&e, 0, target).0, 201);
            submit(&e, 0, target);
            assert_eq!(r10_verdict(&e, "ok", target, 0, false)["phase"], "Approved");
            r11_evidence(&e, target, "checks");
            let j = judge(&e, "old-ok", "01-01");
            assert_eq!(j.1["outcome"], "accepted", "{j:?}");
            if idx < 27 {
                move_guard(&e);
            }
            if idx < 27 || idx == 28 || idx == 30 {
                let m = assign(
                    &e,
                    "development",
                    "D3",
                    0,
                    "01-03",
                    SHA3,
                    json!({"assignment_id":"D1","generation":1}),
                );
                assert_eq!(m.0, 201, "{m:?}");
            }
            if (25..=28).contains(&idx) {
                r19_branch(&e, "confirmed-before-import", target);
            }
            [
                "PUSHMOVED",
                "MULTIMOVED",
                "SAMEMOVED",
                "PUSHSETTLED",
                "MULTISETTLED",
                "MULTIACTIVE",
                "MULTIDEV",
                "MULTIEARLY",
                "MULTILATE",
            ][idx - 22]
        } else if idx >= 20 {
            if lost {
                "OPENWAITHEADLOST"
            } else {
                "OPENWAITHEAD"
            }
        } else if idx >= 18 {
            if lost { "OPENHEADLOST" } else { "OPENHEAD" }
        } else if idx >= 16 {
            if lost { "NEWHEADLOST" } else { "NEWHEAD" }
        } else if idx >= 14 {
            if lost { "SECONDSWAPLOST" } else { "SECONDSWAP" }
        } else if idx >= 12 {
            if lost { "OPENSWAPLOST" } else { "OPENSWAP" }
        } else if idx == 11 {
            "OPENPENDING"
        } else if idx >= 9 {
            if lost { "OPENLOST" } else { "OPENPUSH" }
        } else if idx >= 7 {
            push(
                &e,
                if idx == 7 { "a-push" } else { "z-push" },
                0,
                &b,
                &c,
                false,
            );
            if idx == 7 { "PUSHZA" } else { "PUSHAZ" }
        } else if idx >= 5 {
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
    r18_register(e, recorded);
    r11_develop(e, 0, SHA1);
}
fn r18_register(e: &Env, recorded: bool) {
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
        if mode == "WAITMOVE" && role == "guardrail" {
            held(
                e,
                "delivery-evidence:repo-a",
                || r19_branch(e, "away", SHA2),
                || move_guard(e),
            );
            r19_branch(e, "back", SHA1);
            continue;
        }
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

fn replacement_reject(e: &Env, a: &str, n: u64) {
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
    legacy_shape(
        e,
        "review_transitions",
        "UPDATE review_transitions SET recorded_at=recorded_at-interval '61 minutes'",
        &[],
    );
    assert_eq!(
        e.post("assigner", REVIEW, &r10_event("expire", "timeout", a, n))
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

fn held(e: &Env, key: &str, blocked: impl FnOnce() + Send, win: impl FnOnce()) {
    let mut barrier = e.db();
    barrier.batch_execute("BEGIN").unwrap();
    barrier
        .query_one(
            "SELECT pg_advisory_xact_lock(hashtextextended($1,0))",
            &[&key],
        )
        .unwrap();
    std::thread::scope(|s| {
        let job = s.spawn(blocked);
        let start = std::time::Instant::now();
        while !barrier.query_one("SELECT EXISTS(SELECT FROM pg_locks WHERE NOT granted AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",&[]).unwrap().get::<_,bool>(0){
            assert!(!job.is_finished() && start.elapsed().as_secs()<6);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        win();
        barrier.batch_execute("COMMIT").unwrap();
        job.join().unwrap();
    });
}

#[test]
fn r32_cases() {
    for tag in [
        "WAITBIND",
        "AFTERBIND",
        "BOTHMOVED",
        "WAITMOVE",
        "INVALIDEND",
        "INVALIDRUN",
        "ACCEPTIDLE",
    ] {
        let mut e = start().unwrap();
        match tag {
            "WAITBIND" | "AFTERBIND" => {
                ready_sprint(&e, 4);
                r11_develop(&e, 0, SHA1);
                assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
                r22_reissue(&e, 1, false);
                let mut open = r10_event("open", "open", SHA1, 1);
                open["assignment_id"] = json!("D1");
                assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
                submit(&e, 0, SHA1);
                assert_eq!(r10_verdict(&e, "ok", SHA1, 0, false)["approved_head"], SHA1);
                if tag == "WAITBIND" {
                    held(&e, "registry", || r22_reissue(&e, 2, true), || turn(&e));
                } else {
                    r22_reissue(&e, 2, true);
                    turn(&e);
                }
                r11_evidence(&e, SHA1, "all");
            }
            "BOTHMOVED" | "WAITMOVE" => paired(&e, tag, None),
            "INVALIDEND" | "INVALIDRUN" => {
                let digest = r16_fourth(&e, false);
                if tag == "INVALIDEND" {
                    assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
                }
                r11_develop(&e, 4, SHA1);
                assert_eq!(r19_guard(&e, 4, SHA1).0, 201);
                let got = e.post(
                    "assigner",
                    REVIEW,
                    &r10_event("proposal", "invalidate", SHA1, 3),
                );
                assert_eq!(got.1["outcome"], "recorded", "{got:?}");
                assert_eq!(got.1["phase"], "Blocked", "{got:?}");
            }
            "ACCEPTIDLE" => {
                review_four_rounds(&e, false, 3);
                assert_eq!(
                    r10_verdict(&e, "yes", R16_LAST, 3, false)["approved_head"],
                    R16_LAST
                );
                r11_evidence(&e, R16_LAST, "all");
                let got = judge(&e, "prior", "01-01");
                assert_eq!(got.1["outcome"], "accepted", "{got:?}");
            }
            _ => unreachable!(),
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
fn return_review(e: &Env) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    full_evidence(e, SHA1, "outside");
    r18_review(e, "external", SHA1, "approved", false);
    let j = judge(e, "outside", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
    for (role, id, old) in [("development", "D3", "D1"), ("guardrail", "G3", "G1")] {
        let r = assign(
            e,
            role,
            id,
            0,
            "01-03",
            SHA3,
            json!({"assignment_id":old,"generation":0}),
        );
        assert_eq!(r.0, 201, "{r:?}");
    }
    assert_eq!(count(e, "SELECT count(*) FROM review_transitions"), 0);
    let back=e.post("assigner","/v0/coordinator/assignments",&json!({"repo_id":"repo-a","role":"development","assignment_id":"D4","generation":0,"sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,"branch_ref":"refs/heads/p07","expected_current":{"assignment_id":"D3","generation":0}}));
    assert_eq!(back.0, 201, "{back:?}");
    let g = assign(
        e,
        "guardrail",
        "G4",
        0,
        "01-01",
        SHA1,
        json!({"assignment_id":"G3","generation":0}),
    );
    assert_eq!(g.0, 201, "{g:?}");
    let mut sub = r10_event("back-pr", "submit", SHA1, 0);
    sub["assignment_id"] = json!("G4");
    assert_eq!(e.post("assigner", REVIEW, &sub).0, 201);
    let claim = r10_claim("claim-ok", "G4", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut vote = r10_event("ok", "approve", SHA1, 0);
    vote["assignment_id"] = json!("G4");
    vote["report_revision"] = json!(1);
    vote["report_id"] = json!("claim-ok");
    let approved = e.post("assigner", REVIEW, &vote);
    assert_eq!(approved.1["approved_head"], SHA1, "{approved:?}");
    r11_evidence(e, SHA1, "all");
}
fn prepared_reject(e: &Env) -> Value {
    let mut reject = r10_event("reject", "reject", SHA1, 0);
    assert_eq!(
        e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("no", "G1", 0, SHA1, 1, true)
        )
        .0,
        202
    );
    reject["report_id"] = json!("no");
    reject["report_revision"] = json!(1);
    reject
}
fn early_report(e: &Env, away: bool) {
    let claim = e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("early", "G1", 1, SHA2, 1, false),
    );
    assert_eq!(claim.0, 202, "{claim:?}");
    r11_develop(e, 1, SHA2);
    if away {
        r11_develop(e, 2, SHA3);
        r11_develop(e, 3, SHA2);
    }
}
fn expire(e: &Env) {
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
        e.post("assigner", REVIEW, &r10_event("expire", "timeout", SHA1, 0))
            .1["replacement_candidate"],
        true
    );
}
fn approve_swap(e: &Env) {
    let queued=e.post("gr-a","/v0/agent/repro-requests",&json!({"request_id":"waiting-swap","repo_id":"repo-a","assignment_id":"G2","generation":0,"target_sha":SHA1,"bundle_digest":"a".repeat(64),"command":["fixture"],"expected":"fixture"}));
    assert_eq!(queued.0, 202, "{queued:?}");
    let claim = r10_claim("swap", "G2", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let mut evt = r10_event("swap-ok", "approve", SHA1, 0);
    evt["assignment_id"] = json!("G2");
    evt["report_id"] = json!("swap");
    evt["report_revision"] = json!(1);
    let vote = e.post("assigner", REVIEW, &evt);
    assert_eq!(vote.1["approved_head"], SHA1, "{vote:?}");
    r11_evidence(e, SHA1, "all");
}

// R33. Force both requests to wait so transaction-start time is not
// interchangeable with either transition time or append order.
fn race(
    e: &Env,
    first: impl FnOnce() + Send,
    second: impl FnOnce() + Send,
    between: Option<&dyn Fn()>,
) {
    let mut registry = e.db();
    if between.is_some() {
        registry
            .batch_execute("BEGIN;SELECT pg_advisory_xact_lock(hashtextextended('registry',0))")
            .unwrap();
    }
    let mut evidence = e.db();
    evidence
        .batch_execute(
            "BEGIN;SELECT pg_advisory_xact_lock(hashtextextended('delivery-evidence:repo-a',0))",
        )
        .unwrap();
    std::thread::scope(|scope| {
        let wait = |db: &mut postgres::Client, n: i64| {
            let until = std::time::Instant::now();
            while db.query_one("SELECT count(distinct pid) FROM pg_locks WHERE locktype='advisory' AND NOT granted AND database=(SELECT oid FROM pg_database WHERE datname=current_database())",&[]).unwrap().get::<_,i64>(0)<n {
                if until.elapsed().as_secs()>4 {db.batch_execute("ROLLBACK").unwrap(); panic!("wait {n}")}
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
        };
        let j = scope.spawn(first);
        wait(&mut evidence, 1);
        let k = scope.spawn(second);
        wait(&mut evidence, 2);
        evidence.batch_execute("COMMIT").unwrap();
        j.join().unwrap();
        if let Some(f) = between {
            wait(&mut registry, 1);
            f();
            registry.batch_execute("COMMIT").unwrap();
        }
        k.join().unwrap();
    });
}
#[test]
fn r33_cases() {
    for tag in [
        "PREHAND",
        "DIRAFTER",
        "DIRWAIT",
        "REJKEEP",
        "REJWAIT",
        "SWAPBEFORE",
        "SWAPAFTER",
        "PREEND",
        "PRERUN",
    ] {
        println!("seed {tag}");
        let mut e = start().unwrap();
        match tag {
            "PREHAND" => {
                return_review(&e);
                turn(&e);
            }
            "DIRWAIT" | "DIRAFTER" => {
                ready_sprint(&e, 4);
                r11_develop(&e, 0, SHA1);
                r22_reissue(&e, 1, false);
                assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
                let change = || turn(&e);
                race(
                    &e,
                    || submit(&e, 0, SHA1),
                    || r22_reissue(&e, 2, true),
                    if tag == "DIRWAIT" {
                        Some(&change)
                    } else {
                        None
                    },
                );
                if tag == "DIRAFTER" {
                    change();
                }
                assert_eq!(r10_verdict(&e, "ok", SHA1, 0, false)["approved_head"], SHA1);
                r11_evidence(&e, SHA1, "all");
            }
            "REJWAIT" | "REJKEEP" => {
                r10_start(&e, 4);
                let reject = prepared_reject(&e);
                race(
                    &e,
                    || assert_eq!(e.post("assigner", REVIEW, &reject).1["phase"], "Correction"),
                    || assert_eq!(r19_guard(&e, 1, SHA2).0, 201),
                    None,
                );
                early_report(&e, tag == "REJWAIT");
            }
            "SWAPBEFORE" | "SWAPAFTER" => {
                ready_sprint(&e, 4);
                r11_develop(&e, 0, SHA1);
                assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
                submit(&e, 0, SHA1);
                expire(&e);
                let issue = || {
                    assert_eq!(
                        assign(&e, "guardrail", "G2", 0, "01-01", SHA1, json!(null)).0,
                        201
                    )
                };
                let obs = || r19_branch(&e, "away", SHA2);
                if tag == "SWAPBEFORE" {
                    race(&e, obs, issue, None);
                } else {
                    race(&e, issue, obs, None);
                }
                r19_branch(&e, "back", SHA1);
                approve_swap(&e);
            }
            "PREEND" | "PRERUN" => {
                let digest = r16_fourth(&e, false);
                if tag == "PREEND" {
                    assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
                }
                r11_develop(&e, 4, SHA1);
                assert_eq!(r19_guard(&e, 4, SHA1).0, 201);
            }
            _ => unreachable!(),
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}

fn pre_verdict(e: &Env, pr: bool) {
    r18_plan(e, false);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    full_evidence(e, SHA1, "outside");
    let claim = r10_claim("claim-pre", "G1", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    let j = judge(e, "outside", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
    if pr {
        submit(e, 0, SHA1);
        let mut vote = r10_event("same-report", "approve", SHA1, 0);
        vote["report_id"] = json!("claim-pre");
        vote["report_revision"] = json!(1);
        let v = e.post("assigner", REVIEW, &vote);
        assert_eq!(v.1["approved_head"], SHA1, "{v:?}");
    }
}
#[test]
fn r34_cases() {
    for tag in [
        "PRLESS", "DEVWAIT", "DEVFIRST", "REFWAIT", "NOPIN", "REJDEV", "EARLYDEV",
    ] {
        println!("seed {tag}");
        let mut e = start().unwrap();
        if tag == "PRLESS" {
            pre_verdict(&e, true);
        } else {
            ready_sprint(&e, 4);
            if tag == "NOPIN" {
                assert_eq!(
                    assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
                    201
                );
            } else {
                r11_develop(&e, 0, SHA1);
            }
            assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
            let sub = || submit(&e, 0, SHA1);
            let change = || r11_develop(&e, 1, SHA2);
            let observe = || r19_branch(&e, "ordered-a", SHA1);
            match tag {
                "REFWAIT" | "NOPIN" => race(&e, sub, || r22_reissue(&e, 1, true), Some(&observe)),
                "DEVWAIT" | "DEVFIRST" => {
                    if tag == "DEVWAIT" {
                        race(&e, sub, change, None);
                        r11_develop(&e, 2, SHA1);
                    } else {
                        change();
                        r11_develop(&e, 2, SHA1);
                        sub();
                    }
                }
                "REJDEV" | "EARLYDEV" => {
                    sub();
                    let no = prepared_reject(&e);
                    let reject =
                        || assert_eq!(e.post("assigner", REVIEW, &no).1["phase"], "Correction");
                    if tag == "REJDEV" {
                        race(&e, reject, change, Some(&observe));
                    } else {
                        change();
                        reject();
                    }
                    r19_branch(&e, "ordered-b", SHA2);
                    assert_eq!(r19_guard(&e, 1, SHA2).0, 201);
                    submit(&e, 1, SHA2);
                    assert_eq!(
                        r10_verdict(&e, "ok-b", SHA2, 1, false)["approved_head"],
                        SHA2
                    );
                    r11_evidence(&e, SHA2, "all-b");
                }
                _ => unreachable!(),
            }
            if !matches!(tag, "REJDEV" | "EARLYDEV") {
                assert_eq!(r10_verdict(&e, "ok", SHA1, 0, false)["approved_head"], SHA1);
                r11_evidence(&e, SHA1, "all");
            }
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}

// Store the observation only after a second transaction with a later start
// has appended its report. The submission (or rejection) wins the first
// lock, while evidence waits on both the scope and its own ID.
#[test]
fn r36_delayed_observation() {
    for (tag, during) in [("BRWAIT", true), ("BRAFTER", false)] {
        let mut e = start().unwrap();
        ready_sprint(&e, 4);
        r11_develop(&e, 0, SHA1);
        r19_open(&e);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        if !during {
            submit(&e, 0, SHA1);
        }
        let event = (!during).then(|| prepared_reject(&e));
        let mut gate = e.db();
        let mut item = e.db();
        gate.batch_execute(
            "BEGIN;SELECT pg_advisory_xact_lock(hashtextextended('delivery-evidence:repo-a',0))",
        )
        .unwrap();
        item.batch_execute(
            "BEGIN;SELECT pg_advisory_xact_lock(hashtextextended('evidence:repo-a:away-b',0))",
        )
        .unwrap();
        let wait = |db: &mut postgres::Client, n: i64| {
            let start = std::time::Instant::now();
            while db.query_one("SELECT count(distinct pid) FROM pg_locks WHERE locktype='advisory' AND NOT granted AND database=(SELECT oid FROM pg_database WHERE datname=current_database())",&[]).unwrap().get::<_,i64>(0)<n {
                if start.elapsed().as_secs()>4 {db.batch_execute("ROLLBACK").unwrap();panic!("wait {n}")}
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
        };
        std::thread::scope(|s| {
            let first = s.spawn(|| {
                if let Some(r) = event.as_ref() {
                    assert_eq!(e.post("assigner", REVIEW, r).1["phase"], "Correction");
                } else {
                    submit(&e, 0, SHA1)
                }
            });
            wait(&mut gate, 1);
            let branch = s.spawn(|| r19_branch(&e, "away-b", SHA2));
            wait(&mut gate, 2);
            gate.batch_execute("COMMIT").unwrap();
            first.join().unwrap();
            wait(&mut item, 1);
            let claim = r10_claim("marker", "G1", 0, SHA1, 1, false);
            let got = e.post("gr-a", "/v0/agent/reports", &claim);
            item.batch_execute("COMMIT").unwrap();
            branch.join().unwrap();
            assert_eq!(got.0, 202, "{got:?}");
        });
        if during {
            let reject = prepared_reject(&e);
            assert_eq!(e.post("assigner", REVIEW, &reject).1["phase"], "Correction");
        }
        r11_develop(&e, 1, SHA2);
        assert_eq!(r19_guard(&e, 1, SHA2).0, 201);
        submit(&e, 1, SHA2);
        assert_eq!(
            r10_verdict(&e, "ok-b", SHA2, 1, false)["approved_head"],
            SHA2
        );
        r11_evidence(&e, SHA2, "all-b");
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
use ieo_coord::api;
struct Between<'a>(&'a dyn Fn());
impl api::TxGuard for Between<'_> {
    fn statement_timeout(&self) -> Option<std::time::Duration> {
        (self.0)();
        Some(api::HTTP_STATEMENT_TIMEOUT)
    }
}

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
    if tag == "CLAIMLATE" {
        reject();
    }
}

#[test]
fn r37_cases() {
    for tag in ["PREVEND", "PREVRUN"] {
        let mut e = start().unwrap();
        let digest = r17_open_fourth(&e, two_task_review(&e, 6), 4);
        if tag == "PREVEND" {
            assert_eq!(r16_checkpoint(&e, &digest, 3, R16_LAST, true).0, 201);
        }
        r11_develop(&e, 4, SHA1);
        assert_eq!(r19_guard(&e, 4, SHA1).0, 201);
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }

    for tag in ["CLAIMSTOP", "CLAIMHIGH", "CLAIMLATE", "POSTSEQ", "POSTWAIT"] {
        let mut e = start().unwrap();
        r37_prior(&e, tag);
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}

#[test]
fn before_pin() {
    for pending in [false, true] {
        let mut e = start().unwrap();
        ready_sprint(&e, 4);
        assert_eq!(
            assign(&e, "development", "D1", 0, "01-01", SHA1, json!(null)).0,
            201
        );
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        for (n, sha) in [(1, SHA2), (2, SHA1)] {
            assert_eq!(
                assign(
                    &e,
                    "development",
                    "D1",
                    n,
                    "01-01",
                    sha,
                    json!({"assignment_id":"D1","generation":n-1})
                )
                .0,
                201
            );
        }
        submit(&e, 0, SHA1);
        if pending {
            let issued = r19_guard(&e, 1, SHA1);
            assert_eq!(issued.0, 201, "{issued:?}");
            println!("LEGACY_DB_NOPINPENDING={} READY", e.dbname);
        } else {
            println!("LEGACY_DB_NOPINRETURN={} READY", e.dbname);
        }
        e.base = None;
    }
}

fn x_plan(e: &Env) {
    let mut plan = spec("repo-a", 5, 4);
    plan["tasks"][1]["prerequisites"] = json!([]);
    plan["digest"] = json!(ieo_spec::spec_digest(&plan));
    assert_eq!(
        e.post_k("alice", "/v0/sprints?mode=executable", "register", &plan)
            .0,
        201
    );
    assert_eq!(
        e.post(
            "bob",
            "/v0/sprints/POC-01/revisions/5/semantic-review",
            &json!({"decision":"passed","reason":"fixture","digest":plan["digest"]})
        )
        .0,
        201
    );
}

fn x_review(e: &Env, a: &str, handoff: bool) {
    assert_eq!(r19_guard(e, 0, a).0, 201);
    submit(e, 0, a);
    assert_eq!(r10_verdict(e, "ok", a, 0, false)["approved_head"], a);
    if handoff {
        r11_evidence(e, a, "first");
        assert_eq!(judge(e, "accept-x", "01-01").1["outcome"], "accepted");
    }
}

fn dev(e: &Env, id: &str, task: &str, prev: Value, head: &str) {
    let res = e.post(
        "assigner",
        "/v0/coordinator/assignments",
        &json!({"repo_id":"repo-a","role":"development","assignment_id":id,"generation":0,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":task,"target_sha":head,
        "expected_current":prev,"branch_ref":"refs/heads/p07"}),
    );
    assert_eq!(res.0, 201, "{res:?}");
}

fn shared(e: &Env, tag: &str, a: &str, push: impl FnOnce()) {
    x_plan(e);
    let before = tag == "SHAREPRE";
    let handoff = tag == "SHAREPOST";
    if !before {
        r11_develop(e, 0, a);
        x_review(e, a, handoff);
    }
    dev(
        e,
        "D2",
        "01-02",
        if before {
            Value::Null
        } else {
            json!({"assignment_id":"D1","generation":0})
        },
        a,
    );
    if handoff {
        let issued = assign(
            e,
            "guardrail",
            "G2",
            0,
            "01-02",
            SHA2,
            json!({"assignment_id":"G1","generation":0}),
        );
        assert_eq!(issued.0, 201, "{issued:?}");
    }
    let mut open = r10_event("open-y", "open", a, 0);
    open["assignment_id"] = json!("D2");
    open["task_id"] = json!("01-02");
    assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
    push();
    if !handoff {
        dev(
            e,
            "D4",
            "01-01",
            json!({"assignment_id":"D2","generation":0}),
            a,
        );
        if before {
            x_review(e, a, false);
        }
    }
}

fn without_pin(e: &Env, bind: bool) {
    ready_sprint(e, 4);
    r11_develop(e, 0, SHA1);
    assert_eq!(r19_guard(e, 0, SHA1).0, 201);
    r22_reissue(e, 1, false);
    let mut open = r10_event("open", "open", SHA1, 1);
    open["assignment_id"] = json!("D1");
    assert_eq!(e.post("assigner", REVIEW, &open).0, 201);
    submit(e, 0, SHA1);
    let mut req = json!({"repo_id":"repo-a","role":"development","assignment_id":"D1","generation":2,
        "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA2,
        "expected_current":{"assignment_id":"D1","generation":1}});
    if bind {
        req["branch_ref"] = json!("refs/heads/other");
    }
    assert_eq!(
        e.post("assigner", "/v0/coordinator/assignments", &req).0,
        201
    );
    assert_eq!(r19_guard(e, 1, SHA2).0, 201);
}

fn successor_vote(e: &Env) -> (u16, Value) {
    e.post(
        "gr-a",
        "/v0/agent/reports",
        &r10_claim("early", "G1", 1, SHA2, 1, true),
    )
}
fn observe_turn(e: &Env) {
    r19_branch(e, "away-c", SHA3);
    r19_branch(e, "back-b", SHA2);
}
fn votes(e: &Env, tag: &str) {
    if tag == "REFPRE" {
        observe_turn(e);
    }
    let vote = successor_vote(e);
    assert_eq!(vote.0, 202, "{vote:?}");
    if tag != "REFLATE" && tag != "REFPRE" {
        observe_turn(e);
    }
}

fn approve_b(e: &Env) {
    submit(e, 1, SHA2);
    assert_eq!(
        r10_verdict(e, "ok-b", SHA2, 1, false)["approved_head"],
        SHA2
    );
    r11_evidence(e, SHA2, "all-b");
}

#[test]
fn r44_shared() {
    for tag in ["SHARED", "SHAREPRE", "SHAREPOST"] {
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

        shared(&e, tag, &a, || {
            let got = std::thread::scope(|scope| {
                let send = scope.spawn(|| {
                    e.post_k("dev-a","/v0/coordinator/github/push","shared-branch",
                &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-02","head_sha":b,
                "pull_request":7,"assignment_id":"D2","generation":0}))
                });
                while !send.is_finished() {
                    if let Some(req) = server
                        .recv_timeout(std::time::Duration::from_millis(20))
                        .unwrap()
                    {
                        assert_eq!(req.method(), &tiny_http::Method::Get);
                        req.respond(tiny_http::Response::from_string(
                            json!({"number":7,"state":"open",
                    "head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":a},
                    "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}})
                            .to_string(),
                        ))
                        .unwrap();
                    }
                }
                send.join().unwrap()
            });
            assert_eq!(got.0, 200, "{got:?}");
            assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), b);
        });
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
#[test]
fn r44_ref() {
    for tag in ["REFPOST", "REFPRE", "REFLATE", "REFBOUND"] {
        let mut e = start().unwrap();
        without_pin(&e, tag == "REFBOUND");
        votes(&e, tag);
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
fn queued(
    e: &Env,
    first: impl FnOnce() + Send,
    second: impl FnOnce() + Send,
    third: impl FnOnce() + Send,
) {
    let mut evidence = e.db();
    evidence
        .batch_execute(
            "BEGIN;SELECT pg_advisory_xact_lock(hashtextextended('delivery-evidence:repo-a',0))",
        )
        .unwrap();
    std::thread::scope(|scope| {
        let wait = |db: &mut postgres::Client, n: i64| {
            let until = std::time::Instant::now();
            while db.query_one("SELECT count(distinct pid) FROM pg_locks WHERE locktype='advisory' AND NOT granted AND database=(SELECT oid FROM pg_database WHERE datname=current_database())",&[]).unwrap().get::<_,i64>(0)<n {
                if until.elapsed().as_secs()>4 {db.batch_execute("ROLLBACK").unwrap(); panic!("wait {n}")}
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
        };
        let j = scope.spawn(first);
        wait(&mut evidence, 1);
        let k = scope.spawn(second);
        wait(&mut evidence, 2);

        let z = scope.spawn(third);
        wait(&mut evidence, 3);
        evidence.batch_execute("COMMIT").unwrap();
        j.join().unwrap();
        k.join().unwrap();
        z.join().unwrap();
    });
}

#[test]
fn r44_queued() {
    let mut e = start().unwrap();
    ready_sprint(&e, 4);
    r11_develop(&e, 0, SHA1);
    assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
    submit(&e, 0, SHA1);
    let no = prepared_reject(&e);
    queued(
        &e,
        || assert_eq!(e.post("assigner", REVIEW, &no).1["phase"], "Correction"),
        || assert_eq!(r19_guard(&e, 1, SHA2).0, 201),
        || r11_develop(&e, 1, SHA2),
    );
    approve_b(&e);
    println!("LEGACY_DB_REJPAIR={} READY", e.dbname);
    e.base = None;
}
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
        race(e, replace, y, None);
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
#[test]
fn r45_cases() {
    for tag in [
        "PRENO", "POSTNO", "UNSENT", "PREISSUE", "SWAPWAIT", "SWAPDONE",
    ] {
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

        push_interval(&e, tag, &a, &b, |task, aid, n| {
            let got = std::thread::scope(|scope| {
                let send =
                    scope.spawn(|| {
                        e.post_k("dev-a","/v0/coordinator/github/push","shared-branch",
                &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":task,"head_sha":b,
                "pull_request":7,"assignment_id":aid,"generation":n}))
                    });
                while !send.is_finished() {
                    if let Some(req) = server
                        .recv_timeout(std::time::Duration::from_millis(20))
                        .unwrap()
                    {
                        assert_eq!(req.method(), &tiny_http::Method::Get);
                        req.respond(tiny_http::Response::from_string(
                            json!({"number":7,"state":"open",
                    "head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":a},
                    "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}})
                            .to_string(),
                        ))
                        .unwrap();
                    }
                }
                send.join().unwrap()
            });
            assert_eq!(got.0, 200, "{got:?}");
            assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), b);
        });
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}
fn ordered_push(e: &Env, tag: &str, a: &str, push: impl FnOnce(&str, &str, u64, u64)) {
    x_plan(e);
    let named = !tag.starts_with("PR");
    let unbound = |id: &str, expected: Value| {
        let r = assign(e, "development", id, 0, "01-01", a, expected);
        assert_eq!(r.0, 201, "{r:?}");
    };
    if named {
        r11_develop(e, 0, a);
    } else {
        unbound("D1", Value::Null);
    }
    let open_x = |id: &str| {
        let mut open = r10_event("open-x", "open", a, 0);
        open["assignment_id"] = json!(id);
        let r = e.post("assigner", REVIEW, &open);
        assert_eq!(r.0, 201, "{r:?}");
    };
    if !matches!(tag, "SHAREWAIT" | "PRLATE") {
        open_x("D1");
    }
    let guard = || {
        assert_eq!(r19_guard(e, 0, a).0, 201);
        let c = e.post(
            "gr-a",
            "/v0/agent/reports",
            &r10_claim("early", "G1", 0, a, 1, false),
        );
        assert_eq!(c.0, 202, "{c:?}");
    };
    let approve = || {
        let mut ok = r10_event("yes", "approve", a, 0);
        ok["report_id"] = json!("early");
        ok["report_revision"] = json!(1);
        let r = e.post("assigner", REVIEW, &ok);
        assert_eq!(r.1["approved_head"], a, "{r:?}");
    };
    let before = matches!(tag, "INBEFORE" | "PRBEFORE" | "PRNEW" | "PRFIRST");
    let cross = matches!(tag, "XBOTH" | "XREF");
    if !before {
        guard();
    }
    if tag.starts_with("IN") {
        r11_develop(e, 1, a);
        push("01-01", "D1", 1, 7);
        if before {
            guard();
        }
        submit(e, 0, a);
        approve();
        return;
    }
    let y = || {
        dev(
            e,
            "D2",
            "01-02",
            json!({"assignment_id":"D1","generation":0}),
            a,
        )
    };
    if named && !cross {
        race(e, || submit(e, 0, a), y, None);
    } else {
        y();
    }
    let pr = if matches!(tag, "SHAREOPEN" | "PRDIFF" | "XREF") {
        8
    } else {
        7
    };
    let mut open = r10_event("open-y", "open", a, 0);
    open["task_id"] = json!("01-02");
    open["assignment_id"] = json!("D2");
    open["pull_request"] = json!(pr);
    let r = e.post("assigner", REVIEW, &open);
    assert_eq!(r.0, 201, "{r:?}");
    push("01-02", "D2", 0, pr);
    let back = json!({"assignment_id":"D2","generation":0});
    if named {
        dev(e, "D4", "01-01", back, a);
        if cross {
            submit(e, 0, a);
        }
        approve();
    } else {
        unbound("D4", back);
        if tag == "PRLATE" {
            open_x("D4");
        }
        if before && tag != "PRNEW" {
            guard();
        }
    }
}
#[test]
fn r46_cases() {
    for tag in [
        "INPRE",
        "INBEFORE",
        "SHAREWAIT",
        "SHAREOPEN",
        "PRONLY",
        "PRDIFF",
        "PRBEFORE",
        "PRLATE",
        "XBOTH",
        "XREF",
        "PRNEW",
        "PRFIRST",
    ] {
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

        ordered_push(&e, tag, &a, |task, aid, n, pr| {
            let got = std::thread::scope(|scope| {
                let send =
                    scope.spawn(|| {
                        e.post_k("dev-a","/v0/coordinator/github/push","shared-branch",
                &json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":task,"head_sha":b,
                "pull_request":pr,"assignment_id":aid,"generation":n}))
                    });
                while !send.is_finished() {
                    if let Some(req) = server
                        .recv_timeout(std::time::Duration::from_millis(20))
                        .unwrap()
                    {
                        assert_eq!(req.method(), &tiny_http::Method::Get);
                        req.respond(tiny_http::Response::from_string(
                            json!({"number":pr,"state":"open",
                    "head":{"repo":{"full_name":"example/fixture"},"ref":"p07","sha":a},
                    "base":{"repo":{"full_name":"example/fixture"},"ref":"main"}})
                            .to_string(),
                        ))
                        .unwrap();
                    }
                }
                send.join().unwrap()
            });
            assert_eq!(got.0, 200, "{got:?}");
            assert_eq!(fixture_git(&remote, &["rev-parse", "refs/heads/p07"]), b);
        });
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}

#[test]
fn r48_cases() {
    for tag in ["OWNABA", "OWNSAME", "SHAREDONLY"] {
        let mut env = start().unwrap();
        let e = &env;
        paired(
            e,
            if tag == "SHAREDONLY" {
                "POSTCLOSE"
            } else {
                "quiet"
            },
            None,
        );
        if tag != "SHAREDONLY" {
            let first = if tag == "OWNABA" { SHA2 } else { SHA1 };
            for (n, sha) in [first, SHA1].into_iter().enumerate() {
                let previous = if n == 0 { "D3" } else { "D4" };
                let got = e.post(
                    "assigner",
                    "/v0/coordinator/assignments",
                    &json!({
                        "repo_id":"repo-a", "role":"development", "assignment_id":"D4",
                        "generation": n, "task_id":"01-01", "target_sha":sha,
                        "expected_current":{"assignment_id":previous, "generation":0},
                        "branch_ref":"refs/heads/p07", "sprint_id":"POC-01", "sprint_revision":5
                    }),
                );
                assert_eq!(got.0, 201, "{got:?}");
            }
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        env.base = None;
    }
}

#[test]
fn r49_cases() {
    let dir = tempfile::tempdir().unwrap();
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let cfg = ieo_coord::github_write::Config::loopback(
        server.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/build","fixture/check"]}}),
        dir.path().to_path_buf(),
    );
    let mut e = start_with_github(Some(cfg)).unwrap();
    r18_plan(&e, false);
    for (id, kind, body) in [
        (
            "first",
            "ci_run",
            json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/build","conclusion":"success"}),
        ),
        (
            "check",
            "ci_run",
            json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/check","conclusion":"success"}),
        ),
        (
            "external",
            "merge",
            json!({"head_sha":SHA1,"merged_sha":MERGE,"source_ref":"pull/7","pull_request":7}),
        ),
        (
            "main",
            "main_ci",
            json!({"sha":MERGE,"conclusion":"success","source_ref":"actions/run/2"}),
        ),
        (
            "out",
            "output",
            json!({"sha":SHA1,"task_id":"01-01","artifact_id":"01-01-output","ref":"docs/x.md"}),
        ),
        (
            "fu",
            "followups",
            json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"ledger"}),
        ),
    ] {
        let got = evidence(&e, id, kind, body);
        assert_eq!(got.0, 201, "{got:?}");
    }
    r18_review(&e, "yes", SHA1, "approved", true);
    let j = judge(&e, "prior-external", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
    println!("LEGACY_DB_EXTERNALPR={} READY", e.dbname);
    e.base = None;
}

#[test]
fn r56_external_guard() {
    let dir = tempfile::tempdir().unwrap();
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let cfg = ieo_coord::github_write::Config::loopback(
        server.server_addr().to_ip().unwrap().port(),
        json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/build","fixture/check"]}}),
        dir.path().to_path_buf(),
    );
    let mut e = start_with_github(Some(cfg)).unwrap();
    r18_plan(&e, false);
    assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
    for (id, kind, body) in [
        (
            "first",
            "ci_run",
            json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/build","conclusion":"success"}),
        ),
        (
            "check",
            "ci_run",
            json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/check","conclusion":"success"}),
        ),
        (
            "external",
            "merge",
            json!({"head_sha":SHA1,"merged_sha":MERGE,"source_ref":"pull/7","pull_request":7}),
        ),
        (
            "main",
            "main_ci",
            json!({"sha":MERGE,"conclusion":"success","source_ref":"actions/run/2"}),
        ),
        (
            "out",
            "output",
            json!({"sha":SHA1,"task_id":"01-01","artifact_id":"01-01-output","ref":"docs/x.md"}),
        ),
        (
            "fu",
            "followups",
            json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"ledger"}),
        ),
    ] {
        let got = evidence(&e, id, kind, body);
        assert_eq!(got.0, 201, "{got:?}");
    }
    r18_review(&e, "yes", SHA1, "approved", true);
    let j = judge(&e, "prior-external", "01-01");
    assert_eq!(j.1["outcome"], "accepted", "{j:?}");
    println!("LEGACY_DB_EXTERNALGUARD={} READY", e.dbname);
    e.base = None;
}

fn previous(id: &str) -> serde_json::Value {
    json!({"assignment_id":id,"generation":0})
}
fn transfer(e: &Env) -> (u16, serde_json::Value) {
    assign(
        e,
        "guardrail",
        "G3",
        0,
        "01-03",
        SHA3,
        json!({"assignment_id":"G1","generation":0}),
    )
}
fn return_to_pr(e: &Env, pr: u64) {
    assert_eq!(transfer(e).0, 201);

    let back = assign(e, "guardrail", "G4", 0, "01-01", SHA1, previous("G3"));
    assert_eq!(back.0, 201, "{back:?}");
    let mut event = r10_event("submit-back", "submit", SHA1, 0);
    event["pull_request"] = json!(pr);
    event["assignment_id"] = json!("G4");
    let sub = e.post("assigner", REVIEW, &event);
    assert_eq!(sub.0, 201, "{sub:?}");
    let claim = r10_claim("returned-yes", "G4", 0, SHA1, 1, false);
    assert_eq!(e.post("gr-a", "/v0/agent/reports", &claim).0, 202);
    event["action"] = json!("approve");
    event["event_id"] = json!("approve-back");
    event["report_revision"] = json!(1);
    event["report_id"] = json!("returned-yes");
    let vote = e.post("assigner", REVIEW, &event);
    assert_eq!(vote.1["approved_head"], SHA1, "{vote:?}");
    if pr == 8 {
        for (id, kind, facts) in [
            (
                "eight",
                "merge",
                json!({"head_sha":SHA1,"merged_sha":MERGE,"pull_request":8,"source_ref":"pull/8"}),
            ),
            (
                "build8",
                "ci_run",
                json!({"sha":SHA1,"pull_request":8,"source_ref":"fixture/build","conclusion":"success"}),
            ),
            (
                "check8",
                "ci_run",
                json!({"sha":SHA1,"pull_request":8,"source_ref":"fixture/check","conclusion":"success"}),
            ),
        ] {
            let res = evidence(e, id, kind, facts);
            assert_eq!(res.0, 201, "{res:?}");
        }
    }
}

#[test]
fn r57_judgments() {
    for (tag, pr, moves) in [
        ("BOTH7", 7, 0),
        ("BOTH8", 8, 0),
        ("HALF8", 8, 1),
        ("DONE8", 8, 2),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let cfg = ieo_coord::github_write::Config::loopback(
            server.server_addr().to_ip().unwrap().port(),
            json!({"repo-a":{"repository":"example/fixture","required_checks":["fixture/build","fixture/check"]}}),
            dir.path().to_path_buf(),
        );
        let mut e = start_with_github(Some(cfg)).unwrap();
        r18_plan(&e, false);
        assert_eq!(r19_guard(&e, 0, SHA1).0, 201);
        for (id, kind, body) in [
            (
                "first",
                "ci_run",
                json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/build","conclusion":"success"}),
            ),
            (
                "check",
                "ci_run",
                json!({"sha":SHA1,"pull_request":7,"source_ref":"fixture/check","conclusion":"success"}),
            ),
            (
                "external",
                "merge",
                json!({"head_sha":SHA1,"merged_sha":MERGE,"source_ref":"pull/7","pull_request":7}),
            ),
            (
                "main",
                "main_ci",
                json!({"sha":MERGE,"conclusion":"success","source_ref":"actions/run/2"}),
            ),
            (
                "out",
                "output",
                json!({"sha":SHA1,"task_id":"01-01","artifact_id":"01-01-output","ref":"docs/x.md"}),
            ),
            (
                "fu",
                "followups",
                json!({"sha":MERGE,"task_id":"01-01","accepted":true,"ref":"ledger"}),
            ),
        ] {
            let got = evidence(&e, id, kind, body);
            assert_eq!(got.0, 201, "{got:?}");
        }
        r18_review(&e, "yes", SHA1, "approved", true);
        let j = judge(&e, "prior-external", "01-01");
        assert_eq!(j.1["outcome"], "accepted", "{j:?}");

        return_to_pr(&e, pr);
        let review = |id: &str, reviewer: &str, state: &str| {
            let r = evidence(
                &e,
                id,
                "review",
                json!({"sha":SHA1,"pull_request":pr,
                        "reviewer":reviewer,"author":"dev","state":state,"source_ref":id}),
            );
            assert_eq!(r.0, 201, "{r:?}");
        };
        review("x", "x", "approved");
        review("no", "q", "changes_requested");
        review("clear", "q", "dismissed");
        let first = judge(&e, "J2", "01-01");

        assert_eq!(first.1["outcome"], "accepted", "{first:?}");
        for item in ["claim:returned-yes", "evidence:x"] {
            assert!(
                first.1["facts"]["inputs"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(item))
            );
        }
        if moves >= 1 {
            let next = assign(&e, "guardrail", "G6", 0, "01-03", SHA3, previous("G4"));
            assert_eq!(next.0, 201, "{next:?}");
        }
        if moves == 2 {
            let dep = assign(&e, "development", "D2", 0, "01-02", SHA2, previous("D1"));
            assert_eq!(dep.0, 201, "{dep:?}");
            r19_branch(&e, "later-ref", SHA2);
        }
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base = None;
    }
}

```

</details>
