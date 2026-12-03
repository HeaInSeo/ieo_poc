# 04-05 P05-R 종료·복원 격리 검증

04-04 병합 기반 `41dd34578f58aa06946234a804d2d7af28937112`에서 시작했다. 개발·Guardrail 컨테이너의 PID 1, 같은 세션 복원과 미커밋 파일 보존은 `6a7c49b`의 모델 없는 예행을 재사용했다. 이번 시험은 신규 rootless PostgreSQL과 실제 코디네이터 프로세스를 사용했고 모델 호출은 0회다. [역할 복원 증거](ROLE-RESTART-REPLAY.md)

| 조건 | 관측 |
| --- | --- |
| 커밋 뒤 강제 종료 | 응답을 클라이언트에 전달하지 않는 TCP 중계에서 배정 행의 커밋을 별도 DB 연결로 확인한 뒤 코디네이터를 SIGKILL했다. 클라이언트는 응답을 받지 못했다. 재기동 후 동일 배정 요청이 200 `already_issued/is_current`를 반환했다. 배정과 활성 head는 각각 1건이었고 중복 활성 배정은 0건이었다. |
| 정상 종료 | registry 잠금으로 진행 중인 요청을 대기시킨 뒤 SIGTERM을 보냈다. 종료 표식 이후 보낸 요청과 잠금 해제 후 계속된 종료 직전 요청은 모두 503 `COORDINATOR_STOPPING`이었다. 재기동 뒤 마지막으로 수락된 세대 1 요청은 200으로 재조회됐고 신규 배정은 0건이었다. |
| 구세대 결과 | 동일 배정의 권한을 세대 0에서 1로 바꾸고 세대 1 판정을 기록한 뒤 세대 0 결과를 제출했다. 202 `preserved_late`, 현재 판정 반영 false를 확인했다. 현재 head는 세대 1이었고 판정 원문과 outbox 건수는 그대로였다. |

정상 종료 동안 배정 요청도 종료 대기에 포함하고, 잠금을 획득한 뒤 새 배정을 기록하기 전에 종료 상태를 다시 확인하도록 교정했다. 강제 종료 시험은 응답이 클라이언트에 전달되지 않는 경계를 검증한다. 서버가 중계 socket에 응답을 쓰기 전의 정확한 시점은 계측하지 않았다.

02-04에서 이월된 실제 모델 실행 중 정지·미측정 사용량 및 실제 세션의 자식 추적은 이 회차의 범위 밖이다. 해당 실측은 별도 승인과 계획을 요구한다. P05-Q의 공급자 한도·해소 검증도 계속 별도 범위다.

재현은 `python3.11 coordinator-recovery-probe.py COORDINATOR SPEC_TOOL`로 수행한다. PostgreSQL은 새 일회용 컨테이너를 사용한다. [기존 검증 계획](PLAN.md)

## PR #137 독립 검토 교정

기존 `64abdb0`의 SIGTERM·구세대 차단·역할 세션 및 파일 보존 결과와 CI 4/4(run 47072361217)를 보존했다. 독립 판정은 `REQUEST_CHANGES`였으며 세 지적과 확인 근거를 원본 그대로 보존했다. 원본 SHA-256은 `f18aceee55bf9ecd5f5b55fdc5c80bf17ca62023abcf659b2986eea22a1a34bb`이다. [검토 원본](evidence/REVIEW-64abdb0.json)

| 교정 | 격리 관측 |
| --- | --- |
| 커밋 후 응답 쓰기 전 PID 1 강제 종료 | rootless 컨테이너 안의 PID 1이 `ieo-coord`임을 확인했다. 별도 시험 기능으로 트랜잭션 처리 반환 뒤 HTTP writer 호출 직전에 멈췄다. PostgreSQL의 별도 연결에서 배정 커밋 1건을 확인했고 클라이언트 소켓에 응답이 없었다. SIGKILL 종료 코드는 137이었다. Podman으로 같은 컨테이너를 다시 기동하니 호스트 PID가 917783에서 918456으로 바뀌었다. 역할 자격의 조회와 기존 배정 요청을 대조해 `P05-A/0`과 `already_issued`를 확인했다. 실제 개발 supervisor의 reconnect도 이 배정을 조회했다. 아직 실행 체크포인트가 없는 신규 배정이므로 `NOT_OBSERVED`로 종료했고 실행 0건, 중복 활성 배정 0건이었다. |
| Guardrail 검토 SHA와 적용 프로파일 복원 | 재생성 전후 고정 대상 SHA와 실제 작업 트리 HEAD가 모두 `91a3dd50e1e9351005e53c64e2e7720891a732d3`이었다. 체크포인트의 프로파일 ID·revision, 실제 적용 settings digest와 supervisor가 실행에 전달한 인자 전체(회차별 세션 선택 인자 제외)가 동일했다. 정규화한 두 증거 파일을 바이트 단위로 대조했다. |
| 개발 모의 한도 소진 뒤 복원 | 첫 실행에서 합성 `rejected` 신호를 내고 대기시켰다. supervisor가 실행을 중단했고 `usage_limit`을 기록했다. 컨테이너를 재생성한 직후 체크포인트 파일의 해시가 같았고, 후속 인수도 같은 배정·세대·세션·대상 SHA에서 이뤄졌다. 미커밋 파일 해시는 `7de08d083feaad2e72467fc5acac321ff2a745f37c4743737462344c5644cf1d`로 유지됐다. 동일 인수 재요청은 저장된 응답을 반환했고 실제 모의 실행기의 `--resume`은 1건이었다. |

SIGTERM과 구세대 차단도 재시험했다. 이번 격리 시험의 공급자 모델 호출은 0회다. 한도 신호는 합성 입력이었다. [코디네이터 로그](evidence/coordinator-retest.txt) · [역할 로그](evidence/role-retest.txt) · [Guardrail 재생성 전](evidence/guardrail-before.json) · [재생성 후](evidence/guardrail-after.json)

교정 재현은 `cargo build -p ieo-coord --bin ieo-coord --features p05-response-barrier`로 시험 바이너리를 준비한 뒤 `python3.11 coordinator-recovery-probe.py COORDINATOR SPEC_TOOL SUPERVISOR`와 `bash role-restart-probe.sh SUPERVISOR`를 실행한다. 기본 빌드에는 장벽 코드가 포함되지 않는다.
