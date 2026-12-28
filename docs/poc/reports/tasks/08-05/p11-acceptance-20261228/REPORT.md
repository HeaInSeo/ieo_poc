# 08-05 · P11 역할 간 직접 통신과 권한 증거 검수

## 최초 보충 대조의 범위

**수용 증거에서 제외.** 2026-12-28의 관측값은 기존 28/28, 보충 6/6이다. PR #142의 `6a01f1944bb0f62ec3b45def6da6de8337805f39`에 대한 독립 검토는 REQUEST_CHANGES였다. 원본 검토서 SHA-256은 `f944a730d3128fe531d11a1de29363f66575a2d398668929e4b202fae51bdef3`이다.

- R1. 아래 보충 기준은 코드와 함께 먼저 기록했지만 L03의 독립 담당자 동결 근거가 없었다. 최초 결과와 반려를 보존하고 소급하지 않는다. 새 [L03-R2](l03-r2/FREEZE.md)에서 전체 34건을 별도 검증했다. [새 회차 원본과 판정](l03-r2/REPORT.md)을 검수에 사용한다. 이전의 28건과 6건은 검산용으로만 남긴다.
- R2. 원장에 빠진 보충 관측 시각을 [원본 로그](job-excerpt.txt) 마지막 행의 UTC로 보완했다. 노드 정리 후 원본 체크섬을 확인한 시각이다. 검수 사건 시각과 구분한다.

[08-05의 원 조건](../../../../Console_Coordinator_PoC_Execution_Ledger_v1.3.3.md)과 [P11 절차](../../../../Console_Coordinator_PoC_Validation_Plan.md#p11--선언-정책과-애플리케이션-권한-경계)에 따라 기존 파일·자격 근거를 결합한다. 04-07의 다른 대기 조건은 유지한다.

## 관측 범위

[기준 main 592e8e7](https://github.com/HeaInSeo/ieo_poc/actions/runs/52203240991)의 CI 4건이 통과했다. 01-01·08-02는 검수 완료 상태다. [#113](https://github.com/HeaInSeo/ieo_poc/pull/113)의 실측과 [#115](https://github.com/HeaInSeo/ieo_poc/pull/115)의 조건 대기 기록을 유지했다. [S0 역할 증거](../../04-07/p07/S0-RESULT.md)는 [#140](https://github.com/HeaInSeo/ieo_poc/pull/140)으로 main에 반영됐다.

| 08-05.accept 대조 | 확인한 결과 |
| --- | --- |
| Restricted 입장 제어 | [기존 원본](../p11-boundaries-20261119/evidence/isolated-p11.tar.gz)에서 v1.35 enforce, 역할별 정상 수용 2건과 권한 상승 필드 하나만 변경한 요청 거부 2건을 확인했다. |
| 역할별 전용 수신기 | [기존 실행](https://github.com/HeaInSeo/ieo_poc/actions/runs/44516157756)의 초기·복귀 8건과 집행 중 자기 수신기 2건은 성공했다. 상대 수신기 2건은 시간 초과했고 추가 수락과 수신이 각각 0건이었다. |
| 앱 요청과 데이터 상태 | 합성 HTTP의 상대 객체 읽기·쓰기 각 2건은 403과 거부 본문만 반환했다. 소유자의 두 객체 전후 데이터가 같았다. 소유자 성공 8건을 포함한 12건의 서버 감사·클라이언트 결과가 일치했다. |
| 역할 Pod 사이 | 아래 보충 실행에서 정상 대조 4건과 직접 연결 거부 2건을 확인했다. 전용 수신기에 대한 기존 측정과 구분한다. |
| 파일·자격 | [P07-S0-20261214 원본](../../04-07/p07/evidence/s0-roles.txt)의 네 주체와 여섯 경로를 대조했다. 자기 대조 성공, 상대 읽기 24건 및 쓰기 열기 24건 성공 0, 소유자 읽기 6건과 해시 불변 6건을 확인했다. |
| 실제 서비스 인가 | 같은 P07 기록에서 개발·빌드·테스트·자식의 자기 배정 조회 4건은 200, 상대 조회·검토 보고·승인 전이 12건은 403이었다. DB의 무단 보고·승인 각 0건, 이후 정상 보고·승인 각 1건이다. |

[기존 실행 지침](../../../../../../probes/0805-policy-boundaries/README.md)의 제품 계정·인가 구분을 위해 별도 실계정 근거도 대조했다. 시험 저장소 PR #1의 같은 SHA에 대해 실제 [개발 App](../../04-03/p03-preflight/evidence/early01-dev-app.json)의 허용 쓰기는 200, 독립 검사 발행은 403이었다. [Guardrail App](../../04-03/p03-preflight/evidence/early01-guardrail-check.json)은 201을 받았고 [보호 설정 영수증](../../04-03/p03-preflight/evidence/early01-guardrail-protection.json)의 App ID 5977700, 검사 141368724144, 리뷰 6103163483이 일치한다. 첫 로컬 재집계에서 검사 내부에 없는 app_id 필드를 참조해 멈췄다. 원본의 최상위 App ID와 별도 정책 영수증을 연결해 대조했다. 새 발급·쓰기와 모델 전송은 없었다.

P11의 합성 객체는 시험 앱에 한정한다. 실제 인증 경계는 코디네이터와 시험 저장소의 역할별 권한에 한정한다. 별도 운영 제품의 계정, 제품 데이터 또는 실제 Kubernetes 어댑터에서의 파일 격리를 주장하지 않는다. P07 파일 대조는 rootless Podman의 역할별 마운트 분리로 상대 경로가 보이지 않은 결과다. S3에서 요구하는 재검증, P07의 미완료 독립 평가, 08-06 선행 조건은 유지한다.

## 보충 실행

[사전 기준 7b398d8](EXPECTATIONS.md)과 [직접 대조 코드](../../../../../../probes/0805-policy-boundaries/direct.py)를 동결하고 [실행 전용 커밋 8a738a4](https://github.com/HeaInSeo/ieo_poc/blob/8a738a440578944fc6df59cefede631eaeb500be/.github/workflows/0805-direct.yml)에서 워크플로만 추가했다. [공개 표준 러너](https://docs.github.com/en/billing/concepts/product-billing/github-actions)의 [실행 52299096129](https://github.com/HeaInSeo/ieo_poc/actions/runs/52299096129/job/161741209857)은 일회용 kind 환경을 사용했다. 기존 서버나 운영 클러스터는 변경하지 않았다.

| 출발 → 도착 | 최초 정상 수신 | 직접 요청 | 종료 전 정상 수신 |
| --- | --- | --- | --- |
| Guardrail → 개발 | control 성공 | 2.009초에 시간 초과 | control 성공 |
| 개발 → Guardrail | control 성공 | 2.088초에 시간 초과 | control 성공 |

같은 역할 Pod에서 실행한 수신기 두 개의 전체 기록은 각각 시작, control의 수락·수신 두 쌍, 종료 순서였다. 두 직접 요청은 정상 대조 사이에 있었고 예상 밖 수락 0건이었다. 시작·끝의 Pod UID, 컨테이너 ID, 주소와 정책을 비교했다. 관측의 범위는 이 격리 환경의 IPv4 TCP 18080이다.

[원본](direct.json)의 SHA-256은 `ed2647b60175c83fa77e792eabc9d4c791464f3bc0aa8c8a4971b08db46483a2`이며 [실행 로그 발췌](job-excerpt.txt)와 일치한다. 종료 트랩과 증거 보존 단계에서 같은 정리 로그가 두 번 표시됐다. 전용 노드 4개 삭제, 잔존 0개로 한 번만 집계했다.

## 오프라인 재검산

저장소 루트에서 Python 3.11 이상으로 실행한다. [재검산](recheck.py)은 옛 원본 두 개와 보충 원본의 해시, 개별 요청·수신·시간·주체와 별도 인가 근거를 확인한다. [반례 시험](test_recheck.py)에서 P07 기록 10개, 직접 대조 11개, 시각 6개를 각각 바꾼 사본 27개가 모두 거부됐다. 원래 회차와 격리 검증 횟수에는 더하지 않는다.

```bash
python3 -IB docs/poc/reports/tasks/08-05/p11-acceptance-20261228/recheck.py
python3 -IB docs/poc/reports/tasks/08-05/p11-acceptance-20261228/test_recheck.py
```
