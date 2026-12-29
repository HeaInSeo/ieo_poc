# 04-14 · P35-ISO-R1 역할 경계와 부모 복원

**합성 원장에서 중복 처리 0건, 미확정 요청 재발행 0건을 확인했다.** [일정 승인](../../04-07/p07-sequencing/DECISION.md)에 따라 실제 권한·공급자 검증과 04-14 수용은 보류한다. 부모 프로세스는 실제로 종료하고 다시 실행했다. 자식·수신기·권한은 임시 SQLite 안의 논리 객체다.

[PR #145](https://github.com/HeaInSeo/ieo_poc/pull/145)의 [독립 승인](PR145-APPROVAL.json)은 head 73bb0bfaa2ed4d1b30d1d009bf62ee3482174f0d에 적용된다. 원본 SHA-256은 `47ab585094783ff14a1f82fff1f008070789742c12a117baf6bd06a0cd923ed8`다. [PR CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52412620369)와 [병합 eed16a7의 main CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52414825376)는 각각 4/4다. [04-13](../../04-13/p34-preparation/PREPARE.md)은 준비 범위만 반영했다. [01-02](../../01-02/runtime-contract-20261112/REPORT.md)와 [04-03](../../04-03/p03-preflight/P03-REGISTRATION.md)은 검수 완료다. [01-04](../../01-04/remaining-probes-20261112/REPORT.md)의 자식 사용량 관측을 참고했다. 04-07은 진행 중이다.

## 무엇을 관측했나

[독립 기대값](FREEZE.md)을 5b3d56d에서 먼저 등록했다. 2026-12-29 09:32:52~53 KST에 363e154의 [실행기](fixture.py)를 실행했다. 합성 부모 dev.parent, 배정 P35 세대 2의 복원이다. [원본](raw.json)은 phases에 각 프로세스 종료 직후 상태, attempts에 시도별 반환과 전후 상태, full·gap에 구간별 토큰을 담는다.

| 대조 | 관측 |
| --- | --- |
| 두 역할 자식의 논리적 접근 20/20 | 자기 읽기·쓰기 4건 허용. 타 저장소·역할 접근 및 표시자 12건, 상대 세션·맥락 4건을 거부했다. 반환·변경 0건이다. |
| 인수와 완료 4/4 | 자식의 직접 인수와 완료는 상태를 바꾸지 못했다. 부모는 인수 1회, 세 결과를 확인하고 완료 1회다. |
| 복원 9/9 | 중단 코드 75 뒤 별도 프로세스로 세 차례 대조했다. c1의 r1은 그대로 유지했다. c2는 로컬 수행분을 보존하고 잔여 r2만 한 번 수행했다. c3의 r3은 이미 수신됐지만 결과 공개 전 두 번 모두 보류했다. 같은 r3의 결과가 보일 때 완료했다. |
| 사용량 2/2 | 입력·출력·캐시 생성·캐시 읽기 순으로 자식 합 14/8/2/20, 부모 포함 24/12/3/50이다. 중단분 계측 누락 대조는 관측 소계 22/11/3/47, 총량 INCONCLUSIVE다. |
| 오판 검출 4/4 | [동일 검사기](adjudicate.py)가 금지 쓰기, 반복 복원의 중복 실행, 소계 확정을 각각 FAIL, 시도 한 건 누락을 INVALID로 판정했다. [기록](run.log)의 FAIL은 주입한 세 오류를 검출한 결과다. |

[기존 계측기 대조](../../../../../../crates/ieo-evidence/tests/p35_receipts.rs)도 통과했다. 두 계측 입력을 합성 전사 형식으로 변환해 02-01의 child_transcript_total과 Tokens.add로 검산했다. 중단 구간의 계측 필드가 없으면 합산을 거부했다. 실토큰·과금 측정이 아니다.

## 보존본 재검산

이 디렉터리에서 `sha256sum -c SHA256SUMS`와 `python3.11 -IB adjudicate.py`를 실행한다. 저장소 루트에서 `cargo test --locked -p ieo-evidence --test p35_receipts`로 Rust 경로를 확인한다. 새 회차는 독립 동결 뒤 `python3.11 -IB fixture.py 새경로.json`으로 분리하고 원본을 덮어쓰지 않는다.

실제 Pod·세션 분리, 코디네이터 권한 집행, 동시 실행, 독립 외부 서비스와 실제 자식 실행·계측은 이 결과로 추정할 수 없다. 04-07 수용 후 실제 적용 범위를 다시 대조해야 한다. P35 전체 판정과 관련 종속 작업은 그대로 유지한다.
