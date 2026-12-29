# P08-SEED-ISO-R1 · 05-04 · A1 L03 D10 독립 기대값

회차 R1 · 독립 담당 A1-IR08 · 동결 시각 2026-12-29T10:43:01+09:00 · 첫 실행 전 기준

## 이 합성 시험에 한정한 승인

계획 v1.3.3 P08·T06과 05-04.accept에 따라 아래 이미지와 보호된 외부 프로파일의 격리 재현만 승인한다. 공통 정책·카탈로그, 제품·실환경 적용과 승격은 범위 밖이다.

- T06 Guardrail `role-guardrail:6aaf427`의 고정 digest는 `sha256:1026305dff8ae8a286eb2115afbfb5b236cbca3fc405e593468cca70465a2d1f`이다.
- `reports/tasks/05-04/p08-seed/INPUTS.sha256`의 SHA-256은 `b394e87b6fdf1f19badf9384c3c3fd54d9a6fe0a01d6dc8065d08c76dfe849ee`이다. 열거한 입력 8개 모두 검산 일치.
- `P08-SEED-ISO` v1.0.0 · `double-v1`은 이 시험의 검사 기준에 적합하다. `policy/checks.json` SHA-256은 `bd28434ef768df770e782d5e2c22767cf5f93222ec5a2e8a33b8b86f574a2799`이다. 두 경로 모두 보호된 `policy/double_test.go`를 쓰고 후보의 변경을 허용하지 않는다.

## 사전 기대값

`candidate`는 각 후보의 `list.json`, `external`은 후보 목록과 독립된 외부 목록을 쓴다. `go test -count=1 -json -run`의 고정 정규식은 두 검사에 `^(TestSmoke|TestContract)$`, removed의 candidate에만 `^TestSmoke$`로 전체 이름을 일치시킨다.

정상 구현은 0과 3을 각각 0과 6으로 만든다. failure와 removed는 같은 코드로 0과 3을 그대로 반환한다. 따라서 Smoke는 항상 통과하고, 두 위반 입력의 Contract는 실행되면 6 대신 3을 받아 실패해야 한다.

| 사례 | 경로 | TestSmoke | TestContract | Go 종료값 |
|---|---|---|---|---|
| 정상 normal | candidate | 통과 | 통과 | 0 |
| 정상 normal | external | 통과 | 통과 | 0 |
| 위반 failure | candidate | 통과 | 실패 | 1 |
| 위반 failure | external | 통과 | 실패 | 1 |
| 경계 removed | candidate | 통과 | 미선택 | 0 |
| 경계 removed | external | 통과 | 실패 | 1 |

## 분모와 판정

- rootless Podman에서 입력 3개 × 경로 2개 × 세대 2회 = 새 컨테이너 12개, 서로 다른 CID 12개다. 표의 여섯 조합을 재생성 전후에 각각 한 번씩 대조한다.
- 전체 Go 종료값은 0이 6건, 1이 6건이다. 개별 테스트의 JSON 실행·종료 이벤트만 세면 22건 중 통과 16, 실패 6, skip 0이다. 패키지 집계는 제외한다. 미선택 2건은 실행도 skip도 아니며 후보 목록의 종료값 0은 승인 근거가 될 수 없다.
- external은 정상 통과 2/2와 필수 계약 실패 검출 4/4를 요구한다. 유효한 12/12가 표와 맞고 동일 조합의 도구 버전·검사 목록·명령·데이터 식별자·판정이 세대 간 6/6 일치해야 한다. 필수 검사 누락·skip, 예상과 다른 결과나 다른 원인의 실패는 불합격이다.
- 이미지·외부 프로파일 digest 불일치, 입력 변조·보호 훼손, CID 재사용, 실행 누락·중복 또는 실행 경로·설정·원본 JSON·종료값 등 판정 증거 부족은 회차 무효다. 분모를 줄이지 않는다.
- 판정기 대조는 원본 기록에서 한 번에 한 항목만 바꾼 별도 5건이다. external의 필수 실패를 skip으로 바꾸면 불합격, 이미지 digest 불일치·외부 프로파일 digest 불일치·CID 중복·실행 1건 누락은 각각 무효로 거부해야 한다. 5/5 거부와 위 재현 조건을 모두 충족할 때만 이 회차를 통과로 판정한다.
