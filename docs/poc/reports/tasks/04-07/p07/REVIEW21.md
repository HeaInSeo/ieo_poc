# 04-07 · PR #140 제21차 반려 교정

2026-12-21 KST. [직전 교정](REVIEW20.md) `c5868c3e76d19646ffe244b554cc70077f458df1`의 독립 검토 원본 SHA-256은 `b983a374b3f7f04de88644b6e6996a7e1077a7b4987e4fcf33d657fc5cc0dd0b`이다. 추가 승인한 교정 1회로 R21-1~6을 함께 처리했다. 코드·계약·시험은 `57703f93bddb25843b73b4f4ae99532e57963d66`에 고정했다. 보고서와 원장까지 포함한 최종 SHA에 독립 검토 1회를 사용한다.

## 동일 입력으로 확인한 여섯 가지 차이

[검토 수명 주기](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)와 [전송 경로](../../../../../../crates/ieo-coord/tests/chain_e2e.rs) 시험은 전후에 각각 같은 소스로 빌드했다. 격리 PostgreSQL 17, 실제 코디네이터 HTTP, 로컬 Git 및 모의 GitHub 수신기, supervisor와 모의 실행기를 사용했다. [교정 전](evidence/review21-before.txt) 신규 6건이 모두 실패했다. [교정 후](evidence/review21-after.txt) 두 시험 대상은 각각 85건과 13건을 통과했다.

| 지적 | 교정 전 | 교정 후와 대조 조건 |
| --- | --- | --- |
| R21-1 교정본의 보고 순서 | 직전 검토의 SHA 이탈 때문에 차기 세대의 후속 반려가 preserved_late로 처리되고 앞선 승인 요청은 201 | 차기 세대의 보고는 순서대로 보존하고 정식 제출 전 판정은 계속 제한한다. 배정 순서 교환과 같은 보고의 개정도 확인했다. 제출 뒤 옛 보고에 기댄 승인은 409, 최신 반려는 기록되고 병합 의도·요청은 각 0건이다. |
| R21-2 선발급 검토 권한 | 개발 배정이 A→B→A로 바뀐 뒤 옛 검토 제출 201 | PR을 연 경우와 열기 전 모두 옛 제출 409, 판정 기여 없음. 이탈 없이 A를 유지한 대조는 각각 201이다. |
| R21-3 기존 DB의 PR 브랜치 | 기존 승인 뒤 재발급에서 ref가 빠지면 원 브랜치 이탈 기록 0건 | 새 배정을 받기 전에 기존 이력에서 최초 연결을 복원한다. ref 생략·다른 ref 모두 원 브랜치 이탈 1건, 이탈 없는 대조는 0건이다. 재기동 뒤 연결 기록은 각각 1건이다. |
| R21-4 폐기된 세대의 전송 | PR을 열기 전에도 폐기된 검토자에게 201, 실행과 전송 기록 각각 1건 | 접수와 전송 직전 검사에서 세대 유효성을 요구한다. 옛 요청은 409, 실행·전송 각 0건. 후임은 201, 같은 요청 재조회는 200, 시작·종료 각 1건이다. |
| R21-5 네 번째 일반 검토 만료 | 마지막 세대가 인수하지 않고 검토가 끝나도 독립 작업은 409 | 마지막 실제 세션 종료부터 중간 세대의 인수 여부, 실제 대체의 만료 근거, 최종 중단과 권한 회수를 확인한다. 재기동 후 전송 없음·미수락 확정은 각각 201이다. 수락·미확정·영수증 누락·변조는 모두 409다. |
| R21-6 대체 배정 거부 | 개발 SHA 이탈 및 복귀 뒤 대체 예약 실패 409가 단일 오류 객체로 반환됨 | 두 경우 모두 재기동 전후 RejectionList와 REVIEW_HEAD_MISMATCH를 반환한다. 네 응답은 계약에 맞고 거부로 배정 수·대체 횟수는 늘지 않는다. |

## 기존 DB 전환 대조

격리한 `main` `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7` 사본의 `crates/ieo-coord/tests/legacy_seed.rs`에 아래 시험을 추가해 기존 HTTP 경로로 승인을 만들었다. 일회용 시험 PostgreSQL에서만 실행한 뒤 출력한 DB 이름을 같은 서버의 `IEO_TEST_P07_LEGACY_TEMPLATE`으로 전달했다. 전후 각 시험은 독립된 DB 사본을 사용했다. 아래 소스와 실행 파일, 승인 기록의 지문은 [회귀 색인](evidence/review21-regression.json)에 남겼다. 이 환경 변수를 생략하는 CI 경로도 별도로 6/6 통과했다. 이 경우 시험 트리거로 옛 이력 형태를 구성한다.

```rust
mod common;
use common::*;
use serde_json::json;

#[test]
fn legacy_approval(){
    let mut e=start().unwrap();
    ready_sprint(&e,4);
    let got=e.post("assigner","/v0/coordinator/assignments",&json!({
      "repo_id":"repo-a","role":"development","assignment_id":"D1","generation":0,
      "sprint_id":"POC-01","sprint_revision":5,"task_id":"01-01","target_sha":SHA1,
      "expected_current":null,"branch_ref":"refs/heads/p07"}));
    assert_eq!(got.0,201,"{got:?}");
    assert_eq!(assign(&e,"guardrail","G1",0,"01-01",SHA1,json!(null)).0,201);
    let path="/v0/coordinator/review-transitions";
    let mut submit=json!({"repo_id":"repo-a","sprint_id":"POC-01","task_id":"01-01",
       "pull_request":7,"assignment_id":"G1","generation":0,"event_id":"submitted","action":"submit","head_sha":SHA1});
    assert_eq!(e.post("assigner",path,&submit).0,201);
    assert_eq!(e.post("gr-a","/v0/agent/reports",&report("guardrail","claim-legacy","G1",0,"01-01",SHA1)).0,202);
    submit["event_id"]=json!("legacy");
    submit["action"]=json!("approve");
    submit["report_id"]=json!("claim-legacy");
    submit["report_revision"]=json!(1);
    let got=e.post("assigner",path,&submit);
    assert_eq!(got.1["approved_head"],SHA1,"{got:?}");
    assert_eq!(e.db().query_one("SELECT count(*) FROM history WHERE action='review.branch_bound'",&[]).unwrap().get::<_,i64>(0),0);
    println!("LEGACY_DB={} APPROVED", e.dbname);
    e.base=None;
}
```

## 409 응답 대조

저장소 루트에서 PyYAML과 jsonschema가 있는 Python으로 실행한다. 교정 전 네 본문은 모두 부적합하고 교정 후 네 본문은 모두 적합하다. 교정 후 각 본문에서 코드 변경, 추가 필드, 필수 필드 누락을 따로 주입한 12건은 모두 부적합하다.

```python
from pathlib import Path
folder = Path("docs/poc/reports/tasks/04-07/p07/evidence")
import json, re, yaml
from jsonschema import Draft202012Validator
doc = yaml.safe_load(Path("contracts/ieo-api-v0.openapi.yaml").read_text())
ref = doc["paths"]["/v0/coordinator/assignments"]["post"]["responses"]["409"]["$ref"]
assert ref == "#/components/responses/Rejected"
schema = doc["components"]["responses"]["Rejected"]["content"]["application/json"]["schema"]
assert schema["$ref"] == "#/components/schemas/RejectionList"
validator = Draft202012Validator({"components":doc["components"], **schema})
for phase in ("before","after"):
    raw = (folder / f"review21-{phase}.txt").read_text()
    rows = re.findall(r"P07 R21-6 return_to_a=(true|false) (\{.*\})",raw)
    assert [r[0] for r in rows] == ["false","false","true","true"]
    for _, line in rows:
        body = json.loads(line)
        assert validator.is_valid(body) == (phase=="after")
        if phase=="after":
            item, = body["rejections"]
            assert item["code"] == "REVIEW_HEAD_MISMATCH"
            for bad in (dict(item, code="INVALID_ENUM"), dict(item, extra=0),
                        {k:v for k,v in item.items() if k != "field"}):
                assert not validator.is_valid({"rejections":[bad]})
    print(phase, len(rows), "OK")
```

## 회귀와 범위

첫 집중 시험에서 R21-2의 부가 확인에 길이 7인 요청 ID를 사용해 400이 반환됐다. 시험 ID를 바로잡고 두 버전을 다시 빌드했다. 이전 기록의 지문은 보존하고 최종 집계에서 제외했다. [회귀 색인](evidence/review21-regression.json)은 변경 파일 6개의 해시와 전후 실행 파일·원본 기록의 해시, 시험 이름과 별도 대조를 포함한다.

최종 코디네이터 통합 시험 17개 대상 244건과 단위 14건이 통과했다. 기존 X-06 전용 kind 2건은 제외했다. 시험 프로세스의 umask는 022다. Rust 형식 검사와 Clippy 경고 오류 처리, OpenAPI 문서 검증도 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 교정 전 실패와 교정 후 결과를 추가해 37건을 보존했다.

교정 시험 중 GitHub 쓰기와 시험 역할 모델 전송은 각각 0건이다. 시험 PR #4의 독립 승인과 후속 검증은 별도다. T08 A2는 과거 실행과 잔여량이 미확정이므로 HOLD=NO_RETRY를 유지한다. 04-07 최종 수용과 04-08 착수는 보류한다.
