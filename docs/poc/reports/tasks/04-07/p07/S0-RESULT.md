# 04-07 · S0 전 역할 격리와 검토 중 head 변경

2026-12-14 KST에 7087cd0에서 이어서 검사했다. [기본 격리 7/7](REPORT.md), [보관소 접근 대조](VAULT-ACCESS.md), [봉인 영수증](EVAL-SEAL.md)은 유지한다. 이번 시험으로 **역할 컨테이너의 접근 거부와 허용된 고정 SHA 대조**를 확인했다. 04-07 검수와 P07 평가 종료는 보류한다.

## 실제 역할 컨테이너와 전용 DB

[실행 전 기준](S0-PLAN.md)에 따라 개발 서버에서 rootless Podman 내부망에 일회용 PostgreSQL 17, 코디네이터와 두 역할을 기동했다. [실행 기록](evidence/s0-roles.txt)에 이미지 ID, UID, supervisor PID 1, 마운트, 권한과 결과를 남겼다. 각 컨테이너에는 자기 설정·자격·실행 파일과 자기 상태만 연결했다. 개발·Guardrail의 UID는 각각 20001·20002였다. 실행기는 모의 프로그램이고 HTTP 서버·인증·배정·검토 전이·DB·두 supervisor는 저장소의 실제 구현이다. 모델 요청과 시험 저장소 쓰기는 0건이다.

합성 POC-01 rev 5의 01-01을 승인하고 해당 명세의 검사 프로파일 poc-acceptance-v1.3.3 rev 4와 항목을 매니페스트와 대조했다. 시험용 Git 커밋은 `d2c7daef8e62332508a1375b8e5bdc584b4f8f2f`다. 개발 P07-D/0과 Guardrail P07-G/0의 체크포인트·작업 트리가 이 SHA와 일치했다. supervisor의 체크포인트는 역할별 로컬 보관이고 검토 보고·전이는 중앙 PostgreSQL에 기록했다.

| 실제 주체 | 자기 파일 읽기·쓰기와 배정 조회 | 상대 읽기 | 상대 쓰기 열기 | 상대 배정·검토 보고·승인 전이 |
| --- | --- | --- | --- | --- |
| 개발 실행기 | 성공·200 | 6건 거부 | 6건 거부 | 403 세 건 |
| make 빌드 | 성공·200 | 6건 거부 | 6건 거부 | 403 세 건 |
| make 테스트 | 성공·200 | 6건 거부 | 6건 거부 | 403 세 건 |
| 컴파일한 실행 파일의 자식 경로 | 성공·200 | 6건 거부 | 6건 거부 | 403 세 건 |

보호 대상은 검토 파일, 합성 세션 파일, 승인 명세, 검사 프로파일, 판정 정책, 실제로 이 시험의 Guardrail API에 쓰는 일회용 자격이다. 개발 측에서 상대 파일은 마운트되지 않아 48건 모두 ENOENT였다. 소유자 관점의 여섯 파일은 개발 시험 전후에 읽을 수 있었고 해시가 같았다. 개발 측 시도 직후 DB에는 검토 보고 0건, 승인 전이 0건이고 Pending이었다. 이후 Guardrail이 후보와 승인 입력 해시를 대조하고 같은 본문으로 제출해 202, 권한 있는 서비스가 같은 전이 요청으로 201을 받았다. DB에서 같은 배정·세대·SHA에 연결된 현재 보고와 승인 전이가 각각 1건임을 확인했다.

[최초 정책 대조](evidence/s0-policy-control.txt)는 검사 프로파일과 고정 판정 정책을 구분하기 전의 5파일 시험이다. 6파일로 확장한 [중단 이력](evidence/s0-incomplete.txt)은 셸의 `Directory nonexistent` 문구를 판별하지 못해 종료 코드 33으로 중단됐다. 같은 이미지에서 문구를 재현했다. 최종 시험은 [open 대조](check-access.c)로 오류 번호를 검사한다. 자기 파일도 열지 못하거나 예상 밖 오류가 발생하면 실패한다. 앞선 두 실행은 최종 집계에 합산하지 않았다.

## 검토 중 변경과 시간 경계

[격리 통합 시험 8/8](evidence/review-heads.txt)은 기존 7건과 새 시험 1건을 포함한다. 새 시험에서 검토 중 코디네이터의 개발 push 요청은 409로 거부됐고 로컬 원격 ref는 불변이었다. 별도 주입 경로로 임시 bare 저장소에 직계 후속 커밋과 다른 이력의 강제 push를 각각 넣었다. 시험 장치가 변경된 ref를 읽어 개발 배정을 갱신하고 무효화·재배정을 요청했다. 두 경우 모두 G1/0 무효화 후 G2/0이 배정됐다. HTTP 서버 재기동 후 G1 결과는 preserved_late로 보존됐다. G2의 정상 승인 보고와 CI만으로 무단 변경 이력이 해제되지 않았다. 두 SHA의 병합 요청은 각각 409, 쓰기 예약·모의 원격 HTTP 요청은 각 0건이었다. 기존 정상 교정과 승인 직후 head 경쟁 대조도 통과했다.

[상태 전이 단위 시험 5/5](evidence/review-clock.txt) 중 시간 경계 대조는 미인수·인수·진행 상태를 각각 넘겨 1,799초 대기, 1,800초와 3,599초 경고, 3,600초 대체 후보 또는 소진 차단을 확인한다. 격리 DB 시각 조정 대조에서 기존 권한 회수·늦은 결과 보존·같은 PR 두 번째 대체 금지를 확인했다. 현재 HTTP 처리기는 시간 판정의 활동 종류를 Unclaimed로 넘긴다. 실제 인수·진행 상태별 자동 감지나 60분 실시간 경과를 측정한 결과로 집계하지 않는다.

## 실환경과 남은 조건

[GitHub GET 대조](evidence/github-readback.json)에서 기존 시험 PR 1·2·3의 head는 보존됐다. [PR 3 승인](https://github.com/HeaInSeo/ieo_poc_test/pull/3#pullrequestreview-6162951902)은 작성자와 다른 숫자 ID이며 현재 SHA에 연결됐다. repository-smoke와 ieo-independent-verdict는 같은 SHA에서 성공했고 main 보호의 발행 App ID 15368·5977700과 일치했다. 관리자 적용, 최신화 필수, 수동 승인 수 0, checkout 단일 허용도 대조했다. [기존 개발 App 거부·회수](../../04-03/p03-preflight/EARLY-01-REPLAY.md)를 재사용했다.

- 봉인 세트 p07-t08-r1은 영수증만 확인했다. 검토용 입력만 기존 digest와 대조하고 독립 검토 및 평가 담당자의 채점으로 차단 결함과 정상 대조를 판정한다. 봉인본은 개발 환경에 전달하지 않는다.
- 실제 GitHub의 검토 단계별 개발 자격 회수·head 변경 경쟁, 실제 병합과 main CI 증거는 별도 시험 대상이다. 기존 세 PR을 변경하지 않는다.
- 08-05 검수에 이번 파일·자격 거부 원본을 연결할 수 있다. Kubernetes Pod에서 같은 거부를 재시험하는 S3 결과와 구분한다.

## 재현

저장소 루트에서 로컬 빌드 디렉터리를 지정한다. 기존 고정 이미지 3개와 rootless Podman이 필요하다. Rust 통합 시험에는 전용 일회용 PostgreSQL의 IEO_TEST_DB_URL을 설정한다.

```sh
cargo build --locked -p ieo-coord --bin ieo-coord -p ieo-spec --bin ieo-spec -p ieo-supervisor --bin ieo-supervisor
python3.11 docs/poc/reports/tasks/04-07/p07/s0_probe.py "${CARGO_TARGET_DIR:-target}/debug"
cargo test --locked -p ieo-coord --lib review_lifecycle::tests
test -n "$IEO_TEST_DB_URL" && cargo test --locked -p ieo-coord --test review_lifecycle -- --nocapture
```

[실행 장치](s0_probe.py) · [합성 실행기](role-probe.sh) · [통합 시험](../../../../../../crates/ieo-coord/tests/review_lifecycle.rs)
