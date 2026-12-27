# 04-07 · PR #140 제8차 반려 교정

2026-12-20 KST. [직전 교정](REVIEW7.md) 커밋 `86c315a20566c5cdd823137ec5cc85f154372637`의 독립 검토는 R7-1과 R7-2의 해소를 확인하고 R8-1 한 건으로 반려했다. 판정 원본 SHA-256은 `e0c92e58019dc9b43cd1fda4b3d667891b2d668d4e4a915d60ac9a65750905c2`다. 사용자가 R8-1에 한해 교정 1회, 격리 재현·회귀 시험 및 최종 교정본 독립 검토 1회를 승인했다. 명세와 검토 한도, 실제 평가 보류를 유지한다.

## R8-1 · 대체 검토 만료 뒤 배정 상한 도달

[배정 경로](../../../../../../crates/ieo-coord/src/api.rs)에서 G5 결정은 작업별 최신 검증 보고가 된다. 대체 검토가 만료된 뒤 이 결정이 앞선 만료 보고를 대신하면서, 권한이 이미 회수됐는데도 현재 담당을 유지하거나 상한을 올리면 재개할 수 있다고 안내했다.

[검토 이력](../../../../../../crates/ieo-coord/src/review_lifecycle.rs)을 기존 잠금 안에서 복원해 만료로 대체가 막힌 경우를 판별한다. 새 후보의 검토가 시작될 때까지 이전 후보의 만료를 기억한다. G5는 권한 회수, 동일 후보의 추가 대체 금지, 승인된 배정 상한과 개발 head 변경·무효화·자격·잔여 예산 재확인을 안내한다. 검토 4회도 소진됐으면 별도의 검토 정책 승인과 반영이 필요하다고 알린다. 최초 초과 결정, 권한 부여, 자동 대체 횟수 및 검토 한도 규칙은 유지했다.

## 격리 HTTP·PostgreSQL 대조

[시험 절차](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)에서 인수 없는 첫 검토와 유일한 대체 배정을 각각 만료시켰다. 재기동 뒤 같은 후보 G3/0을 요청하고 G5 사건 ID로 events, client outbox와 상태 API의 verified를 대조했다. 결정·본문 양쪽의 선택지와 재개 조건, 재시작 후 중복 차단, revision 6의 상한 변경과 독립 의미 검토 이후의 실제 배정 응답을 확인했다.

| 배정 교정 상한 | [교정 전](evidence/review8-before.txt) | [최종본](evidence/review8-lifecycle.txt) |
| --- | --- | --- |
| 1 → 2, 검토 2회 사용 | 담당 유지와 상한 변경 후 재개를 안내했다. 재개 조건은 비어 있었다. | 기존 SHA는 409다. 새 개발 SHA도 무효화 전 409, 무효화 후 201이다. |
| 3 → 4, 검토 4회 사용 | 별도 정책 승인은 안내했지만 이미 회수된 배정을 유지한다고 표시했다. | 기존 SHA는 409다. 새 SHA도 무효화 전후 모두 409다. 검토 정책 변경의 별도 승인 조건을 명시했다. |

- 두 경우 모두 자동 대체 1회, 만료 직후 활성 검토 배정 0건, G5 최초 202, 재시작 후 반복 409, G5 검증 사건과 client outbox 각 1건이다. 명세 상한 변경 뒤에도 기존 SHA에 대한 응답은 409 OWNERSHIP_CONFLICT이고 배정 행은 늘지 않았다.
- [첫 시험 준비 오류](evidence/review8-setup.txt)에서 4회 대조군의 일부 이전 검토 시각이 그대로여서 첫 만료가 거부됐다. 기존 시계 모의 절차로 해당 격리 DB의 모든 검토 시각을 조정한 뒤 두 반례를 다시 확인했다. 이후 교정 전후 통합 시험 파일의 해시는 같다. [작업 중 추가 대조](evidence/review8-invalidation.txt)는 무효화 직후 만료 표시가 사라지던 경우다. [정책 단위 시험](evidence/review8-unit.txt)에서 새 검토 시작 전까지 보존되고 시작하면 해제됨을 확인했다.
- [소스와 실행 파일 지문](evidence/review8-hashes.txt)은 최종 시험 전후에 대조했다. 로컬 rootless PostgreSQL 17과 모의 역할, `cargo test --offline --locked -p ieo-coord`의 시험 실행 파일을 사용했다. [review_lifecycle 15건](evidence/review8-lifecycle.txt), [coordinator 86건](evidence/review8-coordinator.txt), [chain_e2e 10건](evidence/review8-chain.txt), [delivery_e2e 4건](evidence/review8-delivery.txt), [recovery_e2e 2건](evidence/review8-recovery.txt)으로 통합 117/117이다. 별도로 검토 정책 단위 6/6, 전체 fmt와 ieo-coord 전체 대상 Clippy를 통과했다. 로그의 앞뒤 빈 줄과 줄 끝 공백을 정리하고 무관한 P02 상세 출력은 생략했다.

04-07은 부분 진행 상태다. 이 교정에 이전 원격 초안 `ab02e07`의 CI를 적용하지 않는다. 별도 시험 PR #4와 T08 A2의 보류를 유지한다. 이번 격리 시험의 실제 Claude 호출 및 GitHub 쓰기는 0건, 추가 청구는 USD 0이다.
