# 04-04 P04 격리 PostgreSQL 검증

코드 기준은 main `feec577b587e18876ebe96d7b8534dfcdd655a93`이다. 02-03의 등록·배정·보고·판정 API와 04-03의 실제 적용·전송·검사 수용 근거를 재사용했다. P04는 신규 rootless PostgreSQL 17 컨테이너에 만든 시험 DB에서 HTTP와 gRPC를 실행했다. P03 실행 DB와 원격 시험 저장소는 사용하지 않았다. [02-03 수용](../../02-03/coordinator-20261113/REPORT.md) · [04-03 수용](../../04-03/p03-preflight/P03-REGISTRATION.md)

| 수용 항목 | 관측 | 대조 시험 |
| --- | --- | --- |
| 부분 기록 롤백 | 판정 이벤트를 쓴 뒤 outbox INSERT를 트리거로 실패시켰다. 요청 500 뒤 판정·이력·이벤트·outbox의 부분 기록이 없었고 트리거를 해제하면 같은 요청이 성공했다. | `a_failure_after_the_first_write_rolls_back_the_whole_request` |
| 같은 요청의 효과 1회와 내용 충돌 | 커밋 뒤 gRPC 응답을 유실시켜 원래 키로 결과를 회수하고 행이 한 번만 기록됨을 확인했다. HTTP 보고에서도 동일 본문은 200으로 돌아왔고 동일 ID의 다른 본문은 충돌했다. | `an_answer_lost_after_commit_is_found_by_its_key_and_not_stored_twice`, `claims_late_duplicate_stale_and_mismatched` |
| 다른 저장소의 독립 커밋 | repo A에서 같은 증거 ID의 잠금과 미커밋 행을 유지하는 동안 repo B의 HTTP 등록이 201로 커밋됐다. A 해제 전 B만 보였고 A 커밋 뒤 각 저장소의 의도한 SHA 행 한 건씩이 보였다. | `p04_repo_b_commits_while_repo_a_write_is_held` |
| 범위 밖·구세대 | 범위 밖 요청을 403으로 거부하고 저장소 불변을 확인했다. 발급되지 않았거나 배정/SHA가 어긋난 요청은 거부했다. 늦은 유효 보고의 보존 이력은 현재 판단에서 제외됐고 이전 세대의 실행 인수는 현재 배정을 대체하지 못했다. | `authentication_and_scope_refusals_change_nothing`, `claims_late_duplicate_stale_and_mismatched`, `a_takeover_is_stored_only_for_a_delivery_of_its_assignment_generation` |

격리 결과는 코디네이터 HTTP·DB **86/86**(기존 84건과 이월 검증 2건), 응답 유실 gRPC 표적 **1/1**이다. PostgreSQL 주소만 일회용 환경의 `IEO_TEST_DB_URL`로 지정해 `cargo test -p ieo-coord --test coordinator` 및 `cargo test -p ieo-coord --test grpc an_answer_lost_after_commit_is_found_by_its_key_and_not_stored_twice`를 실행했다. 변경은 격리 회귀 시험과 수용 보고에 한정된다. 원장 최종 반영은 04-04 제출 PR의 병합 뒤 확인한다.


## 02-03 이월 세 항목

- **F5 등록·배정 경쟁.** repo A의 실제 rev 6 등록을 INSERT 트리거에서 정지시키고, rev 5 배정과 repo B 등록이 PostgreSQL advisory lock 대기열에 들어온 뒤 장벽을 해제했다. A rev 6 등록과 B 등록은 각각 201, A rev 5 배정은 409 `REVISION_SUPERSEDED`였고 배정 행은 0건이었다.
- **S3 판정 revision 외래 키.** 정상 판정의 이벤트를 참조하며 존재하지 않는 revision을 쓰면 지정 FK가 23503을 반환했다. 격리 트랜잭션에서 FK를 제거하자 동일 입력이 1건 저장돼 검사가 제거를 검출함을 확인했다. 변이 트랜잭션을 롤백했고 DB에 정상 판정 1건만 남았다.
- **전역 registry 경합.** 위 F5 대조에서 A의 잠금을 해제할 때까지 B 등록도 실제로 대기했고, 해제 뒤 정상 커밋됐다. 등록·의미 검토·배정이 공유하는 전역 잠금의 영향이다. 저장소별 증거 등록 대조에서는 B가 A 해제 전에 커밋됐다. 처리량이나 의미 검토 엔드포인트의 대기 시간은 측정 범위 밖이다.
