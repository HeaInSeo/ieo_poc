# 04-07 · PR #140 제32차 반려 교정

2026-12-23 KST. [제31차 교정](REVIEW31.md)을 포함한 `abf5cf6482b8da493cadbab59d63c9a5712edf44`의 제32차 독립 검토에서 P1 1건과 P2 4건이 지적됐다. 인계 커밋 `be9883f0439fcf81af2aaf6c1b803bd257baa600`에 보존한 검토 원본의 SHA-256은 `758a7ec9335882e21d28e11539bad7f4b313625aaaf58bbb8ff75387624685e6`다. 사용자가 승인한 한 번의 교정에 다섯 항목을 묶었다. 코드·계약·시험 커밋은 `200d9208365cddeb86ac6e5c0cc4a7163f68b4a5`이다.

## 격리 재현과 판정

[동일한 시험 소스](../../../../../../crates/ieo-coord/tests/review_lifecycle/r32.rs)를 교정 전후 각각 빌드했다. 격리 PostgreSQL 17에서 코디네이터 HTTP와 로컬 모의 GitHub를 사용했다. [교정 전](evidence/review32-before.txt)에는 5건 모두 실패했다. [교정 후](evidence/review32-after.txt)에는 이 5건을 포함한 검토 흐름 154건이 통과했다.

| 사례 | 교정 전 | 교정 후 |
| --- | --- | --- |
| R32-1 · 최초 연결 전 이탈 | 이전 브랜치에서 A → B → A가 기록됐지만 옛 보고가 유효했다. 재현 202, 수용, 모의 병합 200, 호출 2건이었다. | 첫 명시적 브랜치 발급이 잠금을 기다린 경우 원장 순번으로 복원한다. 두 번 기동해 이탈·위반 각 1건, 보고 기여 없음, 재현 409, 수용 불가, 병합 409, 쓰기 의도와 원격 호출 각 0건을 확인했다. 연결 이후 이전 브랜치만 변경한 대조는 승인과 수용을 유지했다. |
| R32-2 · 재판정 후 양쪽 인계 | 같은 SHA를 다시 수용하면 최초 인계 뒤 변경을 잘못 반영해 위반 1건과 종속 발급 409가 발생했다. | 양쪽 인계가 끝났을 때의 판정으로 관측 종료점을 정한다. 외부 이의, 해제, 새 승인 직후까지 발급을 거부했다. 재수용 전후에 각각 브랜치를 재사용하고 두 번 재기동해 최초 인계 순번 유지, 이탈·위반 각 0건, 종속 발급 201과 재조회 200을 확인했다. 기존 검토자의 보고에는 효력이 없다. |
| R32-3 · 인계 뒤 수집 | 인계 전에 요청하고 인계 뒤 기록한 브랜치 수집 때문에 같은 저장소와 다른 저장소의 종속 발급이 모두 409였다. | 선행 조건의 현재 SHA 대조에도 관측 영수증의 원장 순번을 적용한다. 두 저장소 모두 발급 201과 재조회 200, 이탈·위반 각 0건이었다. 인계 전 이탈은 기존 R27-3 대조에서 차단했다. |
| R32-4 · 무효화와 미사용 제안 | 네 번째 검토를 명시적으로 무효화한 뒤 실제 인수가 종료됐어도 독립 배정 409였다. | 기존 head_changed와 invalidate 두 형태에서 실제 검토자와 미사용 제안을 구별했다. 종료와 미인수가 확인되면 발급 201, 재조회 200, 인계 1건이다. 미종료, 결과 누락·미확정, 수락 후 미인수는 409다. 중단 결정과 통지는 각 1건, 원래 응답과 네 회차를 보존하고 다섯 번째 검토는 차단했다. |
| R32-5 · 별도 전송 없이 교정안 수용 | 마지막 실제 인수와 최종 발급의 세대가 달라 독립 배정이 409였다. | 수용 근거와 마지막 정상 종료 이후의 발급·전송·인수를 대조했다. 조건 일치 시 새 배정 201, 재조회 200, 종료 순번 6과 지문 연결 1건, 별도 인수 1건이다. 결과 누락·미확정, 수락 후 미인수, 승인 철회는 409와 인계 0건이다. |

## 증거와 재현 방법

[회귀 색인](evidence/review32-regression.json)에 소스와 실행 파일, 원본 로그와 로컬 보관본 지문을 기록했다. 기준 main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7`의 사본에 아래 시험 소스를 `crates/ieo-coord/tests/legacy_seed.rs`로 추가했다. 이전 버전에서 만든 DB 72개를 `IEO_TEST_P07_LEGACY_〈모드〉`로 전달하고 BASE는 `IEO_TEST_P07_LEGACY_TEMPLATE`에도 지정했다. 이전 65개에 WAITBIND, AFTERBIND, BOTHMOVED, WAITMOVE, INVALIDEND, INVALIDRUN, ACCEPTIDLE을 추가했다. 두 잠금 시험은 실제 DB 대기를 확인한 다음 반대쪽 기록을 먼저 확정했다. CI 방식에서는 같은 시험에 단일 체크아웃으로 복원한 이전 행을 사용했다.

두 방식에서 각각 교정 전 5건 실패, 교정 후 5건 통과를 확인했다. 두 단독 시험과 전체 회귀에서 `P07 R32-`부터 줄 끝까지 추출해 바이트순으로 정렬하고 줄마다 LF를 붙였다. 관측 62개의 SHA-256은 모두 `c359f61ebbfa826ac7fa410b36ecb2de87ca2adb6bd7006d6423a6744908d1ff`이다. R28~31의 관측 245개도 기존 지문과 일치했다.

초기 환경 예행에서 이전 버전의 Cargo 산출물이 재사용됐고 컨테이너의 Git 실행 경로가 누락됐다. 패키지를 분리해 다시 빌드하고 읽기 전용 도구 경로를 연결했다. 첫 대조에서 8바이트 미만의 재현 요청 ID로 400이 발생해 유효한 ID로 고정한 뒤 양쪽을 다시 시험했다. 서비스 예행의 실행 파일과 Python 경로도 교정해 종료·전달 6건을 확인했다. 이 예행은 통과 수에서 제외하고 별도 보존했다.

전체 회귀는 통합 313건, 단위 14건 통과다. 별도 kind 환경을 요구하는 X-06 2건은 제외했다. Rust 형식, Clippy와 OpenAPI 검사도 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 교정 전 실패와 교정 후 통과를 따로 남겼다.

04-07 부분 검증이다. 실제 GitHub 쓰기와 시험 역할 모델 호출은 모두 0건이다. 시험 PR #4는 독립 승인 대기다. T08 A2는 과거 실행과 잔여량 미확정으로 재전송을 보류한다. 보고서와 원장을 포함한 최종 SHA의 독립 검토 1회가 남았다.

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
```

</details>
