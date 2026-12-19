# 04-07 · PR #140 제7차 반려 교정

2026-12-19 KST. [앞선 교정](REVIEW6.md) 커밋 `5f04c26c1e1ed8eeb9df2c5f8302a3946f5e5887`에 대한 7차 독립 검토는 R6-1~3의 해소를 확인하고 P2 두 건으로 반려했다. 판정 원본 SHA-256은 `a6dbfd62bd3cedb0bb0bba8184e63f97e790efd1516769068e5613d2a4589fd6`다. 사용자는 R7-1과 R7-2를 묶은 교정 1회, 격리 재현·회귀 시험, 교정본의 8차 독립 검토 1회를 승인했다. 검토 상한 변경·병합·실제 Claude 호출은 제외한다.

## R7-1 · 두 한도의 재개 조건

[배정과 결정 요청](../../../../../../crates/ieo-coord/src/api.rs)은 배정 잠금 안에서 해당 저장소·스프린트·작업의 [검토 이력](../../../../../../crates/ieo-coord/src/review_lifecycle.rs)을 복원한다. 독립 검토 횟수도 소진된 경우에만 누적 배정 한도와 독립 검토 한도를 함께 알린다. 기본 선택은 정지 유지다. 명세 상한만으로 추가 검토를 시작할 수 없으며 검토 정책 변경에 대한 별도 승인과 정책 반영 후 다시 확인해야 한다.

[교정 전](evidence/review7-before-review.txt)과 [교정 후](evidence/review7-focused.txt) 모두 네 번 반려한 뒤 배정 상한 초과 요청에 202, 재시작 후 반복에 409를 확인했다. 검증된 결정과 outbox는 각 1건, 소유자는 G1/3이다. 명세 revision 6에서 교정 상한만 3회에서 4회로 높여 등록하고 의미 검토를 통과시켜도 G1/4 발급은 409이며 DB 행 수는 그대로다. 이전 안내는 명세 상한 변경으로 재개할 수 있다고 했고 재개 조건은 비어 있었다. [검토 시험](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)은 변경된 질문·두 곳의 선택지·재개 조건과 outbox 원문 일치를 검증한다. 일반 배정 상한 처리와 검토 정책 수치는 유지했다.

## R7-2 · 요청과 인수 순서 역전

[전달 시험](../../../../../../crates/ieo-coord/tests/chain_e2e.rs)에서 실제 코디네이터의 D1 요청 커밋 뒤 첫 상태 조회를 붙들고 D2의 실행 종료·장부 기록을 기다린 뒤 D1을 재개했다. 실제 supervisor와 합성 실행기, 일회용 PostgreSQL을 사용했다. D2는 체크포인트 1에서 인수되고 2에서 종료됐다. 두 전송 모두 수락됐다. D1 인수 시 순번은 3이다. D1 미인수 대조는 격리 DB의 트리거로 인수를 거부시켰고 실행 0건을 확인했다.

| D2의 첫 행동 | D1의 만료 당시 상태 | [교정 전](evidence/review7-before-chain.txt) | [교정 후](evidence/review7-focused.txt) |
| --- | --- | --- | --- |
| 있음 | 인수 후 첫 행동 대기 | InProgress | Claimed |
| 없음 | 첫 행동 확인 | Claimed | InProgress |
| 있음 | 미인수 | InProgress | Unclaimed |

- [만료 판정](../../../../../../crates/ieo-coord/src/review_store.rs)은 인수 체크포인트 순번과 연결된 시도·세션의 첫 행동을 사용한다. 현 시도가 아직 인수되지 않은 경우를 구별하려고 [Guardrail 전송](../../../../../../crates/ieo-coord/src/delivery.rs)이 공유 예산 잠금을 보유한 상태에서 기존 history에 전송 ID로 순서를 남긴다. 이 행만으로 수락이나 실행을 인정하지 않는다. 미호출은 제외하며 미확정 전송은 만료 확정을 막는다.
- 새 순서 기록이 없는 기존 자료도 두 인수가 있으면 체크포인트 순번을 따른다. 기존 자료에서 인수가 누락된 시도의 실제 예산 잠금 순서는 소급할 수 없어 해당 경우의 최신 요청 판단은 종전 요청 순서를 사용한다. [기존 및 혼합 이력 SQL 대조](evidence/review7-compat.txt) 4건은 제품의 조회문을 추출해 임시 테이블에서 수행했다. 스키마 변경은 없다.
- 만료 후 재시작과 같은 사건 재조회는 각 200이며 판정은 동일하다. [추가 반복](evidence/review7-race.txt)에서 세 경우를 5회씩 모두 통과했다. [두 시험 파일](evidence/review7-fixtures.txt)의 SHA-256은 교정 전후 동일하다.

## 검증 범위

격리 PostgreSQL 17을 `IEO_TEST_DB_URL`로 지정하고 `cargo test --locked --offline -p ieo-coord`에서 아래 시험을 실행했다. [chain_e2e 10건](evidence/review7-chain.txt), [review_lifecycle 13건](evidence/review7-lifecycle.txt), [coordinator 86건](evidence/review7-coordinator.txt), [delivery_e2e 4건](evidence/review7-delivery.txt), [recovery_e2e 2건](evidence/review7-recovery.txt)으로 통합 115/115다. [검토 정책 단위](evidence/review7-unit.txt) 5/5와 fmt, ieo-coord 전체 대상 Clippy도 통과했다. 전달 로그는 P02 상세 행을 생략했다. 집중 시험, 반복 및 별도 SQL 대조는 통합 시험 수에 다시 더하지 않는다.

기존 원격 초안 `ab02e07`의 CI와 별개인 로컬 검증이다. 실제 평가, 시험 저장소의 권한 회수 및 head 경쟁 증거가 남아 있다. 04-07은 미수용이다. 이번 교정에서 실제 Claude 호출과 시험 저장소 쓰기는 0건, 추가 청구는 USD 0이다.
