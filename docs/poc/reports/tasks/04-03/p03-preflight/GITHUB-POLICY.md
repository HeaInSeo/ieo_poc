# 시험 저장소 GitHub 정책 적용 대조

대상은 `HeaInSeo/ieo_poc_test`다. 정책 소유자 HeaInSeo가 대화에서 GH1~GH5를 승인했다. 준비안 제안자와 이번 API 적용 주체는 Codex다. 운영자 자격을 개발 또는 Guardrail에 넘기지 않았다.

| 항목 | 승인값 | 관측·처분 |
| --- | --- | --- |
| GH1 | 개발 App 하나, 시험 repo 한정 Contents·Pull requests 쓰기. 개발·교정에서만 최대 1시간 발급, REVIEW_PENDING에 회수 | 기존 App slug·설치 ID·호스트 적용 위치는 확인 불가다. 저장소 설치 조회는 운영자 인증으로 확인할 수 없었고 기존 역할 자격 경로의 내부는 권한상 읽을 수 없었다. |
| GH2·GH3 | 별도 Guardrail App, Contents·Pull requests 읽기와 Checks 쓰기, 현재 PR head의 독립 승인 때만 `ieo-independent-verdict` 성공 | 시험 SHA의 발행 App 증거 없음. main의 관측된 체크는 GitHub Actions App 15368의 `repository-smoke`다. 실제 Guardrail App ID 및 역할 단기 자격 바인딩이 필요하다. |
| GH4 검사 | `repository-smoke`와 독립 App ID를 고정한 `ieo-independent-verdict`, 수동 승인 0건 | 순서 조건에 따라 대기. 현재 승인은 0건이며 독립 시험 체크가 입증되는 시점에 기존 필수 검사와 독립 검사 둘을 App ID로 지정한다. |
| GH4 Actions | 외부 허용은 `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1`만 | API 쓰기 후 다시 읽은 값은 enabled=true, allowed_actions=selected, github_owned_allowed=false, verified_allowed=false, patterns_allowed에 지정 SHA 한 건이다. 보호된 main SHA는 `2ab9d8760012516f37674a9446ca2fb2699973c0`이며 열린·닫힌 시험 PR 목록은 비어 있었다. |
| GH5·L02 | 정책 소유자와 제안자 기록, 독립 기대값 사전 동결 | 이 기록과 L02 해시로 보존했다. 실제 구성 manifest는 App 확인 후 별도로 고정한다. |

역할별로 기존 App 또는 신규 설치의 slug·App ID·installation ID·실제 역할 적용 위치를 운영자가 확인한다. 신규 등록 시 개발 App에는 Contents/Pull requests 쓰기, Guardrail에는 Contents/Pull requests 읽기 및 Checks 쓰기를 각각 설정하고 두 App을 시험 저장소 하나에만 설치한다. App 키를 모델에 제공하지 않는다. 발급기 또는 호스트 비밀 저장소의 안전한 경로만 참조하고 토큰·개인 키는 기록하지 않는다.

모델 호출과 시험 PR 생성은 0건이다. Claude Code의 문서에서 예상 비용·턴 제한과 사용량 관측은 확인했지만, 구독 경로의 실제 요청 전에 과금 기준 및 cache read 누적 상한을 강제할 근거는 확인되지 않았다. EARLY-01과 04-03 모두 호출 대기다. [Actions 설정 API](https://docs.github.com/en/rest/actions/permissions) · [Claude CLI](https://code.claude.com/docs/en/cli-reference) · [L02 동결 기준](L02-EXPECTATIONS.md)
