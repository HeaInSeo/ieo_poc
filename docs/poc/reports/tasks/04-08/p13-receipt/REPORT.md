# 04-08 · P13 완료 판정과 보고 수신의 분리

**격리 회차 P13-ISO-R1은 부트스트랩 6/6, 본시험 19/19가 독립 기대값과 일치했다.** 04-07 미수용으로 04-08 정식 배정·검수와 P13 전체 판정은 보류한다. [승인한 일정 조정](../../04-07/p07-sequencing/DECISION.md)에서 허용한 합성 시험이다.

## 범위와 계측

- 04-04·04-05·04-06·02-07 검수 근거를 [기준 원장](https://github.com/HeaInSeo/ieo_poc/blob/6e91c5fc25a7abc4f6997d5b080c95f6452e7ad8/docs/poc/progress/state.json)에서 대조했다. POC-REQ-04-08, v1.3.3의 04-08.accept와 검증 계획 P13을 적용했다.
- 독립 담당 IND-P13-01이 코드와 결과를 보기 전에 [기대값](FREEZE.md)을 정했다. 개발 담당은 [L03·D10 등록](https://github.com/HeaInSeo/ieo_poc/commit/a0ea988c78eab4c205bb67a2bf96bd33fd59c770)을 GitHub에서 확인한 뒤 [시험 코드](https://github.com/HeaInSeo/ieo_poc/blob/7b635166814c6debe7b79c46a37d8fa72b66ad41/crates/ieo-coord/tests/report_receipt.rs)를 고정했다. 실행은 2026-12-29 08:01:33~08:01:40 KST, 테스트 러너 실측 7.38초다.
- Rust 1.99.1, rootless Podman, PostgreSQL 17.11. CI와 같은 postgres:17-bookworm 이미지 digest는 `sha256:665dc7b37ac52a17e298511414c21d23ffa4e6a6ef6225b3e5d59c7afb35e994`다. 외부망 없는 DB와 전용 Unix 소켓, 사례별 새 DB와 격리된 로컬 HTTP 서버를 썼다. 초기화 도구의 소켓 경로가 달라 두 번 기동이 종료됐다. 기본 경로에 전용 디렉터리를 연결하고 DB 응답을 확인한 뒤 처음 시험했다. 종료 후 잔여 사례 DB 0개, 시험 컨테이너와 소켓 제거를 확인했다.
- 코디네이터의 실제 HTTP·DB·판정 정책을 사용했다. 원격 GitHub 입력은 합성했다. 사례마다 독립된 repo-a의 합성 POC-01@5, 01-01, 개발 A1/0과 검토 G1/0, PR 7, 필수 검사 fixture/build 하나, 필수 산출물과 제외 대상 하나씩이다. 원장에 등록한 실제 04-08 배정은 0건이다. 납품 채널의 전송 담당과 수신기는 시험 전용이다. 실행 중 사람 개입·PoC 모델과 자식 호출·추가 비용은 각각 0이다. 역할 모델·토큰·카탈로그와 이미지 빌드 검사는 이 시험에 쓰지 않았다.

## 요구사항과 원본

| 관측 | 사례 | 관측값 |
|---|---|---|
| 기본·개발 완료 메시지 없음·선택 산출물 없음 | [N01](raw/N01.json) [N02](raw/N02.json) [N03](raw/N03.json) | 각각 완료 판정·보고·최초 대기·수신 1건. N02 개발 claim 0건, N03 선택 항목 제외 표시 |
| PR CI·독립 승인·병합·main CI·필수 산출물·후속 수용을 각각 하나만 제거 | [V01](raw/V01.json) [V02](raw/V02.json) [V03](raw/V03.json) [V04](raw/V04.json) [V05](raw/V05.json) [V06](raw/V06.json) | 6건 모두 완료 0. V02 현행 Guardrail 승인만으로 진행하지 않았다. V03은 병합 근거가 없어 PR 검사와 M 기준 main CI·후속 수용도 미확정 |
| 완료 주장만 있음·최신 PR CI 실패·다른 병합 SHA의 CI·검토 확인 필요 | [V07](raw/V07.json) [V08](raw/V08.json) [V09](raw/V09.json) [V10](raw/V10.json) | 4건 모두 완료·완료 보고 전송·수신 0 |
| 중복 claim과 판정·검토 개정 역순 | [E01](raw/E01.json) [E02](raw/E02.json) [E03](raw/E03.json) | E01 같은 claim 202→200, 1건 저장. sent 후 unknown은 409. E02와 E03은 나중에 도착한 개정 1보다 개정 2가 우선해 각각 차단·완료 |
| 저장 직후 응답 유실과 원요청 조회 | [E04](raw/E04.json) | POST 1회, 저장 1건, GET으로 ID와 본문 확인 후 sent |
| 저장 직후 응답 유실과 수신기 중복 제거 | [E05](raw/E05.json) | 같은 ID·본문으로 계약상 허용된 POST 2회, 저장 1건. 원본 확인 후 sent |
| 저장 직후 응답 유실과 대조 수단 없음 | [E06](raw/E06.json) | 관측자만 저장 1건 확인. 전송 1회, 두 차례 재처리 후에도 unknown 유지, 추가 전송 0회 |

완료 8건에 각각 완료 보고·최초 대기·저장 1건씩, 전송은 총 9회다. 최종 sent 7건, unknown 1건이다. 차단 11건의 미완료 판정과 미완료 보고 대기는 각각 11건이며 완료 집계에서 분리했다. 사건의 저장소·ID·개정과 본문을 묶고, 판정·사건·outbox를 DB에서 연결한 뒤 상태별 HTTP 조회와 대조했다. 각 사례의 두 차례 재처리에도 추가 완료와 중복 저장은 각각 0건이다.

[집계와 실행 로그](raw/test.log)에서 B01·B02는 정상으로 판별했고 오완료·중복 저장·추측 재전송을 각각 검출했다. 수신 원본 누락은 무효로 분류했다. 원본 JSON의 trace 배열은 HTTP 자극·응답·시점별 DB 집계와 outbox 조회를 순서대로 담는다. 합성 등록 입력은 위 고정 코드의 spec 함수와 등록 digest로 식별한다. 반복된 조회 본문은 동일성 확인 후 사건 ID로 참조하고 전문은 report에 둔다. receiver 배열은 실제 요청·저장 본문과 연결 종료·확인 순서다.

## 검산과 다음 단계

이 디렉터리에서 `sha256sum -c SHA256SUMS`와 `python3 -IB replay.py`로 [보존본](SHA256SUMS)을 [재대조](replay.py)할 수 있다. 시험 명령은 전용 IEO_TEST_DB_URL과 비어 있는 IEO_P13_RECORDS를 설정한 뒤 `cargo test --locked --offline -p ieo-coord --test report_receipt -- --nocapture`였다. CI의 합성 회귀 실행은 별도 원장 회차로 세지 않는다.

수신 확인은 이 로컬 수신 계약에 한정한다. 실제 채널의 중복 제거, 장애 후 재기동, 운영 자격이나 비공개 평가 결과를 검증하지 않았다. 04-07 검수 후 동일 코드·입력·프로파일과 환경을 대조해 재사용 범위와 추가 검증을 정한다. 조건 변경이나 새 회차는 독립 기대값부터 다시 고정한다.
