# EARLY-01 App 연결 준비

2026-11-29 사용자 확인을 기존 GH1~GH5 및 L02 기록과 대조했다. main과 원장의 다음 작업은 `feec577`의 04-03이며 실제 순서는 EARLY-01 → 04-03이다. 시험 저장소는 `HeaInSeo/ieo_poc_test`, 저장소 ID 1455008847, 기준 SHA `2ab9d8760012516f37674a9446ca2fb2699973c0`이다.

| 역할 | slug | App ID | 설치 ID | 공개 봇 사용자 ID |
| --- | --- | ---: | ---: | ---: |
| 개발 | heain-ieo-poc-dev | 5977548 | 187115960 | 362672181 |
| Guardrail | heain-ieo-poc-guardrail | 5977700 | 187117175 | 362676984 |

사용자 사전 점검의 두 설치 모두 읽기 전용이고 기준 SHA를 읽었다. 수명은 각각 3,600초이며 회수 204, 회수 후 재사용 401이다. 이 근거에는 쓰기·Checks 발행 결과가 없다. 자격 파일 권위와 로그는 호스트의 지정 GitHub App 디렉터리에 유지한다. 이 저장소에 키·토큰을 넣지 않는다.

## 설정과 경로

기존 설정의 repo 키 `ieo-poc-test` 및 `push_token_file` 경로를 재사용한다. 운영 배치 전 설정 후보는 호스트 파일에 `development_app`(app_id, installation_id, repository_id, user_id, key_file) 및 `guardrail_app`(app_id, installation_id, repository_id, key_file, token_file)을 더하는 형태다. 사용자 지정 기준 디렉터리 아래 각 역할의 `app.pem`과 `installation.token`을 연결한다. 비밀 자료와 토큰 파일은 코디네이터만 읽는다. Guardrail 코디네이터 자격에만 `github:check` 권한을 추가한다. 개발 모델에는 App 키나 설치 자격 자체를 넘기지 않는다.

Push 인가는 현재 배정·의미 검토·PR·브랜치 및 개발/교정 단계를 기존 경로에서 다시 확인한다. 그 뒤 저장소 ID 하나와 Contents/Pull requests 쓰기만 요청한다. 코디네이터는 기존 token 파일에 저장해 쓰고 작업 뒤 회수한다. 검토 대기 등 쓰기 불허 상태로 전환할 때도 남은 토큰 회수 성공이 선행한다. 불명확한 발급과 회수는 보류하며 자격을 재발급해 덮지 않는다.

독립 검사 엔드포인트는 Guardrail 자격, 현재 양 역할의 배정, 승인된 SHA와 실제 PR head, 숫자 리뷰 주체를 검사한다. PR 작성자와 개발 App 봇은 제외한다. 서로 다른 Guardrail 설치 자격으로만 Checks 쓰기를 요청한다. 응답의 실제 App ID·이름·head·결과가 일치해야 기록한다. 검사의 응답이 유실되면 같은 키 범위의 재발행을 막는다.

## 검증과 실제 대기

격리 PostgreSQL·HTTP와 가짜 GitHub App 교환 시험에서 검토 수명주기 7/7을 통과했다. 최초 허용 push 경로가 발급과 회수를 했고, 모의 잔존 자격은 Pending 전환 전에 회수됐다. Pending push·미승인 검사·개발의 검사 요청은 차단됐다. 승인 뒤 모의 Guardrail에서만 지정 SHA에 검사 1건이 발행됐으며 같은 판정의 재요청은 기존 결과를 돌려줬다. [격리 로그](github-app-replay.log.gz)

원격에 사전 승인된 시험 PR/head와 독립 판정 기록이 없어 실 App의 성공 체크를 발행하지 않았다. 기존 코디네이터 push 경로는 이미 기록된 PR이 필요하다. 다음 실제 대조에는 시험 PR의 정확한 head와 개발 App 봇·PR 작성자 집합 밖의 독립 판정이 필요하다. 조회에서 실제 App 5977700의 성공 체크가 확인된 뒤 기존 승인에 따라 필수 검사로 바인딩한다. 외부 Actions 목록은 이미 적용됐다. 배포, 시험 저장소 쓰기, 실제 모델 호출은 각각 0건이다. 사전 토큰 상한을 증명해야 한다는 실행 조건도 계속 적용한다. [GitHub 정책](GITHUB-POLICY.md) · [동결 L02](L02-EXPECTATIONS.md)
