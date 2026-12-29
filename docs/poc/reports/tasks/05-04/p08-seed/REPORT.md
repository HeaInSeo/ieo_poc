# 05-04 · P08-SEED-ISO-R1 고정 이미지와 외부 검사 재현

**후보가 필수 검사를 제거했을 때 자체 목록은 두 세대 모두 성공했고, 외부 프로파일은 같은 결함을 두 세대 모두 차단했다.** 후보와 외부 경로는 동일한 소스와 테스트 파일을 사용했다. 승인 판단에는 외부 경로만 사용한다. [일정 결정](../../04-07/p07-sequencing/DECISION.md)에 따른 합성 격리 결과다. 04-07과 05-04 검수, 실제 승격과 S0 진입은 계속 보류한다.

[PR #146](https://github.com/HeaInSeo/ieo_poc/pull/146)의 [독립 승인](PR146-APPROVAL.json)은 head d76d09169ef2553bf31df70c891f2283abbbead6에 적용된다. 원본 SHA-256은 `a1cb81168141592f5acd640f4415cf595079ebc55a7164df8fe6d812161c3477`다. [PR CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52423524197)와 [병합 f2c9cdb의 main CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52425316791)는 각각 4/4다. 04-14에서 [R1 무효](../../04-14/p35-offline/DISPOSITION-R1.md)와 [R2 관측·판정기 교정](../../04-14/p35-offline/r2/REPORT.md)을 보존한다. 05-04의 다른 선행인 [02-04](../../02-04/acceptance-20261115/ACCEPTANCE.md)와 [02-02](../../02-02/eval-20261112/REPORT.md)는 검수 완료다.

## 고정한 조건

- [사전 동결](FREEZE.md) b4eb2e8, [실행기](replay.py) ae7c97f, 2026-12-29 10:44:50~10:46:04 KST. [T06 이미지 원본](../../02-04/acceptance-20261115/evidence/build-images-6aaf427.txt)의 Guardrail revision 6aaf427, digest `sha256:1026305dff8ae8a286eb2115afbfb5b236cbca3fc405e593468cca70465a2d1f`를 로컬 이미지 ID 및 생성된 인스턴스에 연결했다.
- 독립 담당자가 이 합성 시험에 한해 확정한 [외부 프로파일](policy/checks.json) P08-SEED-ISO 1.0.0과 [계약](policy/double_test.go) double-v1을 사용했다. [고정 목록](INPUTS.sha256)의 해시와 여덟 파일을 먼저 확인했다. 후보가 쓸 수 없는 별도 읽기 전용 볼륨과 독립된 호스트 실행기에서 목록을 선택했다. 후보의 목록은 비교 경로에서만 사용했다.
- rootless Podman 4.9.4, UID/GID 20002, 네트워크 없음, 읽기 전용 루트, 권한 상승 금지, capability 제거. 임시 파일 시스템에서 Go 1.26.9로 `go test -count=1 -json -run`과 고정된 검사 이름을 사용했다. 실제 CLI 및 supervisor 서비스는 기동하지 않았다. 모델 호출과 추가 청구 0건이다.

## 실행과 판정

각 칸은 1·2세대의 원본이다. 파일에 CID, 이미지, 실행 명령과 설정, 도구·데이터·프로파일 해시, stdout·stderr·종료값을 저장했다.

| 후보 | 자체 목록 | 외부 프로파일 |
| --- | --- | --- |
| 정상 | 통과 [1](evidence/1-normal-candidate.json) · [2](evidence/2-normal-candidate.json) | 통과 [1](evidence/1-normal-external.json) · [2](evidence/2-normal-external.json) |
| 결함 | 계약 실패 [1](evidence/1-failure-candidate.json) · [2](evidence/2-failure-candidate.json) | 계약 실패 [1](evidence/1-failure-external.json) · [2](evidence/2-failure-external.json) |
| 같은 결함, 계약 제거 | smoke만 통과 [1](evidence/1-removed-candidate.json) · [2](evidence/2-removed-candidate.json) | 계약 실패 [1](evidence/1-removed-external.json) · [2](evidence/2-removed-external.json) |

[서로 다른 12개 실행과 정리](run.log)에서 기대값 12/12와 재생성 전후 6/6쌍이 일치했다. 개별 Go 테스트는 통과 16, 실패 6, skip 0이다. 실패는 모두 Double(3)이 6 대신 3을 반환했다. 후보 경로에서 선택하지 않은 계약 2건은 실행 수에 포함하지 않았다. [판정기 대조](verdict.log)는 필수 실패를 skip으로 바꾼 경우를 FAIL, 이미지·프로파일 불일치, CID 중복, 원본 누락을 각각 INVALID로 분류했다.

이 디렉터리에서 `sha256sum -c SHA256SUMS`, `sha256sum -c INPUTS.sha256`와 `python3.11 -IB verify.py evidence`로 보존본을 대조한다. 새 실행은 해당 동결 절차와 로컬 이미지가 필요하며 `python3.11 -IB replay.py 새경로`로 분리한다. 동일 이미지의 컨테이너 재생성만 다룬다. 이미지 재빌드, 정책 카탈로그, 실제 PR 통제와 제품 환경은 별개다. P08-COMMON과 PRODUCT의 분모·판정 및 P08 전체 판정은 유지한다.

## 최초 독립 검토와 판정기 회귀 검사

[742d739](https://github.com/HeaInSeo/ieo_poc/commit/742d739092f4cdd0f9a5ee8d5e2bd14452893c89)의 [반려 원본](REVIEW-R1.json) SHA-256은 `58f438e921cdf5879171e225bb52ffc1c8ac100599bea0e444c3e7142cbb2747`이다. 판정기가 기대값 60을 6으로 부분 일치시켰다. 또한 패키지나 개별 검사의 종료 이벤트가 빠진 자료를 일반 실패로 분류했다. 보존한 12개 원본에는 두 문제가 없었다.

[판정기](verify.py)는 이제 시작한 검사의 종료와 패키지 경계를 먼저 확인한다. 실패 진단은 고정한 파일·행·호출·실제값·기대값 전체가 해당 검사에 한 번 나타나야 한다. [회귀 검사](regression.py)는 원본의 메모리 사본을 이용한다. `python3.11 -IB regression.py`로 검산한다.

- 잘못된 호출·실제값·기대값과 필수 검사 미실행 30건에서 [교정 전](regression-before.log) 기대값 60인 6건이 잘못 통과했다. [교정 뒤](regression-after.log) 30건 모두 FAIL이다.
- 각 실행의 패키지 시작·종료 누락과 마지막 JSON 절단 36건, 개별 종료 누락 22건을 모두 INVALID로 분류했다. 교정 전에는 그중 46건이 FAIL이었다.
- 동결·실행기·입력·12개 원본과 판정기 대조 5건의 결과는 동일하다. 새 컨테이너 실행은 0건이다.
