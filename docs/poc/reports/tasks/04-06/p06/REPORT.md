# 04-06 P06 격리 시험 결과

동결 계획 `f4e042a`의 세 조건을 격리 PostgreSQL, 로컬 bare Git 수신기와 loopback GitHub HTTP 모의 수신기로 검증했다. 모델 호출과 실제 GitHub 쓰기는 0건이다. 검토 수명주기 전체 시험 6/6을 통과했다. [동결 계획](PLAN.md) · [실행 원본](evidence/review-lifecycle.txt)

| 조건 | 관측 |
| --- | --- |
| 미전송 및 자격 복구 | 요청 `correction`에서 자격 파일을 제거해 자격 만료 상태를 모의했다. HTTP 503, 수신기 HTTP 접근 0건, Git pre-receive 0건, post-receive 0건, 영속 의도 0건을 확인했다. 자격 복구 뒤 같은 요청 ID로 허용된 Git 쓰기에서 pre-receive와 post-receive가 각각 1건이었다. 최종 ref가 후보 SHA와 일치했다. 이 쓰기의 응답 영수증 저장 장애도 기존 시험대로 대조했다. |
| 응답 유실과 독립 진행 | `merge-lost`의 PR 7·승인 head·병합 SHA를 수신기가 journal에 기록하고 fsync한 뒤 HTTP 응답을 쓰기 전에 연결을 닫았다. 코디네이터 HTTP 워커를 종료하고 같은 DB로 새 서버를 띄웠다. 같은 키와 새 키로 재요청하고 불완전한 원격 증거로 두 차례 대조해도 결과는 `unknown`이었다. 수신기 반영 1건, 의존 쓰기 0건, A 후속 배정 0건을 유지했다. 그 사이 B의 독립 배정·검사·수용 판정이 완료됐고 DB 사건 `verdict-repo-b-p06-b-done`을 확인했다. |
| 증거 공개 뒤 단일 인수 | 올바른 병합 커밋 부모 증거를 공개한 뒤 두 대조 요청을 동시에 시작했다. 같은 확인 결과를 반환했고 영속 확인 의도는 1건이었다. 이후 수용 판정 사건에 연결된 `P06-A2` 배정이 1건으로, 공개부터 이 시점까지 69ms였다. 10초 관측 창 이내였다. 판정 재요청과 후속 주기 대조 뒤에도 배정 1건, 원 요청 추가 쓰기 0건을 유지했다. |

대조와 수용 판정 요청은 시험 바이너리 `review_lifecycle`(PID 1072929)가 시작했다. 후속 인수는 코디네이터의 실제 수용 사건 처리기가 자동으로 생성했다. 이번 회차에서 외부 증거 공개를 감지하고 GitHub 대조를 처음 시작한 주체는 시험 드라이버였다. 무인 GitHub 대조 스케줄러는 이 증거로 판정할 수 없다.

초기 fixture는 B 작업 ID가 A와 충돌해 등록 단계에서 차단됐다. B의 고유 ID `00-02`를 사용해 재실행했다. 시험 기대값은 유지했다. [초기 fixture 로그](evidence/fixture-task-id-conflict.txt)

재현은 격리 PostgreSQL을 띄우고 `IEO_TEST_DB_URL`을 설정한 다음 `cargo test --locked -p ieo-coord --test review_lifecycle -- --nocapture`를 실행한다.
