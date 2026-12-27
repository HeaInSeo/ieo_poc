# 04-07 · PR #140 구버전 외부 수용의 PR별 재승인 판정

2026-12-26 KST. [제61차 후보](REVIEW61.md) `fec13db673a3d52f51bfed6d07e04911318f9e42`에 대한 독립 판정은 REQUEST_CHANGES였다. 원본 SHA-256은 `de7afd974de7aa27b9e956cd784c7453382b0a50dc751ca0774f7233880e5210`, 인계 커밋은 `166661d6398a6f84bd8028e9af5120a8d8451a9e`이다. R61-1에 한해 [대조표](R62-MATRIX.md)를 고정하고 승인된 교정 1/1을 사용했다. 제46차 이후 교정 3/3, R48~R60 추가 교정 각 1/1, 독립 검토 4/4와 R50~R60 추가 검토 각 1/1을 보존했다. 이 기록을 포함한 동결 후보로 제62차 독립 검토 1회를 요청한다.

## 원인과 변경

내부 검토 전이가 없는 구버전 작업에서 외부 증거로 PR 7을 수용하고 Guardrail을 독립 작업으로 이관했다. 같은 SHA에서 PR 8을 처음 수용하기 전에 peer의 승인, q의 이의와 해소가 차례로 기록됐다. 필수 검사가 설정된 저장소의 G1은 두 번째 판정에서 실제 사용한 병합과 승인으로 PR 8을 복원했다. 그러나 재승인 기준을 계산할 때 검사 정책이 빠져 있어 이전 PR 7의 수용까지 PR 8의 이력으로 간주했다. 이 때문에 유효한 peer 승인이 제외돼 정상 종속 배정이 거절됐다.

[구현](../../../../../../crates/ieo-coord/src/schema.sql) `47e0760d82012ce4daf1acaed19ef0119a6db4e2`에서 `review_support_at`은 기록된 검사 정책과 이관 시 고정한 정책을 우선한다. 명시적인 false도 보존한다. 두 값이 없는 구버전 판정에서만 G1이 복원한 외부 PR의 범위를 재승인 판단에 전달한다. `review_renewal_floor`는 과거 판정의 원래 입력에서 다른 PR 귀속이 확실할 때만 그 수용을 제외한다. 현행 SHA 범위의 판정이나 내부 PR 번호만으로 이 예외를 부여하지 않는다.

내부 전이가 없는 외부 판정에 복원 대기를 추가하지 않았다. 구버전의 원본과 인용 입력을 유지하고 G1의 기존 PR 조회를 사용했다. 내부 검토에 대한 복원 대기와 G3가 신규 외부 판정에서 전체 병합 증거의 일치를 요구하는 조건은 변경하지 않았다.

## 격리 HTTP·PostgreSQL 17 시험

[교정 전](evidence/review62-before.txt) · [교정 후](evidence/review62-after.txt) · [회귀 색인](evidence/review62-regression.json) · [시험 코드](../../../../../../crates/ieo-coord/tests/review_lifecycle/r58.rs)

`p07_r62_1_legacy_external_pr_scope_survives_handoff_and_restart`에서 각 사례는 G1/0의 인계 전후에 각각 수용된 외부 판정 두 건으로 시작한다. 01-01을 선행 조건으로 하는 01-02의 개발 D2/0을 요청한다. 구버전 DB 직접 이관과 단독 이관 후 서비스 기동을 각각 실행했다. 두 경로에서 아래 결과가 같았다.

| 사례 | 인용 PR | 필수 검사 | 최초 / 재기동 후 | 새 승인만 추가 | 새 수용 / 재기동 후 |
| --- | --- | --- | --- | --- | --- |
| DIFF 교정 전 | 7·8 | 설정 | 409 / 409 | 해당 없음 | 해당 없음 |
| DIFF 교정 후 | 7·8 | 설정 | 201 / 200 | 해당 없음 | 해당 없음 |
| DIFF 승인 철회 | 7·8 | 설정 | 409 / 409 | 해당 없음 | 해당 없음 |
| SAME | 7·7 | 설정 및 미설정 | 409 / 409 | 409 | 201 / 200 |
| DIFF | 7·8 | 미설정 | 409 / 409 | 409 | 201 / 200 |
| CLEAR 이의 없음 | 7·8 | 설정 및 미설정 | 201 / 200 | 해당 없음 | 해당 없음 |

교정 전 DIFF의 정상 진행 경로는 두 기동 순서에서 재기동 전후 모두 `PREREQUISITE_UNMET`이었다. 교정 후 차단 중 배정과 시도는 각각 0건이며, 진행한 경우 재기동과 재조회 뒤에도 각각 한 건이다. 두 원 판정과 해당 이력 행의 전체 JSON, 인용된 승인, 복원된 PR, 내부 전이 0건을 확인했다. 철회 대조에서 PR 8의 유일 승인을 철회하면 PR 7의 승인으로 진행할 수 없었다.

main에서 생성한 이전 DB와 CI용 단일 체크아웃에서 각각 집중 시험은 교정 전 0/1, 교정 후 1/1이다. 단일 체크아웃에서는 별도 DB에서 구버전 판정 형태를 구성했다. 구버전과 같이 두 번째 수용을 만들기 위해 J1의 원장 작업명을 일시 변경하고 J2 직후 복원한 뒤 이관 전 기준을 기록했다. 전체 회귀에서는 main의 원본 API가 기록한 판정과 이력을 사용했다. R60-1의 이관 후 첫 PR 연결에서 복원 대기 0건, R58의 실제 미복원 작업 대기를 포함한 기존 관측 1,099개가 일치했다. 두 집중 시험과 전체 회귀의 신규 관측 34개를 각 줄의 `P07 R62-`부터 끝까지 바이트순 정렬해 각 줄에 LF를 붙인 SHA-256은 `b66d31a52aed5f7ab1d600e37c07e17758791c9b082e03003349486d67c086f1`이다.

통합 398건과 단위 14건, 서식, Clippy, OpenAPI를 확인했다. [X-06 테스트 서버 실측](https://github.com/HeaInSeo/ieo_poc/tree/test/x06-server-20261226/docs/poc/reports/extra/X-06)은 다른 기준 SHA여서 이번 후보의 제외 두 건과 분리했다. [원장](../../../../progress/RESULTS.md)에 이번 교정 전후의 결과를 연결했다. 이번 격리 시험의 실제 역할 전송과 GitHub 쓰기는 0건이다. 시험 PR #4 및 T08 A2 보류를 유지한다. 별도 평가 전 접근 분리를 다시 확인한다. 04-08은 전체 04-07 수용 뒤 착수한다.

## 이전 DB 생성기

main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7`의 격리 작업 사본에 [R61 생성기](REVIEW61.md)의 162개 사례를 보존했다. 제61차 반려 뒤 별도 사본에서 관측한 DIFF, SAME, CLEAR 세 DB를 생성하는 아래 시험을 그대로 사용했다. `crates/ieo-coord/tests/legacy_seed.rs`의 기존 SHA-256은 `11e2c4b022a6fee3053bbd0212e24748a40ca8f4077f1a9c9d0621a25202b38a`이다. 이 파일에 빈 줄 하나와 아래 코드를 마지막 LF까지 추가한 SHA-256은 `a02907e762a4332aa565d4b9a8e83165ab778299d7be933019537108bd839b1e`이다. DB 이름은 격리 환경 변수 `IEO_TEST_P07_LEGACY_DIFF`, `IEO_TEST_P07_LEGACY_SAME`, `IEO_TEST_P07_LEGACY_CLEAR`로 전달한다.

```rust
#[test]
fn r61_diagnostic() {
    for (tag,pr) in [("DIFF",8),("SAME",7),("CLEAR",8)] {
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

        assert_eq!(transfer(&e).0,201);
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
            let res = evidence(&e, id, kind, facts);
            assert_eq!(res.0, 201, "{res:?}");
        }
    }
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
        review("x", "peer", "approved");
        if tag!="CLEAR" { review("no", "q", "changes_requested");
        review("clear", "q", "dismissed"); }
        let first = judge(&e, "J2", "01-01");

        assert_eq!(first.1["outcome"], "accepted", "{first:?}");
        println!("LEGACY_DB_{tag}={} READY", e.dbname);
        e.base=None;
    }
}
```
