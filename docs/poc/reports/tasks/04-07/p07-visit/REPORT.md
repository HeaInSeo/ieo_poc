# 04-07 방문 전 준비 기록

[현장 카드](VISIT.md) · [진척 원장](../../../../progress/RESUME.md) · [허용 범위](../p07-sequencing/DECISION.md)

2026-12-29 KST에 현장 복구 경로 확인과 변경 전후 비교를 준비했다. 방문 시각은 미정이다. 재방문에 2~3시간에서 반나절 이상 걸릴 수 있어 현장 조치와 예상 중단부터 운영자에게 알린다. 이번 준비에는 대상 서버 접속·변경·재부팅, 평가 자료 접근, PoC 역할 전송, 유료 자원 추가가 없었다. 아래 예행은 운영 도구의 합성 회귀 시험이다. 새 P07 실험·수용·실제 배정으로 집계하지 않는다.

## 조회 도구

**현장 운영자만 선택적으로 사용한다.** 기존 운영 계정이 신뢰하는 도구·인증 설정과 권한을 사용한다. 운영자가 대상 장비와 현행 클러스터를 먼저 확인한다. 이름 양끝의 공백이나 제어 문자 등 모호한 입력은 조회 전에 거부한다. 같은 이름의 다른 환경, 임시 kind 클러스터, 자동 선택된 잘못된 대상에서는 실행하지 않는다. 권한을 늘리거나 root로 실행할 필요가 없다. 기존 읽기 권한이 부족하면 보류한다.

현장에서 고정 커밋의 [observe.py](observe.py) 한 파일을 운영자가 직접 확인하고, 운영자 소유 디렉터리에서 아래 명령을 한 줄씩 실행한다. 파일 지문이 다르면 즉시 중단한다. 변경 전 로컬 표본의 64자리 지문은 연결이 끊겨도 볼 수 있게 관리 PC에만 보관한다. 비교할 때는 변경 전 지문만 사용한다.

```sh
echo 'b5a3fb1fd34be212972ea4b2e78635d05cf986a1ebc2efa37aec25d68806016e  observe.py' | sha256sum -c -
kubectl config current-context
python3 -IB observe.py --observe
```

승인된 변경 후 같은 장비와 컨텍스트에서 파일 지문을 다시 확인한다. Bash에서 아래 첫 줄을 실행하고 변경 전 지문 64자리만 붙여 넣어 Enter를 누른 뒤 두 번째 줄을 실행한다.

```sh
read -r -p '변경 전 표본 지문 > ' before
python3 -IB observe.py --observe --compare "$before"
```

- 조회는 [virsh](https://libvirt.org/manpages/virsh.html)의 읽기 전용 시스템 연결과 [kubectl get](https://kubernetes.io/docs/reference/kubectl/generated/kubectl_get/)의 [JSONPath 출력](https://kubernetes.io/docs/reference/kubectl/jsonpath/)을 사용한다. 로컬 CLI가 자체 캐시를 갱신할 수 있다. 운영자 승인이나 설정 변경을 수행하는 기능은 없다.
- 지문에는 현재 컨텍스트 이름, 실행 중 VM UUID, Ready 노드 UID·부팅 ID, Bound PVC UID·볼륨 이름, Deployment UID·목표·준비 복제 수를 정렬해 반영한다. 출력은 집계와 지문에 한정한다. 준비 복제 수가 누락되면 미확인으로 집계한다. 이 집계는 기존 배포의 원인이나 건전성을 판정하지 않는다.
- `SAMPLE_ONLY`는 최초 표본이다. `SAMPLE_EQUAL`은 두 표본의 조회 항목만 같다. 둘 다 종료 코드 0이다. `HISTORICAL_COUNTS_DIFFER`는 과거 수량과 차이가 있다는 참고 표시다. `SAMPLE_CHANGED`(1)는 원인 확인, `NO_COMPARISON`(2)은 대상·권한·응답·준비 상태 확인이 필요하다. 비정상 종료나 누락도 보류한다.
- 순차 조회이므로 시점 간 변화와 짧은 중단을 놓칠 수 있다. VM과 노드의 일대일 귀속, PVC 내부 데이터, 서비스와 계정 권한, 실제 복구 가능 여부를 증명하지 않는다. 비교 성공으로 [현장 카드](VISIT.md)의 확인 절차를 생략하지 않는다. 사전 표본을 잃으면 사후 표본으로 대체하지 않는다.

## 근거와 한계

- GitHub [시험 브랜치 31e0d80](https://github.com/HeaInSeo/ieo_poc/blob/31e0d803d36c3c4eb5cb2abce5f02bdcac76b8ab/docs/poc/reports/extra/X-06/host-cgroup-v2-20261226.md)의 [당시 집계 사본](X06-SOURCE.json)을 원본과 대조했다. 12월 26일 실행은 제품 57fa7cb에서 157쌍 일치였다. 호스트 전환 뒤 임시 CPU 위임을 회수했다. 당시의 위임이나 현재 서비스 상태를 추정하지 않는다. kind 재실행은 이번 준비에 포함하지 않는다.
- [기본 검증](../p07/REPORT.md), [역할 격리](../p07/S0-RESULT.md), [GitHub 실측](../p07/GITHUB-20261228.md)을 보존했다. [과거 접근 판정](../p07/VAULT-ACCESS.md)으로 현재 권한을 확정하지 않는다. T08 A2는 HOLD=NO_RETRY다. [별도 한도 검증](../../04-15/p05-q/REPORT.md)은 자연 한도 사건 대기다.
- [#148](https://github.com/HeaInSeo/ieo_poc/pull/148)의 [승인 원본](PR148-APPROVAL.json)과 head 1b6b220, [PR CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52434697270/attempts/2) 4/4, 병합 3cfb6f0의 [main CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52438471251) 4/4를 대조했다. [첫 CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52434697270/attempts/1)의 정산 잠금 실패는 재현되지 않아 원인 미확정이다. 원장의 검수 완료는 36/73을 유지한다.

## 격리 예행

[교정 후 검증 기록](validation-r2.txt)과 [파일 지문](SHA256SUMS)을 보존했다. Python 3.6.8과 3.11.13에서 각각 [합성 단위 시험](test_observe.py) 9/9, [CLI 예행](rehearse.py) 5/5를 확인했다. 같은 시험을 두 환경에서 확인한 결과다.

| 상황 | 확인 결과 |
|---|---|
| 첫 조회와 순서가 바뀐 같은 입력 | 집계·지문만 출력, 순서 변화로 불일치하지 않음 |
| 수량이 같은 VM·노드·부팅·PVC·볼륨·배포·컨텍스트 교체 | 전후 지문 다름 |
| 중복 식별자, 비정상 Ready·Bound, 빈 목록, 권한 오류·시간 초과 | 비교 중단, 오류 원문 미출력 |
| 공백 하나로 구분되는 두 컨텍스트 | 현재 컨텍스트 확인 뒤 종료 코드 2, VM 및 클러스터 조회 명령 0건 |
| 실제 CLI의 합성 응답 | 최초 표본, 같은 표본, 노드 부팅 ID 교체, Ready 미확인 순서로 0·0·1·2 |

최초 예행은 개발 샌드박스의 소켓 제한으로 수신기 시작 전에 중단됐다. 이후 임시 홈과 자격 없는 합성 설정으로 kubectl 1.35.0을 루프백 수신기에 연결했다. virsh 8.0.0은 내장 시험 드라이버의 VM 1대를 사용했다. 실제 호스트와 클러스터는 미조회다. 예행 재현에는 개발 환경에서 아래 명령만 사용한다.

```sh
sha256sum -c SHA256SUMS
python3 -IB test_observe.py -v
python3 -IB rehearse.py
```

## 독립 검토와 교정 이력

[최초 제출 cfd61a4](https://github.com/HeaInSeo/ieo_poc/commit/cfd61a48b2840fd3b4cfda041f56dc0f875eab29)의 [단위 8/8과 CLI 4/4](validation.txt)는 [독립 검토 반려](REVIEW-R1.json)로 설치 근거에서 제외했다. 첫 [CI](https://github.com/HeaInSeo/ieo_poc/actions/runs/52492908759)와 교정본 CI를 구분한다.

1. R1-1. 현재 컨텍스트 양끝의 공백을 지우면 다른 환경의 표본을 비교하고도 일치할 수 있었다. 이전 구현에 새 단위 시험을 적용해 두 Python 버전 모두 6가지 입력 중 5가지에서 기대와 다른 동작을 재현했다. 교정본은 CLI가 붙인 줄바꿈 하나만 제거하고, 공백이 양끝에 남거나 제어 문자 등이 있으면 비교를 보류한다. 두 컨텍스트를 넣은 실제 kubectl의 합성 설정에서도 현재 이름만 읽고 멈췄다.
2. R1-2. 방문이 필요한 작업과 예상 중단·복구 시간을 방문 전에 안내하는 절차를 카드와 인계에 복원했다. 첫 확인은 읽기 전용이다. 설정 변경 시 복구 시간은 미확정이다.
