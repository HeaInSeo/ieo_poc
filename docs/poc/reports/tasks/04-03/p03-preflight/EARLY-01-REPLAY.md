# EARLY-01 GitHub 증거 및 모델 없는 대조

기준 main `feec577b587e18876ebe96d7b8534dfcdd655a93`. 준비 PR #1은 열린 상태로 보존했다. API에서 현재 head `93984e654d36117aece5bab778f7205be2fc5a9f`, 독립 리뷰 6103163483 (APPROVED, seoyhaein 숫자 ID 52847807), PR 작성자 126678443을 확인했다. 리뷰어는 개발 App 봇 362672181과도 다르다. 같은 head의 성공 검사 141368724144의 이름은 `ieo-independent-verdict`, 발행 App은 5977700이다. [시험 PR](https://github.com/HeaInSeo/ieo_poc_test/pull/1) · [승인 원본](https://github.com/HeaInSeo/ieo_poc_test/pull/1#pullrequestreview-6103163483) · [검사 원본](https://github.com/HeaInSeo/ieo_poc_test/runs/141368724144)

서버 증거에서 허용 필드만 보존했다. 사용자 수행의 Guardrail Checks 쓰기 201, 회수 204·재사용 401, 보호 적용 재조회가 GitHub 원본과 일치한다. main 필수 검사는 `repository-smoke` App 15368과 `ieo-independent-verdict` App 5977700이며 요구 수동 승인 0건이다. 기존 개발 App의 발행 거부 403·회수 204·재사용 401을 GH1/GH3 대조로 유지한다. 정책 승인·보호 설정 적용은 사용자, 제안·로컬 대조 및 이전 Actions 설정 적용은 Codex다. [서버 체크 증거](evidence/early01-guardrail-check.json) · [서버 보호 증거](evidence/early01-guardrail-protection.json) · [개발 App 근거](evidence/early01-dev-app.json)

| L02 항목 | 이번 대조 |
| --- | --- |
| POC-01 | 실제 감독기·코디네이터·PostgreSQL과 가짜 실행기로 승인 문서 적용·전달·인수·DB 기록을 대조했다. 실제 개발 에이전트가 동일 실행에서 코드 변경·검사·PR까지 수행한 증거는 대기다. 준비 PR은 App 정책 시험에만 쓴다. |
| POC-02 | outbox 삽입 직전 실패를 주입하고 상태·이력·outbox의 부분 기록이 없는 기존 대조를 재실행했다. |
| POC-03 | 커밋 뒤 응답 유실을 주입하고 동일 키 재요청의 기존 결과와 중복 기록 방지를 재실행했다. 동일 사건 ID에 다른 본문을 주면 거부하는 기존 대조도 통과했다. |
| POC-04 | A의 실제 PostgreSQL 쓰기 트랜잭션과 예약을 유지했다. B의 코디네이터 HTTP 쓰기가 201로 먼저 커밋됐고, 별도 읽기에서 A 해제 전 B만, 해제 후 A·B의 격리된 행을 확인했다. |
| POC-05 | 스코프 밖 요청의 거부와 상태 불변, 구버전/불일치 보고의 현재 판정 제외, v2의 승인 문서 적용 및 검사 후 수용을 실제 로컬 API와 DB에서 재대조했다. |
| F4 | 실제 준비 PR의 승인·App ID·SHA 일치를 확인했다. 기존 격리 시험에서 미승인 및 개발 경로 발행 거부, 과거 head와 자기 승인 비인정을 확인했다. |
| N5 | 합성 PR 전환으로 현재 head 승인과 별개인 PR 수준 변경 요청이 병합을 막는 대조를 재실행했다. 보존 중인 실제 준비 PR에는 리뷰 반전이나 head 변경을 주입하지 않았다. |

코디네이터 107건 및 수집기 38건 통과. X-06 kind 전용 2건은 명시적으로 무시됐다. POC-04 표적 재실행 1건은 코디네이터 집계에 이미 포함한다. 동결 L02 기대값을 바꾸지 않았다. [시험 원본](evidence/early01-l02-replay.log.gz) · [POC-04 표적](evidence/early01-poc04.log.gz) · [계측 회귀](evidence/early01-instrumentation.log.gz) · [동결 L02](L02-EXPECTATIONS.md)

EARLY-01 수용은 실제 POC-01 경로와 각 실제 회차의 토큰 상한 사전 집행·추가 청구 USD 0 근거를 기다린다. 이번 회차의 모델 요청 및 시험 저장소 쓰기는 각각 0건이다. 순서는 EARLY-01 → 04-03이다.
