# 04-07 · PR #140 제6차 반려 교정

2026-12-19 KST. 대상은 [PR #140](https://github.com/HeaInSeo/ieo_poc/pull/140)의 부분 검증이다. [4차 교정](REVIEW4.md) 뒤 `ab02e07b7bf29f3c05c2bc99e517d71b5f30d906`에서 5차는 중단됐고 6차는 REQUEST_CHANGES였다. 6차 독립 판정 원본의 SHA-256은 `397946b8df926867fb2a4d1c3e4d8acdc11db77cdd6077cc751dfa1bc9b5ad8f`다. 해당 SHA의 [기존 CI 4/4](https://github.com/HeaInSeo/ieo_poc/actions/runs/49276771362)는 이번 교정본의 CI로 세지 않는다.

사용자가 세 지적의 교정 1회, 격리 재현·회귀 시험과 교정본의 독립 검토 1회를 추가 승인했다. 검토는 7차로 집계한다. 병합과 실제 Claude 호출은 제외한다.

## 같은 시험으로 확인한 세 지적

| 지적 | 교정 전 | 교정 후 |
| --- | --- | --- |
| R6-1 · 승인 뒤 새 head의 배정 | G1/0의 실행 종료 및 A 승인 후 개발 head를 B로 바꿨다. 무효화 기록에 앞서 다른 ID인 G2/0이 201로 발급됐다. | Approved에서도 체크포인트와 배정 ID를 대조한다. G2/0은 409다. B를 G1/1에 전달한 경우와 G1/1이 미인수로 만료된 뒤 재기동해 G1/2로 대체한 경우 모두 새 인수와 첫 행동은 각 1건이다. B의 승인 후에도 무단 변경 표시를 유지하고 병합 가능한 head는 비워 둔다. |
| R6-2 · 네 번째 반려 뒤 누적 한도 | G1/0~3이 차례로 반려된 뒤 G1/4 요청이 409 OWNERSHIP_CONFLICT로 끝났다. | 소유권·세대·선행 검사를 거친 뒤 발급 단계 검사에 앞서 G5를 적용한다. 구세대 요청은 409로 변경이 없다. 첫 적법한 초과 요청은 202 limit_reached, 검증된 결정과 client outbox는 각 1건이다. 재기동 뒤 같은 요청은 409 LIMIT_REACHED이며 G1/3과 누적 4회를 유지한다. |
| R6-3 · 미호출 확정과 만료 경합 | D1의 인수와 첫 행동이 있고 D2가 미확정인 상태에서 활동 조회와 미확정 조회 사이에 D2 미호출이 커밋됐다. 만료 결과가 Unclaimed로 저장됐다. | 만료가 전송 요청·결과 기록과 같은 Guardrail 전송 잠금을 획득한다. 미확정이면 409로 회수를 보류한다. 먼저 확정하거나 보류 후 확정한 경우와 경합한 경우 모두 D1의 InProgress, 회수 1건, 재시작 후 동일 결과 200을 확인했다. |

## 재현 방법과 범위

- [전달 시험](../../../../../../crates/ieo-coord/tests/chain_e2e.rs)은 합성 실행기와 실제 supervisor 및 코디네이터를 사용한다. [검토 시험](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)은 인증된 격리 HTTP와 PostgreSQL에서 진행했다. R6-3은 전송과 결과 행을 합성하고 인수·첫 행동·만료는 HTTP로 처리했다. 검토 기산 시각만 조정했다.
- 경합 시험의 첫 시도는 관측용 뷰 생성과 결과 기록이 같은 트랜잭션에 묶여 목표 순서를 재현하지 못했다. [초기 기록](evidence/review6-initial-fixture.txt)을 보존한다. 일회용 DB에서 뷰 생성을 먼저 커밋하고 결과 기록 트랜잭션이 가진 advisory lock에서 대기가 관측돼야 해제하도록 고정했다. 교정 전에는 첫 조회의 스냅샷이 잡힌 뒤, 교정 후에는 활동 조회 전 전송 잠금에서 대기를 관측했다. 운영 스키마 변경은 없다.
- [교정 전 전달](evidence/review6-before-chain.txt)과 [교정 전 검토](evidence/review6-before-review.txt)에서 세 반례를 재현했다. [교정 후 집중 시험](evidence/review6-focused.txt) 3/3과 [추가 경합 반복](evidence/review6-race.txt) 5/5는 통합 시험 수에 다시 더하지 않는다. [시험 파일 지문](evidence/review6-fixtures.txt)은 교정 전후 동일하다.
- 일회용 PostgreSQL 17을 `IEO_TEST_DB_URL`에 지정하고 `cargo test --locked --offline -p ieo-coord`에 해당 테스트 대상을 지정했다. [chain_e2e](evidence/review6-chain.txt) 7건, [review_lifecycle](evidence/review6-lifecycle.txt) 13건, [coordinator](evidence/review6-coordinator.txt) 86건, [delivery_e2e](evidence/review6-delivery.txt) 4건, [recovery_e2e](evidence/review6-recovery.txt) 2건으로 통합 112/112다. [검토 정책 단위](evidence/review6-unit.txt) 5/5, 전체 fmt 및 ieo-coord 전체 대상 Clippy 경고 오류화도 통과했다. 전달 로그에서 P02 상세 행을 생략했다.
- 04-07은 미수용이다. 독립 봉인 평가와 시험 저장소에서의 개발 자격 회수 및 head 변경 경쟁 등 별도 요건이 남아 있다. 이 교정에서 실제 Claude 호출, 시험 저장소 쓰기와 추가 청구는 모두 0이다.
