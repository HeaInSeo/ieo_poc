# 04-07 · 재접속과 검토 권한 회수 이후의 대체 인수

[이전 교정](REVIEW2.md) 이후 `cd30d020d3db9608edfd77fb0773f484614c8d14`의 [CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/49255310247)는 4/4였다. 같은 head의 독립 부분 검토 3차는 **REQUEST_CHANGES**였다. 원본 SHA-256은 `e4320c45e0e0e41725e324a4b790ce1f53b6cb1b3bacf6e04b91bbe1a3c8a3be`다. F1·F2·F4는 해결, F3은 재접속에서 부분 해결로 판정됐다. [동결한 기대값](ADDITIONAL-EXPECTATIONS.md)을 유지하고 네 지적을 함께 교정했다.

## 실패와 교정의 대조

교정 전 로그는 기존 동작에 각 반례를 추가해 얻었다. 시험을 보강하는 동안 줄 번호와 단언 순서가 바뀌었다. 교정 코드와 최종 시험은 `6fbc2a50ce80bf70d70683a48e6ce435d3f6b2ee`에 고정했다.

| 지적 | 관측된 실패 | 교정 후 확인 |
| --- | --- | --- |
| R1 · 재접속 | [재개 세션으로 인수한 회차](evidence/review3-reconnect-before.txt)를 Unclaimed로 분류했다. | 전송 ID로 인수를 찾고 첫 행동은 인수한 세션·해당 시도와 대조한다. 두 번째 전송의 새 세션 후보와 실제 재개 세션을 다르게 설정했다. 미인수·인수·진행 세 상태와 각각 늦은 결과 6건을 확인했다. 대조된 보고의 세션은 인수 기록에서 읽는다. 이전 보고서 F3의 세션 조건을 이와 같이 정정한다. |
| R2 · 연속 변경 | [두 번째 무효화](evidence/review3-before.txt)가 WrongPhase로 거부됐다. | 후보 A의 대체까지 만료된 뒤 B에서 C로 또 바뀌면 C에 대한 명시적 무효화까지 발급을 막는다. 재기동 뒤 A·B는 거부하고 현재 C만 배정한다. 무단 변경 표시와 대체 소진을 유지한다. |
| R3 · 회수 공백 | [옛 G1의 신규 재현](evidence/review3-before.txt)이 202로 접수됐다. | 무효화 트랜잭션에서 같은 작업의 이전 후보 권한을 회수한다. 일반 push와 이력 교체 각각에서 후속 발급 전 재기동 후 현재 배정 0건, 신규 재현 409, 옛 보고와 승인 요청은 preserved_late였다. |
| R4 · 대체 전달 | [다른 ID](evidence/review3-before.txt)는 발급됐지만 체크포인트와 연결되지 않았다. [같은 ID의 직후 세대](evidence/review3-generation-before.txt)는 409였다. | Guardrail의 현재 권한이 비어 있고 명시적으로 expected_current에 null을 보낸 경우, 같은 작업에서 마지막으로 회수한 배정의 바로 다음 세대를 확인한다. 기존 후보·전이·예산·복구 조건을 계속 적용한다. 체크포인트가 있는 대체에는 같은 ID를 요구한다. |

## 대체 인수와 사람의 결정

[검토 경로 9/9](evidence/review3-lifecycle.txt)에서 전송 접수 행은 합성 입력이다. [전달 통합 4/4](evidence/review3-chain.txt) 중 P07 시험은 격리 코디네이터와 supervisor를 연결하고 모의 실행기를 사용했다. 검토 기산 시각만 격리 DB에서 조정했다. 아래 세 대조 모두 첫 회차와 대체 회차는 실제 로컬 HTTP로 전달했다.

- 종료 기록이 있는 after_run은 새 세션 명시가 빠지면 not_called다. 새 세션을 명시하면 직후 세대의 start가 수락된다.
- takeover와 error는 각각 종료 유실과 오류를 모의했다. 첫 회차 뒤 합성 전송·미호출 장부와 로컬·중앙 체크포인트를 넣었다. 새 세션 명시만으로는 not_called, 서비스의 복구 승인은 403이었다. 시험 사용자 자격으로 해당 체크포인트의 복구를 승인한 뒤에만 recovery_allowed로 시작했다.
- 세 경우 각각 만료 후 재시작해서 옛 세대 재조회로 권한이 살아나지 않음을 확인했다. 다른 ID와 건너뛴 세대는 409였다. 대체 인수·첫 행동·대체 전이·대체 장부 행은 각 1건, 배정 누계는 2건이다. 실제 전달 ID와 시도 ID를 참조한 합성 보고를 시험 장치가 Guardrail 자격으로 제출하고 현재 SHA의 승인 전이를 확인했다. 재기동 뒤 승인과 전달 재조회는 기존 결과를 반환했다. 이 합성 승인은 실제 후보의 독립 검토 실적에 산입하지 않는다.

## 재검증 범위

[시험 코드](../../../../../../crates/ieo-coord/tests/chain_e2e.rs)와 [권한·기한 대조](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)는 일회용 PostgreSQL 17에서 실행했다. [HTTP·gRPC 복구 2/2](evidence/review3-recovery.txt)와 [일반 코디네이터 86/86](evidence/review3-coordinator.txt)을 포함해 통합 101/101, [정책 단위 5/5](evidence/review3-unit.txt)다. 전달 로그는 타 과제의 상세 P02 행을 제외했다. 단위 로그는 시험 시작부터 기록했다. fmt와 ieo-coord 전체 대상 Clippy도 통과했다.

실제 한 시간 경과와 무인 통지, 외부 모델 실행, 실제 독립 평가와 시험 GitHub의 자격 회수·head 경쟁은 이 시험의 범위 밖이다. 시험 저장소 쓰기 0건, 실험 모델 호출 0회, 추가 청구 USD 0이다. [독립 평가 전달 절차](HANDOFF.md)와 기존 접근 분리 조건을 유지한다. 04-07은 진행 중이고 P07은 미판정이다. 검토 횟수는 이전 head부터 누적한다.
