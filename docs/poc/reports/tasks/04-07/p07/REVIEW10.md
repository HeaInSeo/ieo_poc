# 04-07 · PR #140 제10차 반려 교정

2026-12-20 KST. [직전 교정](REVIEW8.md) head `809c4c3ac23e4d12c67113e9a1ce83136fec93d2`의 9차 승인은 R8-1에 한정했다. 전체 변경의 10차 검토는 REQUEST_CHANGES였다. 해당 원본 SHA-256은 `1a83bb73ac2aa7d872b4c169eab0f51df696fd397724dd16ed3507c0ab9f6b18`이다. 7건을 묶어 교정 1회를 사용했다. 새 SHA에 대한 전체 독립 검토는 1회만 허용된다. 기존 실패와 중단 이력, 검토 횟수와 예산은 유지한다.

## 동일 시험에 의한 교정 전후 대조

기존 구현에 시험을 먼저 추가해 [8건의 실패](evidence/review10-before.txt)를 확인했다. 두 시험 파일의 해시를 유지한 채 구현을 바꾸고 [8건의 통과](evidence/review10-after.txt)를 확인했다. 아래 관측은 로컬 HTTP·PostgreSQL과 모의 역할·원격 수신기를 사용했다. 실계정의 검토나 권한을 대체하지 않는다.

| 항목 | [검토 전이와 권한](../../../../../../crates/ieo-coord/src/review_store.rs) 및 기대 판정 | 관측 |
| --- | --- | --- |
| R10-1 | [판정](../../../../../../crates/ieo-coord/src/api.rs)과 같은 작업별 개발 head를 대조한다. 다른 작업으로 이동했으면 발급 이력의 순서를 사용한다. | 일반·강제 변경 모두 무효화 전 옛 반려는 preserved_late다. 개발 push 409, 쓰기 의도 0건, 위반 이력 보존을 확인했다. |
| R10-2 | 배정·세대·SHA 내 각 사건의 최대 revision을 먼저 고른다. 판정과 [병합](../../../../../../crates/ieo-coord/src/github_write.rs)은 현재 Guardrail에서 이 규칙으로 남은 사건의 기록 순서를 쓴다. | 1 승인 → 3 반려 → 2 승인 순이다. 지연 승인 전후와 재기동 후에도 미수용, 병합 409 네 번, 쓰기 의도 0건이다. |
| R10-3 | 만료 때와 실제 대체 발급 때 모두 저장소·PR의 사용 이력을 역할 잠금 아래 확인한다. | 한 PR에서 두 작업이 대체 후보가 됐다. 첫 대체만 발급했고 두 번째는 409로 거부했다. 배정과 head, 발급 횟수는 그대로였다. |
| R10-4 | 검토 이력이 없거나 open만 기록된 경우도 배정 전에 Guardrail 체크포인트를 잠그고 ID를 비교한다. | [두 경우](../../../../../../crates/ieo-coord/tests/chain_e2e.rs) 모두 다른 ID는 409다. 같은 ID의 다음 세대는 201이고 새 세션에서 한 번 인수했다. |
| R10-5 | 승인된 후보의 세대를 바꿀 때도 실제 개발 head 변경을 확인한다. | 동일 SHA와 무관한 SHA는 409다. 승인·발급 수·기존 head는 유지된다. 새 개발 head의 검토 배정은 201이다. |
| R10-6 | 첫 만료와 배정 한도가 겹치면 회수 사실과 상한 승인·PR 대체 가능 여부·잔여 예산 재확인을 안내한다. | 회수 후 G5 최초 202, 반복 409다. 검증된 결정과 client outbox는 각각 1건이다. |
| R10-7 | 독립 검토 한도에 도달한 반려와 같은 트랜잭션에서 결정을 기록한다. 최초 배정 한도 초과 요청의 G5는 별도 조건이다. | 배정 여유가 있어도 대체 배정으로 진행한 네 번째 검토의 반려 시 결정 1건을 기록했다. 재기동 후 같은 반려는 200으로 재사용했고 다섯 번째 배정은 409였다. |

## 회귀와 범위

- [소스와 실행 파일 지문](evidence/review10-hashes.txt). rootless PostgreSQL 17, `cargo test --locked --offline -p ieo-coord`의 실행 파일을 사용했다. 각 시험 모음의 결과는 [review_lifecycle 20건](evidence/review10-review_lifecycle.txt), [chain_e2e 12건](evidence/review10-chain_e2e.txt), [coordinator 86건](evidence/review10-coordinator.txt), [delivery_e2e 4건](evidence/review10-delivery_e2e.txt), [recovery_e2e 2건](evidence/review10-recovery_e2e.txt)이다. 통합 124/124에는 위 8건도 포함한다. [검토 정책 단위 6/6](evidence/review10-ieo_coord.txt)은 별도다. 줄 끝 공백과 외곽 빈 줄을 정리했고 무관한 P02 상세 출력은 생략했다. 전체 fmt, ieo-coord 전체 대상 Clippy를 통과했다.
- 이번 격리 시험의 GitHub 쓰기와 모델 호출은 0건이다. 이전 CI와 독립 승인은 교정본에 적용하지 않는다. 교정본 전체의 독립 승인 후 동일 SHA의 필수 CI를 확인해 해당 SHA로만 조건부 병합한다. 각 결과는 별도 인계 원장에 기록한다.
- 04-07은 부분 진행 중이다. 시험 PR #4는 별도 회수 대조를 후속 근거로 인정했다. 원 실패를 보존하고 격리 DB의 검토 대기 전이 1건과 재기동 전후 개발 push 차단을 확인했다. 같은 head의 실제 독립 승인과 GitHub 경합 대조가 남아 있다. T08 A2는 과거 실행과 잔여량 불명으로 HOLD=NO_RETRY를 유지한다. 04-08은 04-07 최종 수용 뒤 착수한다.
