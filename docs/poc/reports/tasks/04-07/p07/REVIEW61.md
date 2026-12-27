# 04-07 · PR #140 이관 이후 첫 PR 연결과 과거 수용 판정

2026-12-26 KST. [제60차 후보](REVIEW60.md) `422327a75ec20654eb24476c9073ce797a95d703`의 독립 판정은 REQUEST_CHANGES였다. 원본 SHA-256은 `6f83905d50df7d788ca4651afd19f6957aa4aff8e5c04bc973b56fd5c37a551a`, 인계 커밋은 `ab752db6c8b043342c58d4f457c440261a9470a1`이다. R60-1에 한해 [대조표](R61-MATRIX.md)를 먼저 고정하고 승인된 교정 1/1을 사용했다. 제46차 이후 교정 3/3과 R48~R59 추가 교정 각 1/1, 검토 4/4와 R50~R59 추가 검토 각 1/1을 보존했다. 이 기록을 포함한 동결 후보로 제61차 독립 검토 1회를 요청한다.

## 원인과 변경

구버전에서 같은 SHA의 PR 7을 외부 증거로 두 번 수용했을 때 내부 검토 전이가 없으면 이관 시 복원 대기는 0건이다. 종전에는 이관 후 PR 8을 처음 연결하는 순간 두 번째 수용 판정이 과거 PR 범위를 복원할 대상으로 바뀌었다. 그 결과 유효한 G1/0도 현행 인수와 재현 요청이 거부되고 대기열의 선행 요청을 예약할 수 없었다.

[구현](../../../../../../crates/ieo-coord/src/schema.sql) `ba53ba6ac2b6d96909b4574786aca875e4ff80d2`에서 `review_pending_pr_scope`는 해당 작업의 첫 전이와 판정의 원장 위치를 비교한다. 첫 전이의 `history_cut`이 판정의 `history.seq` 이상이면 이 전이는 이미 판정을 관측했다. 따라서 이 전이로 과거 판정의 복원 대기를 새로 만들지 않는다. 비교할 순번이 없는 구버전 전이는 기존 서비스의 정책 복원 절차를 유지한다. 인수와 작업자의 배정 검사, 원 판정과 원장, API 계약은 그대로 두었다.

## 격리 HTTP·PostgreSQL 17 시험

[교정 전](evidence/review61-before.txt) · [교정 후](evidence/review61-after.txt) · [회귀 색인](evidence/review61-regression.json) · [시험 코드](../../../../../../crates/ieo-coord/tests/review_lifecycle/r58.rs)

`p07_r61_1_first_pr_after_migration_keeps_external_verdicts_resolved`에서 서비스 이관 직후 대기 0건과 첫 재현 요청 202를 확인했다. 같은 SHA와 G1/0으로 새 내부 검토를 처음 제출했다. 표의 실행 키 수는 두 재현 요청을 합산한 값이다.

| 첫 연결 | 시점 | 제출 | 복원 대기 | 인수 | 새 재현 | 실행 키 |
| --- | --- | --- | --- | --- | --- | --- |
| PR 7 | 교정 전 | 201 | 0 | 201 | 202 | 2 |
| PR 8 | 교정 전 | 201 | 1 | 409 | 409 | 0 |
| PR 7 | 교정 후 | 201 | 0 | 201 | 202 | 2 |
| PR 8 | 교정 후 | 201 | 0 | 201 | 202 | 2 |

두 PR 모두 교정 뒤 작업자와 서비스 재기동 전후에 같은 요청 두 건의 재접수와 조회가 각각 200이었다. 인수는 1건이고 두 요청의 실행 키가 서로 달랐다. 예약 전이와 요청에 저장된 키를 대조해 요청별 예약이 1건임을 확인했다. 이 대조는 번들이 없는 격리 환경의 준비 실패(`runner_failed`)까지 측정한다. 실제 명령의 성공을 요구하지 않는다. 재기동 후에도 키와 결과, 두 판정과 해당 원장 행이 같았다.

구버전 DB 이관 경로와 CI용 단일 체크아웃 경로 각각 교정 전 0/1, 교정 후 1/1이었다. R57 정책 복원과 R58 작업자 선기동 대조를 포함해 기존 1,093개 관측을 재검증했다. 실제 복원 대기 중에는 해당 요청의 키가 발급되지 않았고 다른 작업은 진행했다. 집중 시험과 전체 회귀에서 신규 관측 6개를 각 줄의 `P07 R61-`부터 끝까지 바이트순 정렬하고 줄마다 LF를 붙인 SHA-256은 `0807cb5a1e240f4d54c655579f6cf46f7e2dd0c7f324b008a87ab3fef8bba868`이다.

통합 397건과 단위 14건, 서식, Clippy, OpenAPI를 확인했다. [X-06 테스트 서버 실측](https://github.com/HeaInSeo/ieo_poc/tree/test/x06-server-20261226/docs/poc/reports/extra/X-06)은 다른 기준 SHA여서 이번 후보의 제외 두 건과 분리했다. [원장](../../../../progress/RESULTS.md)에 이번 교정 전후의 P07 결과를 연결했다. 교정 검증에서 실제 역할 전송과 GitHub 쓰기는 0건이다. 시험 PR #4 및 T08 A2 보류를 유지한다. 별도 평가 전 접근 분리를 다시 확인한다. 04-08은 전체 04-07 수용 뒤 착수한다.

## 이전 DB 생성기

main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7`의 격리 작업 사본에 [R58 생성기](REVIEW58.md)의 161개 사례를 그대로 두고 아래 시험 하나를 덧붙였다. `crates/ieo-coord/tests/legacy_seed.rs`의 기존 SHA-256은 `816045e10b5cb4f97dec6b6040ad94a8948c83ce1b0e50e3c2048930e1166958`이다. 이 파일에 빈 줄 하나와 아래 코드를 마지막 LF까지 추가한 SHA-256은 `11e2c4b022a6fee3053bbd0212e24748a40ca8f4077f1a9c9d0621a25202b38a`이다. 생성한 DB 이름은 격리 시험 안에서 `IEO_TEST_P07_LEGACY_EXTERNALDOUBLE`로 전달한다.

```rust
#[test]
fn r61_external_double() {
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
    assert_eq!(judge(&e, "J2", "01-01").1["outcome"], "accepted");
    println!("LEGACY_DB_EXTERNALDOUBLE={} READY", e.dbname);
    e.base = None;
}
```
