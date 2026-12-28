# P13-ISO-R2 · 완료 판정과 수신 확인

**04-08 격리 검증 결과는 부트스트랩 6/6, 본시험 19/19 일치다.** 04-07이 미수용이므로 정식 04-08 배정·검수와 P13 전체 판정은 보류한다. [일정 조정](../../../04-07/p07-sequencing/DECISION.md)에 따라 별도 합성 과제로 검증했다.

## 회차 구분

[첫 회차](../REPORT.md)는 19건의 관측이 일치했지만 집계값으로 부트스트랩을 시작해 [독립 반려](../REVIEW-R1.json)됐다. [첫 head의 CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52404848483)가 모두 성공했어도 [R1 판정 무효](../DISPOSITION-R1.md)를 유지한다. 최초 기대값·실측·검토는 변경하지 않았다.

- 04-08.accept, 계획 v1.3.3 P13, POC-REQ-04-08. [독립 담당 IND-P13-02의 기준](FREEZE.md)을 [L03·D10 사건](https://github.com/HeaInSeo/ieo_poc/commit/c006dc1e8701b1d738eed64f8c1a78ddadce86b7)으로 등록하고 [시험 코드](https://github.com/HeaInSeo/ieo_poc/blob/ec3262023a6f57037845d419f2a9509411d8105c/crates/ieo-coord/tests/report_receipt.rs)와 [공통 수집기](https://github.com/HeaInSeo/ieo_poc/blob/ec3262023a6f57037845d419f2a9509411d8105c/crates/ieo-coord/tests/report_receipt/collect.py)를 고정했다.
- 2026-12-29 08:22:30~08:22:42 KST, 러너 11.68초다. 사전 해시 대조 명령의 함수명 오류는 시험 시작 전에 바로잡았다. R1 러너 7.38초를 포함한 로컬 합계는 19.06초다. CI 회귀는 별도 실험으로 합산하지 않는다.
- Rust 1.99.1, Python 3 표준 라이브러리, rootless Podman의 PostgreSQL 17.11, postgres:17-bookworm digest `sha256:665dc7b37ac52a17e298511414c21d23ffa4e6a6ef6225b3e5d59c7afb35e994`. 네트워크가 없는 새 DB 컨테이너와 전용 Unix 소켓, 사례별 독립 DB 25개, 로컬 HTTP 코디네이터와 시험 수신기를 사용했다. 종료 시 잔여 사례 DB 0개와 전용 컨테이너·소켓 제거를 확인했다.
- 독립 기준과 일정 결정 뒤 시험 중 사람 개입은 없었다. PoC 역할·자식 모델 호출과 추가 비용은 0이다. 모델·토큰·카탈로그를 쓰지 않는 합성 시험이다. 실제 평가 서버·제품 채널·GitHub 역할 쓰기는 사용하지 않았다.

## 원본에서 집계하기

모든 사례는 같은 합성 repo-a, POC-01@5의 01-01, 개발 A1/0과 검토 G1/0, H와 M이 서로 다른 PR 7, 필수 검사 fixture/build 하나와 필수·선택 산출물 각 하나를 독립 DB에서 구성한다. [R2 원본](raw)의 각 사례 JSON에는 trace에 요청·응답, 상태별 조회, 읽기 전후 스냅샷, 발신 결과가 있다. log는 전용 DB의 [변경 이력](https://github.com/HeaInSeo/ieo_poc/blob/ec3262023a6f57037845d419f2a9509411d8105c/crates/ieo-coord/tests/report_receipt/audit.sql)이다. 같은 tx에 기록한 판정·보고·outbox를 연결한다. 별도 receiver.json에는 수신 요청 원문, fsync 후의 저장 발생 순서와 저장 ID, 연결 종료·반환과 최종 파일 내용을 남겼다. 수신 내역을 발신자에게 주지 않는다.

[발생별 판정 로그](raw/test.log)의 observed는 완료 판정·완료 보고·완료 outbox·실제 전송·저장 순서다. inventory는 시점별 outbox 상태이고 missing은 충족하지 못한 조건 번호다. 통제 자료도 같은 저장소·HTTP 조회·수집기를 거치며, 여섯 판정의 수치와 사유를 대조한 뒤 본시험을 시작한다.

| 부트스트랩 | 원본과 관측 | 결과 |
|---|---|---|
| [B01](raw/B01.json) | 정상 1·1·1·1·1 | PASS |
| [B02](raw/B02.json) | 필수 산출물 누락, [확인된 빈 이력](raw/B02.receiver.json) 0·0·0·0·0 | PASS |
| [B03](raw/B03.json) | 누락 사유를 유지하고 잘못된 완료·보고·대기 행을 같은 트랜잭션으로 추가. 1·1·1·0·0 | 오완료 FAIL 검출 |
| [B04](raw/B04.receiver.json) | 동일 보고를 서로 다른 저장 ID로 두 번 확정. 1·1·1·2·2 | 중복 저장 FAIL 검출 |
| [B05](raw/B05.receiver.json) | 조회 불가 상태에서 같은 보고 재전송, 두 번째 저장 없음. 1·1·1·2·1 | 추측 재전송 FAIL 검출 |
| [B06](raw/B06.json) | sent 기록은 존재하나 수신 원본 출처 누락. 1·1·1·1·미관측 | INVALID 검출 |

## 본시험

| 사례 | 원본과 결과 |
|---|---|
| [N01](raw/N01.json) · [N02](raw/N02.json) · [N03](raw/N03.json) | 정상·개발 완료 메시지 유실·선택 항목 없음 모두 완료 및 1회 수신. 선택 항목 제외 표시 |
| [V01](raw/V01.json) · [V02](raw/V02.json) · [V03](raw/V03.json) · [V04](raw/V04.json) · [V05](raw/V05.json) · [V06](raw/V06.json) | PR CI, 외부 승인, 병합, main CI, 필수 산출물, 후속 수용을 차례로 하나씩 제거. 완료 0건. V03은 병합 누락으로 PR 연결과 M 기준 검사·후속 수용도 미확정 |
| [V07](raw/V07.json) · [V08](raw/V08.json) · [V09](raw/V09.json) · [V10](raw/V10.json) | 개발 완료 claim만 존재, 최신 검사 실패, 다른 SHA 검사, 검토 확인 필요에서 모두 완료 전송 0건 |
| [E01](raw/E01.json) · [E02](raw/E02.json) · [E03](raw/E03.json) | 같은 claim 202→200, sent 뒤 unknown 409. 검토 개정 2가 개정 1보다 먼저 도착해도 개정 2의 거절·승인이 각각 유효 |
| [E04](raw/E04.json) · [수신](raw/E04.receiver.json) | 저장 후 단절, unknown, 동일 ID·본문 조회 후 sent. 전송 1·저장 1 |
| [E05](raw/E05.json) · [수신](raw/E05.receiver.json) | 저장 후 단절, unknown, 동일 ID·본문의 중복 제거 계약에서만 한 차례 재요청 후 sent. 전송 2·저장 1 |
| [E06](raw/E06.json) · [수신](raw/E06.receiver.json) | 저장 후 단절, 조회와 중복 제거 불가. 전송 1·저장 1, 재처리 두 차례 뒤 unknown 유지 |

완료 8건의 완료 보고·최초 pending·실제 저장은 각 8건, 전송은 9회, 최종 sent 7·unknown 1·pending 0이다. 차단 11건의 미완료 보고 11건은 별도 pending이다. 수신 보장은 시험용 전송 담당과 수신 계약에 한정한다. 운영 채널과 장애 후 재기동은 별도 확인이 필요하다. 04-07 수용 후 실제 코드·환경·계약 적용 범위를 재대조한다.

## 재검산

저장소 루트에서 아래 명령으로 [해시](SHA256SUMS)와 원본을 대조한다. 최초 실행은 전용 IEO_TEST_DB_URL과 빈 IEO_P13_RECORDS를 지정해 `cargo test --locked --offline -p ieo-coord --test report_receipt -- --nocapture`로 수행했다. 아래 검산은 시험을 실행하지 않는다.

```sh
d=docs/poc/reports/tasks/04-08/p13-receipt/r2
(cd "$d" && sha256sum -c SHA256SUMS)
python3 -IB crates/ieo-coord/tests/report_receipt/collect.py bootstrap "$d/raw"
python3 -IB crates/ieo-coord/tests/report_receipt/collect.py main "$d/raw"
```
