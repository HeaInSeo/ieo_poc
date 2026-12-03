# EARLY-01 준비 PR의 실제 GitHub 증거

기준 main은 `feec577b587e18876ebe96d7b8534dfcdd655a93`이고 원장상 다음 작업은 04-03이다. EARLY-01 순서를 유지한다. 기존 경고는 이력으로 남긴다. 사용자 확인 및 GitHub 병합 기록상 #124는 `f8022573631c478ef6dc845d64dc0d82dee8f027`에서 병합됐고 원장에는 동일 SHA main CI 4/4가 기록돼 있다. 보호된 main의 새 병합에는 현재 head와 일치하는 독립 승인 원본과 필수 CI를 모두 확인한다. [이전 병합](https://github.com/HeaInSeo/ieo_poc/pull/124) · [이전 main CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/45384251719)

사용자 승인으로 운영자 자격에서 별도 시험 브랜치 `poc/early-01-app-preflight`와 준비용 PR 1개를 생성했다. 보호된 main 기준은 `2ab9d8760012516f37674a9446ca2fb2699973c0`이고, head는 `93984e654d36117aece5bab778f7205be2fc5a9f`다. 최초 커밋에는 합성 JSON 한 파일만 추가했다. 이 PR의 용도는 EARLY-01 App 사전 검증이다. [시험 PR #1](https://github.com/HeaInSeo/ieo_poc_test/pull/1)

| 조건 | 증거 및 상태 |
| --- | --- |
| GH1 | 개발 App 5977548 / 설치 187115960의 저장소 1455008847 한정 토큰 발급 201. 남은 수명 3598초. 기존 SHA로 비강제 ref 쓰기 API 200, PR 본문 증거 표식 쓰기 200, 회수 204, 재사용 401. ref는 검증 전후 같은 SHA다. 단계별 발급·회수는 별도 코디네이터 격리 시험에서 확인했다. |
| GH2·GH3 | 같은 head의 개발 App 독립 검사 발행 요청 403. GitHub PR 리뷰 원본 목록 0건. 승인 원본을 확인한 다음에만 Guardrail App 5977700으로 성공 검사를 발행한다. |
| GH4 | 정확한 head의 `repository-smoke` 성공, check run 141352922047, App 15368. 보호 필수 검사는 현재 이 검사 하나, 승인 요구 0건. 외부 Actions는 앞서 승인된 checkout SHA 하나로 제한했다. 독립 App 실제 성공 조회 후 App 5977700에 고정해 필수 검사에 추가한다. |
| GH5 | 정책·준비용 PR 승인자는 HeaInSeo, 제안과 API 적용 수행자는 Codex다. |
| L02 | 동결 기대값은 그대로 유지한다. PR #1과 기준/head를 후보 구성에 기록했고 독립 승인 증거와 실제 권한 설정 대조가 남았다. EARLY-01 전체 대조는 아직 수용하지 않았다. |

[개발 App 실제 응답 요약](evidence/early01-dev-app.json) · [동결 L02](L02-EXPECTATIONS.md) · [역할 설정](GITHUB-APPS.md)

차단 해소는 PR 작성자와 개발 역할 숫자 ID 집합 밖의 승인 주체가 위 고정 head에 GitHub에서 APPROVED 리뷰를 제출하는 것이다. App과 별개인 독립 승인 원본의 review ID·commit_id·리뷰어 숫자 ID를 대조한다. 실 모델 호출 0회, 시험 PR 1건. 각 후속 회차의 사전 토큰 집행·USD 0 조건을 유지한다.
