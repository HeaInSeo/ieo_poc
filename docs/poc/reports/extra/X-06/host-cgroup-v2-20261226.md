# X-06 · 테스트 서버 호스트 cgroup v2 전환 및 kind 실측

2026-12-26 KST. **통과**. [앞선 임시 VM 실측](server-20261226.md)과 같은 GitHub main `57fa7cba563f66135a2e3dbc90ca519c0aa3a5b7` 제품과 [시험 절차](../../../../../probes/x06-kind-coord/server-trial.sh)를 사용했다. [집계 원본](evidence/host-cgroup-v2-20261226.json)에 호스트에서 다시 실행한 수치만 담았다. 이 실행은 PR #140의 후보 검증과 분리한다.

## 전환과 복구

기존 Rocky Linux 8.10의 기본 커널은 `4.18.0-553.115.1.el8_10.x86_64`다. 설정을 백업하고 현재 커널에만 `systemd.unified_cgroup_hierarchy=1`을 추가했다. 다른 부팅 항목과 공용 커널 옵션 지문은 불변이었다. 활성 CI 작업자가 없는 시점에 자동 시작 VM 세 대의 실행 상태를 libvirt managed save로 저장하고 호스트를 한 번 재부팅했다. SSH 재접속 뒤 다른 호스트 부팅 ID, 동일한 커널, `cgroup2fs`와 Podman v2를 확인했다.

| 대조 | 전환 전 | 전환 후 |
| --- | --- | --- |
| 운영 VM·기존 Kubernetes 노드 | 실행 3, Ready 3 | VM 3대의 부팅 ID 유지. 첫 조회 Ready 1, 다음 조회와 시험 종료 후 Ready 3 |
| 기존 PVC | Bound 9 | Bound 9 |
| 배포 상태 | artifact-handoff 이미지 수신 실패, bori-operator 재시작 반복 | 두 기존 증상 재관측. 새 미준비 배포 0건 |
| 서비스 | SSH·Tailscale·libvirt·NodeVault 및 CI 러너 3개 실행 | 모두 실행. 앞서 실패하던 별도 NFS 마운트도 최종 조회에서 연결됨 |

복구할 때는 부팅 메뉴의 변경하지 않은 이전 커널을 사용하거나 변경한 기본 커널에서 해당 인수만 제거하고 다시 부팅할 수 있다. 이번 시험에서 부팅 복구는 실행하지 않았다.

## CPU 위임의 유효 범위

[루트 권한 없는 kind의 실행 조건](https://kind.sigs.k8s.io/docs/user/rootless/)에 따라 cpu·memory·pids를 확인했다. 이 호스트에서 v2 부팅 직후에는 memory·pids만 보였다. [커널의 실시간 스케줄링 제약](https://docs.kernel.org/7.0/admin-guide/cgroup-v2.html)에 해당하는 `CONFIG_RT_GROUP_SCHED=y`였고 루트 밖의 유일한 실시간 사용자 공간 스레드는 RealtimeKit이었다. 루트의 cpu 활성화가 거부됐다.

시험 사용자에 한정해 CPU 위임을 설정하고 RealtimeKit을 잠깐 정지한 동안 cpu를 활성화했다. RealtimeKit을 다시 시작한 뒤 서비스는 active였으나 실시간 스케줄링 요청이 거부돼 TS로 동작했다. 새 SSH 세션에서도 Podman이 세 제어기를 확인한 뒤 시험을 시작했다. 종료 뒤 해당 임시 설정을 회수하고 기존 제어기 및 RealtimeKit의 RR 스레드를 복원했다. **호스트 v2는 유지하며 다음 직접 실행은 CPU 위임을 다시 확인해야 한다.** 실시간 서비스가 필요한 시간에는 기존 별도 VM 경로를 사용한다.

## 실행 결과

이전과 동일한 전달본 SHA-256 `a4ce02ceac25b3ba4e6c106ffc22d6727a8c907d8035809a3e22c9ced3770467`을 확인했다. 기본 Podman 저장소 조회에 기존 볼륨 잠금 경고가 있어 별도 그래프와 실행 디렉터리를 명시했다. 첫 준비에서 실행 경로 불일치를 확인하고 새 그래프로 분리했다. 별도 PATH에 Podman 경로 인수와 Python 3.11을 지정했다. 운영 kubeconfig·기존 볼륨을 시험에 사용하지 않았다.

- 호스트 시계 21:51:55~21:54:01 KST. rootless Podman 4.9.4, kind v0.31.0, 전용 클러스터 3개 노드와 kindnet 3개 모두 Ready.
- 준비 19초, 비교 12812ms, 최대 RPC 265ms. PostgreSQL 및 HTTP·gRPC 157쌍 일치. 배정 재조회 200, 내용 충돌 409, 롤백 후 순번 4 유지. 응답 유실 후 독립 확인과 명시 재조회 1회, 최종 행 1건.
- `X06=PASS STAGE=COMPLETE CLEANUP=OK RC=0`. 시험 컨테이너 잔여 0개, 전용 노드 이미지 회수. 검사기 재실행 결과가 실측 집계와 바이트 단위로 일치했다.
- 비공개 원본 묶음 SHA-256 `c287026f9c74c22decee02c647d4e7bef44630a66eaf3f0468dc1fbb65bdf110`. 주소·인증 자료와 원본 로그는 공개 저장소에 포함하지 않았다.
