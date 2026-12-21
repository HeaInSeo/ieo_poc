# 04-07 · PR #140 제22차 반려 교정

2026-12-22 KST. [직전 교정](REVIEW21.md) `e074c72b345161675ed3c4f4781be3508b499f95`의 독립 검토 원본 SHA-256은 `9a410373dec1af23f75764a5df57dbc5082da2ff1905934319363ad4b899b428`이다. 사용자 승인에 따라 R22-1~6을 교정 1회에 묶었다. 구현·계약·시험은 `db12935f5e79bbf0d90c918cf58ccb3a172d4420`에 고정했다. 보고서와 원장을 포함한 최종 SHA 전체를 독립 검토 1회에 제출한다.

## 여섯 가지 반례

[동일한 시험 소스](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)로 교정 전후를 따로 빌드했다. 격리 PostgreSQL 17과 코디네이터 HTTP, 로컬 Git 번들·bare 저장소와 모의 GitHub 수신기를 사용했다. [교정 전](evidence/review22-before.txt)은 6건 모두 실패했다. [교정 후](evidence/review22-after.txt)에는 아래 대조를 포함한 검토 수명 주기 91건이 통과했다.

| 항목 | 교정 전 관측 | 교정 후 대조 |
| --- | --- | --- |
| R22-1 개시 전 브랜치 | ref를 생략한 사이 A→B→A가 관측돼도 옛 검토 제출 201, 기존 보고 유효 | 같은 세대에서 ref를 생략하거나 다른 ref로 재발급해도 이전 브랜치 이탈 시 제출 409, 보고 기여 없음, 병합 의도·요청 0건. 이탈 없는 경우 201이다. 새 세대가 다른 명시적 ref에서 시작하면 이전 브랜치의 변경은 독립적이다. 생략한 채 B가 남으면 새 세대도 A의 복귀를 확인해야 한다. |
| R22-2 늦게 연결한 ref | ref 없이 PR을 연 뒤 다음 배정에 지정한 브랜치가 전환 직후 0건, 재배정 중 이탈도 0건 | 최초 개시 배정부터 처음 명시한 ref를 발급 이력 순서로 복원한다. 첫 재배정 전과 재기동 후 연결은 각각 1건이다. 이탈하면 옛 승인으로 병합할 수 없고, 이탈 없는 대조에서는 보고가 유지된다. |
| R22-3 전환 전 이탈 | 승인 후 B가 저장돼도 업그레이드 뒤 이탈 0건, 옛 보고 유효 | 검토 시작 이후의 첫 이탈을 한 번 추가한다. 전환 전 B만 저장했거나 이미 A로 돌아온 두 경우 모두 기존 승인 응답은 그대로 남고 이탈 1건, 병합 의도·요청 0건이다. 검토 시작 전의 B→A만 있는 경우에는 이탈 0건이다. |
| R22-4 다른 작업의 push | X의 검토 중 Y의 같은 PR push 200, GET과 쓰기 의도 각 1건, Git ref 변경 | X 검토 중·승인 후·다른 PR의 같은 ref 모두 Y의 push 409, GET·쓰기 의도 0건, ref 불변이다. 양쪽 인계가 완료된 대조는 push 200이다. 개시 전 허용된 push의 결과는 관련 검토자에게도 적용하며 새 검토도 관측된 B를 무시하고 A를 제출할 수 없다. |
| R22-5 선행 수용 철회 | 수용 후 반려한 검토자의 세대만 교체해도 후속 배정 201 | 반려·확인 보류 이후 무보고 세대 또는 새 승인 보고만으로는 재기동 전후 409, 배정 0건이다. 새 수용 판정 뒤 201이다. 판정 전에 이미 제외된 반려와 늦은 보고는 201, 같은 요청 재조회 200이다. |
| R22-6 미인수 최종 반려 | 세 번째 실제 인수와 종료 뒤 미전송 네 번째 반려가 독립 작업 인계를 409로 차단 | 이전 종료 기록부터 마지막 반려까지 모든 세대와 전송 결과를 확인한다. 전송 없음·미수락 확정은 독립 배정 201, 재조회 200, 종료 지문 인계 1건이다. 수락 후 미인수·결과 불명·영수증 누락·변조·의존 작업은 409다. 체크포인트가 전혀 없는 대조도 수락·미확정·영수증 누락 시 409다. |

## 기존 DB와 CI 대조

`main` `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7` 격리 사본의 `crates/ieo-coord/tests/legacy_seed.rs`에 아래 소스를 추가해 별도 빌드했다. 일회용 PostgreSQL에서만 실행했다. HTTP로 승인한 다섯 DB의 이름을 각각 같은 서버에서 `IEO_TEST_P07_LEGACY_〈모드〉`로 전달했다. BASE는 기존 R21의 `IEO_TEST_P07_LEGACY_TEMPLATE`에도 연결했다. LATE는 뒤늦은 연결, AFTER는 승인 후 B, RETURN은 승인 후 B→A, BEFORE는 검토 시작 전 B→A다. 각 시험은 DB 사본을 독립적으로 생성한다. DB 이름과 접속 정보는 공개 자료에 포함하지 않는다.

환경 변수를 생략한 CI용 대조도 별도로 6/6 통과했다. 이 경로는 새 연결 기록을 시험 트리거로 억제하고 기존 형식의 관측을 구성한다. 두 실행의 결과를 중복 집계하지 않았다.

```rust
mod common;
use common::*;
use serde_json::json;

#[test]
fn legacy_approval() {
 for mode in ["BASE","LATE","AFTER","BEFORE","RETURN"] {
    let mut e=start().unwrap();
    ready_sprint(&e,4);
    let path="/v0/coordinator/review-transitions";
    let mut submit=json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
       "pull_request":7,"assignment_id":"G1","generation":0,"event_id":"submitted","action":"submit","head_sha":SHA1});
    let late=mode=="LATE";
    if late {
        assert_eq!(assign(&e,"development","D1",0,"01-01",SHA1,json!(null)).0,201);
        let mut open=submit.clone();
        open["action"]=json!("open");
        open["assignment_id"]=json!("D1");
        open["event_id"]=json!("opened");
        let got=e.post("assigner",path,&open);
        assert_eq!(got.0,201,"{got:?}");
    }
    let previous=if late {json!({"assignment_id":"D1","generation":0})}else{json!(null)};
    let got=e.post("assigner","/v0/coordinator/assignments",&json!({
      "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":u64::from(late),
      "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
      "expected_current":previous,"branch_ref":"refs/heads/p07"}));
    assert_eq!(got.0,201,"{got:?}");
    let branch=|id:&str,sha:&str| assert_eq!(evidence(&e,id,"branch_head",
        json!({"sha":sha,"ref":"refs/heads/p07","source_ref":id})).0,201);
    if mode=="BEFORE" {branch("old",SHA2);branch("current",SHA1);}
    assert_eq!(assign(&e,"guardrail","G1",0,"01-01",SHA1,json!(null)).0,201);
    assert_eq!(e.post("assigner",path,&submit).0,201);
    assert_eq!(e.post("gr-a","/v0/agent/reports",&report("guardrail","claim-legacy","G1",0,"01-01",SHA1)).0,202);
    submit["event_id"]=json!("legacy");
    submit["action"]=json!("approve");
    submit["report_id"]=json!("claim-legacy");
    submit["report_revision"]=json!(1);
    let got=e.post("assigner",path,&submit);
    assert_eq!(got.1["approved_head"],SHA1,"{got:?}");
    if matches!(mode,"AFTER"|"RETURN"){branch("legacy-away",SHA2);}
    if mode=="RETURN"{branch("returned",SHA1);}
    assert_eq!(e.db().query_one("SELECT count(*) FROM history WHERE action='review.branch_bound'",&[]).unwrap().get::<_,i64>(0),0);
    println!("LEGACY_DB_{mode}={} APPROVED", e.dbname);
    e.base=None;
 }
}
```

## 검증과 기록 범위

[회귀 색인](evidence/review22-regression.json)은 소스 6개와 대상별 시험 이름, 실행 파일, 원본 로그, 기존 DB 생성기와 별도 대조의 지문을 보존한다. 첫 준비에서 Cargo가 기존 사본의 빌드를 재사용해 기존 DB에 없어야 할 연결이 발견됐다. 최초 준비 로그는 재실행으로 덮어써져 빌드 재사용 여부는 Cargo 메타데이터로 확인했다. 그 결과를 제외하고 버전을 바꿀 때마다 해당 패키지를 정리한 뒤 새 빌드와 소스 경로를 확인했다. 첫 집중 시험의 부가 병합 확인은 PR 개시 전이라 409의 사유가 PR 미연결이었다. 옛 제출이 거부된 뒤 PR을 명시적으로 열어 병합 거부까지 대조했다. 중간 시험은 별도로 보존하고 최종 소스로 전후를 재실행했다.

코디네이터 통합 시험 17개 대상 250건과 단위 14건이 통과했다. 기존 X-06 전용 kind 2건은 제외했다. 시험 프로세스 umask는 022다. Rust 형식 검사, Clippy 경고 오류 처리와 OpenAPI 문서 검증도 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 교정 전 실패와 교정 후 통과를 추가해 39건을 보존했다.

이번 격리 시험의 GitHub 쓰기와 시험 역할 모델 전송은 각 0건이다. 시험 PR #4의 독립 승인과 후속 검증은 별도다. T08 A2는 과거 실행과 잔여량 미확정으로 HOLD=NO_RETRY를 유지한다. 04-07 최종 수용과 04-08 착수는 보류한다.
