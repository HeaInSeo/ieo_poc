# 04-07 · PR #140 제20차 반려 교정

2026-12-21 KST. [직전 교정](REVIEW19.md) `357538eb8ea7e9f0b493916efde939a33408eafa`에 대한 독립 검토 원본의 SHA-256은 `cd5bdb1f577f730293727bb2eb85ee442aefcead86a0d4cdb97e6917a1497946`이다. 사용자가 승인한 교정 1회에 R20-1~6과 관련 상태 전이 조합을 반영했다. 코드·계약·시험을 `0d32a6f59693dd57241106ac4b348b814e538852`에 고정했다. 이 보고서와 원장을 포함한 최종 SHA의 전체 변경에 독립 검토 1회를 사용한다.

## 실패 재현과 교정 결과

[동일한 시험 파일](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)로 두 버전을 따로 빌드했다. 격리 PostgreSQL 17, HTTP, 로컬 Git 저장소와 모의 GitHub 수신기를 사용했다. [교정 전](evidence/review20-before.txt) 6건의 실패를 재현했고, [교정 후](evidence/review20-after.txt)에는 신규 6건을 포함한 검토 수명 주기 시험 80건이 통과했다.

| 지적 | 교정 전 관측 | 교정 후 대조 |
| --- | --- | --- |
| R20-1 · 동일 SHA 관측 | 늦게 접수된 최신 반려가 preserved_late로 분류돼 이전 승인이 201이었다. | PR 개시 전후와 동일 보고 ID의 새 revision·별도 보고 ID의 조합 4건에서 최신 반려가 현재 판정에 포함됐다. 이전 승인 적용은 모두 409다. 실제 이탈에 따른 선발급 세대 정지는 유지한다. |
| R20-2 · push 직전 관측 | 쓰기 전 다른 SHA를 읽어도 성공한 push가 원래 SHA로 돌아오면 옛 제출이 201이고 옛 보고가 유효했다. | [쓰기 경로](../../../../../../crates/ieo-coord/src/github_write.rs)에서 조회한 SHA와 반영된 SHA를 차례로 기록한다. 재기동 후 이탈이 있으면 옛 제출·승인은 409이고 신규 세대의 보고로 승인됐다. 이탈이 없는 대조는 기존 제출 201이다. |
| R20-3 · 개발자 재배정 | 새 배정에서 브랜치를 생략하자 원래 PR 브랜치의 이탈 기록이 0건이었다. | PR의 첫 명시적 브랜치를 유지한다. 새 배정에서 생략하거나 다른 ref를 지정해도 원래 브랜치 이탈과 복귀 시 이탈 기록은 1건이고, 원래 ref 복원과 재기동 뒤 옛 승인 병합 의도와 원격 요청은 0건이다. 무관한 ref만 움직인 두 대조는 이탈 0건이다. 실제 쓰기에는 현 배정의 명시적 ref 일치를 요구한다. |
| R20-4 · 선발급 세대 정지 | 종료 체크포인트를 인계받고도 첫 제출 전 정지되면 미전송이어도 다음 세대가 409였다. | [검토 저장소](../../../../../../crates/ieo-coord/src/review_store.rs)에서 직전 세대와 정지, 최초 인계의 순번·지문, 인수와 전송 결과를 확인한다. 미전송·미수락 확정 시 신규 배정 201이다. 미확정·결과 누락·수락·지문 변경·정지되지 않은 세대에서는 모두 409다. |
| R20-5 · 교정과 대체 연속 만료 | 첫 세대의 정상 종료 후 두 세대가 미인수 만료되면 독립 작업도 409였다. | 마지막 종료 뒤 모든 세대의 발급·인수·전송과 최종 중단·권한 회수를 대조한다. 미전송·미수락 확정은 독립 배정 201, 재조회 200, 신규 인수 201이다. 두 세대에 나눠 넣은 미확정·수락·결과 누락은 409다. 원 작업의 추가 배정은 409이고 대체는 1건으로 유지된다. |
| R20-6 · 409 본문 | 배정·재현·체크포인트 모두 최상위 code와 message를 반환했다. | [API 계약](../../../../../../contracts/ieo-api-v0.openapi.yaml)의 RejectionList를 사용한다. 배정은 REVIEW_HEAD_MISMATCH, 나머지 두 경로는 STALE_ASSIGNMENT다. 미등록 코드·추가 필드·필수 필드 누락·빈 목록 대조는 세 경로에서 12건 모두 거부된다. |

## 409 계약 재검사

저장소 루트에서 PyYAML과 jsonschema가 있는 Python으로 실행한다. 같은 교정 후 계약으로 양쪽 응답을 읽는다. 교정 전은 모두 부적합, 교정 후는 모두 적합해야 한다.

```python
from pathlib import Path
folder = Path("docs/poc/reports/tasks/04-07/p07/evidence")
import json, re, yaml
from jsonschema import Draft202012Validator

doc = yaml.safe_load(Path("contracts/ieo-api-v0.openapi.yaml").read_text())
paths = ["/v0/coordinator/assignments", "/v0/agent/repro-requests",
         "/v0/repos/{repo_id}/roles/{role}/checkpoints"]
expected = {p.rsplit("/", 1)[1]: p for p in paths}
for phase in ["before", "after"]:
    log = (folder / f"review20-{phase}.txt").read_text()
    rows = re.findall(r"P07 R20-6 ([\w-]+) (\{.*\})", log)
    assert len(rows) == 3 and set(dict(rows)) == set(expected)
    for name, raw in rows:
        ref = doc["paths"][expected[name]]["post"]["responses"]["409"]["$ref"]
        assert ref == "#/components/responses/Rejected"
        schema = doc["components"]["responses"]["Rejected"]["content"]["application/json"]["schema"]
        assert schema["$ref"] == "#/components/schemas/RejectionList"
        validator = Draft202012Validator({"components": doc["components"], **schema})
        body = json.loads(raw)
        assert validator.is_valid(body) == (phase == "after")
        if phase == "after":
            item, = body["rejections"]
            assert item["code"] == ("REVIEW_HEAD_MISMATCH" if name == "assignments" else "STALE_ASSIGNMENT")
            for bad in [dict(item, code="UNDECLARED_ERROR"), dict(item, extra=True),
                        {k:v for k,v in item.items() if k != "field"}]:
                assert not validator.is_valid({"rejections": [bad]})
            assert not validator.is_valid({"rejections": []})
        print(phase, name, "OK")
```

## 전체 회귀와 보존 범위

[회귀 색인](evidence/review20-regression.json)에 변경한 파일 5개, 전후 실행 파일, 원본 기록의 지문과 시험 이름을 남겼다. 첫 집중 시험에서 R20-5의 독립 개발 배정이 이전 세대를 D1/1 대신 D1/0으로 지정해 실패했다. 시험 입력을 바로잡고 기준 커밋에서도 재현을 다시 확인했다. 이후 전체 회귀에서 새 브랜치 연결 기록만으로 ref를 생략한 로컬 교정 배정까지 거부해 기존 인계 시험 두 건이 실패했다. 원격 관측이 없을 때 로컬 검토를 허용하도록 수정했다. 두 중간 결과는 지문을 보존하고 통과 집계에서 제외했다.

최종 빌드에서 통합 시험 17개 대상 238건과 단위 14건이 통과했다. X-06 전용 kind 시험 2건은 제외했다. 시험 프로세스 umask는 022다. Rust 형식 검사, Clippy 경고 오류 처리, OpenAPI 문서 검증도 통과했다. [P07 결과 색인](../../../../progress/RESULTS.md)에 교정 전 실패와 통과를 추가해 총 35건을 보존했다.

이 교정 중 GitHub 쓰기와 시험 역할 모델 전송은 각 0건이다. 시험 PR #4의 독립 승인과 후속 검증은 별도다. T08 A2는 과거 실행과 잔여량 미확정으로 HOLD=NO_RETRY다. 04-07 최종 수용과 04-08 착수는 보류한다.
