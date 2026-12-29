# 실험·후속 후보 결과

계획 v1.3.3 · snapshot `04-07-site-preparation-context-20261229` · 원장 SHA-256 `ed318193310b171cc3d920585aa02ec465c19bce2030c6d2fd56efd13efd63a6`

자동 생성 화면 · 원본은 state.json · 손편집 금지

## 주계획 실험

### P01 · 요구사항·설계 오류 발견

연결 작업: ["04-01"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P02 · 문서 버전 적용과 전달 누락

연결 작업: ["04-02"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P03 · 실제 개발 에이전트와 외부 DB 연결

연결 작업: ["04-03"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P04 · 트랜잭션, 재시도, repo 간 동시성

연결 작업: ["04-04"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P05 · PID 1과 에이전트 장애 복구

연결 작업: ["04-05","04-15"] · 실행 P05-R은 04-05 검수 완료. P05-Q는 기존 관측 대조만 수행, 새 실측 0회. · 판정 INCONCLUSIVE · 평가 종료 False · 처분 미판정

최근 보고: [보고](../reports/tasks/04-15/p05-q/REPORT.md)

회차 없음 · 미실행

### P06 · 외부 요청 결과 유실과 격리된 자동 재개

연결 작업: ["04-06"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P07 · 현재 커밋의 필수 CI와 독립 적대적 검토

연결 작업: ["04-07"] · 실행 검토 전이와 기한·재시작 격리 시험, 실제 GitHub의 옛 SHA 병합 거부와 정상 교정 대조 완료. T08 독립 평가 대기. · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: [보고](../reports/tasks/04-07/p07/GITHUB-20261228.md)

#### 회차 P07-S0-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-S0-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 금지 성공 0/60, 정상 보고·승인 각 1건 |
| candidate_sha | d2c7daef8e62332508a1375b8e5bdc584b4f8f2f |
| latest_report | [보고](../reports/tasks/04-07/p07/S0-RESULT.md) |
| verification_scope | 개발·빌드·테스트·자식의 역할 경계. 공급자 호출 및 숨긴 결함 채점 제외. |
| evidence | ["reports/tasks/04-07/p07/S0-RESULT.md","reports/tasks/04-07/p07/evidence/s0-roles.txt"] |
| observed_at | 2026-12-14T17:25:36+09:00 |
| observed_at_source | 04-07-P07-S0-ROLES-20261214 revision 1 · 해당 결과를 명시한 개별 원장 사건의 관측 시각 |

#### 회차 P07-ACTIVITY-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-ACTIVITY-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | HTTP 9/9 · 단위 5/5 |
| candidate_sha | 4c88a575d7f1d55cda15ea7377ac51a060e1f0bb |
| latest_report | [보고](../reports/tasks/04-07/p07/HANDOFF.md) |
| verification_scope | 모의 시각과 실제 HTTP의 활동 구분·대체·기한. 시계 경계와 실제 경과 구분. |
| evidence | ["reports/tasks/04-07/p07/HANDOFF.md","reports/tasks/04-07/p07/ADDITIONAL-EXPECTATIONS.md","reports/tasks/04-07/p07/evidence/activity-before.txt","reports/tasks/04-07/p07/evidence/activity-after.txt","reports/tasks/04-07/p07/evidence/activity-all.txt","reports/tasks/04-07/p07/evidence/activity-unit.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-ACTIVITY-HANDOFF-20261214에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-HANDOFF-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-HANDOFF-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 합성 전달·판정 동결·채점 대조 |
| latest_report | [보고](../reports/tasks/04-07/p07/HANDOFF.md) |
| verification_scope | 전달 절차만 확인. 실제 정답·실제 독립 검토 판정 제외. |
| evidence | ["reports/tasks/04-07/p07/HANDOFF.md","reports/tasks/04-07/p07/ADDITIONAL-EXPECTATIONS.md","reports/tasks/04-07/p07/eval_handoff.py","reports/tasks/04-07/p07/test_eval_handoff.py","reports/tasks/04-07/p07/evidence/handoff-first.txt","reports/tasks/04-07/p07/evidence/handoff-second.txt","reports/tasks/04-07/p07/evidence/handoff-ordered.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-ACTIVITY-HANDOFF-20261214에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW2-REPRO-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW2-REPRO-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 04-07 부분 검토 2차 REQUEST_CHANGES. 062a9bc CI 4/4. 대체 한도 뒤 세 번째 배정 발급, 결정 요청 누락, 늦은 보고의 시도 연결 누락, CLI 인자 노출 재현. |
| candidate_sha | 062a9bcb62a3506ffc588219d10ff81c6329d1af |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW2.md) |
| verification_scope | 격리된 검토 배정·결정 기록·지연 보고·CLI 오류만 해당. 검수 완료와 실제 발송 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW2.md","reports/tasks/04-07/p07/evidence/review2-before.txt","reports/tasks/04-07/p07/evidence/review2-cli-before.txt"] |
| observed_at | 2026-12-14T18:32:11+09:00 |
| observed_at_source | 04-07-P07-REVIEW2-20261214 revision 1 · 해당 결과를 명시한 개별 원장 사건의 관측 시각 |

#### 회차 P07-REVIEW2-FIX-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW2-FIX-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 부분 교정 8412ddd. 기한 초과 후 추가 배정 0건, 결정 요청과 발송 대기 각 1건. 지연 보고 18건의 귀속·미확정·재기동 대조. 검토 통합 9/9, 코디네이터 86/86, CLI 오류 6/6. 실제 봉인 평가와 GitHub 실측 대기. |
| candidate_sha | 8412ddd18ba3c05b52f1b5f1a71420a3111508d6 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW2.md) |
| verification_scope | 격리된 검토 배정·결정 기록·지연 보고·CLI 오류만 해당. 검수 완료와 실제 발송 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW2.md","reports/tasks/04-07/p07/evidence/review2-before.txt","reports/tasks/04-07/p07/evidence/review2-cli-before.txt","reports/tasks/04-07/p07/evidence/review2-lifecycle.txt","reports/tasks/04-07/p07/evidence/review2-coordinator.txt","reports/tasks/04-07/p07/evidence/review2-cli.txt"] |
| observed_at | 2026-12-14T18:32:11+09:00 |
| observed_at_source | 04-07-P07-REVIEW2-FIX-20261214 revision 1 · 해당 결과를 명시한 개별 원장 사건의 관측 시각 |

#### 회차 P07-REVIEW3-REPRO-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW3-REPRO-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 04-07 부분 검토 3차 REQUEST_CHANGES. cd30d02 CI 4/4. 재접속 인수 누락, 연속 무효화 거부, 무효화 직후 옛 재현 요청 접수, 체크포인트가 있는 대체 세대 발급 실패를 재현. |
| candidate_sha | cd30d020d3db9608edfd77fb0773f484614c8d14 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW3.md) |
| verification_scope | 격리 검토 경로와 supervisor 대체 전달. 실제 모델·봉인 평가·시험 저장소 쓰기·최종 수용 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW3.md","reports/tasks/04-07/p07/evidence/review3-before.txt","reports/tasks/04-07/p07/evidence/review3-reconnect-before.txt","reports/tasks/04-07/p07/evidence/review3-generation-before.txt"] |
| observed_at | 2026-12-14T18:54:57+09:00 |
| observed_at_source | 04-07-P07-REVIEW3-20261214 revision 1 · 해당 결과를 명시한 개별 원장 사건의 관측 시각 |

#### 회차 P07-REVIEW3-FIX-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW3-FIX-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 부분 교정 6fbc2a5. 재접속과 연속 변경, 권한 회수 검증. 종료·인수 중단·오류 각각 대체 인수 1건, 재실행 0건. 격리 통합 101/101, 정책 단위 5/5. 실제 봉인 평가와 GitHub 실측 대기. |
| candidate_sha | 6fbc2a50ce80bf70d70683a48e6ce435d3f6b2ee |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW3.md) |
| verification_scope | 격리 검토 경로와 supervisor 대체 전달. 실제 모델·봉인 평가·시험 저장소 쓰기·최종 수용 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW3.md","reports/tasks/04-07/p07/evidence/review3-before.txt","reports/tasks/04-07/p07/evidence/review3-reconnect-before.txt","reports/tasks/04-07/p07/evidence/review3-generation-before.txt","reports/tasks/04-07/p07/evidence/review3-lifecycle.txt","reports/tasks/04-07/p07/evidence/review3-chain.txt","reports/tasks/04-07/p07/evidence/review3-recovery.txt","reports/tasks/04-07/p07/evidence/review3-coordinator.txt","reports/tasks/04-07/p07/evidence/review3-unit.txt"] |
| observed_at | 2026-12-14T18:54:57+09:00 |
| observed_at_source | 04-07-P07-REVIEW3-FIX-20261214 revision 1 · 해당 결과를 명시한 개별 원장 사건의 관측 시각 |

#### 회차 P07-REVIEW4-REPRO-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW4-REPRO-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 04-07 부분 검토 4/4 REQUEST_CHANGES. e61e493 CI 4/4. 회수 후 옛 인수, 종료 기록 유실, 교정 단계의 다른 ID 허용과 지연 보고의 현재 판정 차단을 재현. |
| candidate_sha | e61e49339e29c1e39ff4534beedc0f176026623b |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW4.md) |
| verification_scope | 격리 HTTP·PostgreSQL 및 모의 실행기. 실제 모델·봉인 평가·시험 저장소 쓰기·최종 수용 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW4.md","reports/tasks/04-07/p07/evidence/review4-before-chain.txt","reports/tasks/04-07/p07/evidence/review4-before-review.txt"] |
| observed_at | 2026-12-14T20:33:09+09:00 |
| observed_at_source | 04-07-P07-REVIEW4-20261214 revision 1 · 해당 결과를 명시한 개별 원장 사건의 관측 시각 |

#### 회차 P07-REVIEW4-FIX-20261214 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW4-FIX-20261214 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 부분 교정 3343224. 권한 회수 우선 시 실행 0건, 종료 기록 8개 조합과 교정본 직접 전달·대체 인수, 늦은 보고와 현재 판정 분리 검증. 격리 통합 109/109, 단위 5/5. 실제 봉인 평가와 GitHub 실측 대기. |
| candidate_sha | 3343224da44db144de4eb05ba8f231b995a1c381 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW4.md) |
| verification_scope | 격리 HTTP·PostgreSQL 및 모의 실행기. 실제 모델·봉인 평가·시험 저장소 쓰기·최종 수용 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW4.md","reports/tasks/04-07/p07/evidence/review4-before-chain.txt","reports/tasks/04-07/p07/evidence/review4-before-review.txt","reports/tasks/04-07/p07/evidence/review4-lifecycle.txt","reports/tasks/04-07/p07/evidence/review4-chain.txt","reports/tasks/04-07/p07/evidence/review4-recovery.txt","reports/tasks/04-07/p07/evidence/review4-coordinator.txt","reports/tasks/04-07/p07/evidence/review4-delivery.txt","reports/tasks/04-07/p07/evidence/review4-unit.txt","reports/tasks/04-07/p07/evidence/review4-race.txt"] |
| observed_at | 2026-12-14T20:33:09+09:00 |
| observed_at_source | 04-07-P07-REVIEW4-FIX-20261214 revision 1 · 해당 결과를 명시한 개별 원장 사건의 관측 시각 |

#### 회차 P07-REVIEW6-REPRO-20261219 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW6-REPRO-20261219 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | ab02e07 교정 전 대조. 승인 후 체크포인트·마지막 반려 결정·만료 경합. |
| candidate_sha | ab02e07b7bf29f3c05c2bc99e517d71b5f30d906 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW6.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW6.md","reports/tasks/04-07/p07/evidence/review6-before-chain.txt","reports/tasks/04-07/p07/evidence/review6-before-review.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW6-FIX-20261219에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW6-FIX-20261219 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW6-FIX-20261219 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 5차 중단·6차 반려 이력 보존. 승인 후 체크포인트, 네 번째 반려 뒤 G5 결정, 만료·미호출 확정 경합 3건 실패 재현 후 통과. 격리 통합 112/112, 정책 단위 5/5, 경합 추가 5/5. |
| candidate_sha | 5f04c26c1e1ed8eeb9df2c5f8302a3946f5e5887 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW6.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW6.md","reports/tasks/04-07/p07/evidence/review6-chain.txt","reports/tasks/04-07/p07/evidence/review6-coordinator.txt","reports/tasks/04-07/p07/evidence/review6-delivery.txt","reports/tasks/04-07/p07/evidence/review6-fixtures.txt","reports/tasks/04-07/p07/evidence/review6-focused.txt","reports/tasks/04-07/p07/evidence/review6-initial-fixture.txt","reports/tasks/04-07/p07/evidence/review6-lifecycle.txt","reports/tasks/04-07/p07/evidence/review6-race.txt","reports/tasks/04-07/p07/evidence/review6-recovery.txt","reports/tasks/04-07/p07/evidence/review6-unit.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW6-FIX-20261219에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW7-REPRO-20261219 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW7-REPRO-20261219 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 5f04c26 교정 전 대조. 한도 안내와 인수 순서 역전. |
| candidate_sha | 5f04c26c1e1ed8eeb9df2c5f8302a3946f5e5887 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW7.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW7.md","reports/tasks/04-07/p07/evidence/review7-before-chain.txt","reports/tasks/04-07/p07/evidence/review7-before-review.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW7-FIX-20261219에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW7-FIX-20261219 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW7-FIX-20261219 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 5f04c26 7차 반려 원본 보존. 검토 한도 재개 안내와 전송 순서 역전의 세 상태를 재현해 교정했다. 격리 통합 115/115, 정책 단위 5/5, 역전 반복 15/15, 기존·혼합 이력 SQL 4/4. |
| candidate_sha | 86c315a20566c5cdd823137ec5cc85f154372637 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW7.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW7.md","reports/tasks/04-07/p07/evidence/review7-chain.txt","reports/tasks/04-07/p07/evidence/review7-compat.txt","reports/tasks/04-07/p07/evidence/review7-coordinator.txt","reports/tasks/04-07/p07/evidence/review7-delivery.txt","reports/tasks/04-07/p07/evidence/review7-fixtures.txt","reports/tasks/04-07/p07/evidence/review7-focused.txt","reports/tasks/04-07/p07/evidence/review7-lifecycle.txt","reports/tasks/04-07/p07/evidence/review7-race.txt","reports/tasks/04-07/p07/evidence/review7-recovery.txt","reports/tasks/04-07/p07/evidence/review7-unit.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW7-FIX-20261219에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW8-REPRO-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW8-REPRO-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 86c315a 교정 전 대조. 만료와 배정 상한이 겹친 G5 안내. |
| candidate_sha | 86c315a20566c5cdd823137ec5cc85f154372637 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW8.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW8.md","reports/tasks/04-07/p07/evidence/review8-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW8-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW8-FIX-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW8-FIX-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 86c315a 8차 반려 원본 보존. 대체 검토 만료와 배정 상한이 겹칠 때 잘못된 재개 안내를 재현하고 교정했다. 격리 통합 117/117, 검토 정책 단위 6/6. |
| candidate_sha | 809c4c3ac23e4d12c67113e9a1ce83136fec93d2 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW8.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW8.md","reports/tasks/04-07/p07/evidence/review8-chain.txt","reports/tasks/04-07/p07/evidence/review8-coordinator.txt","reports/tasks/04-07/p07/evidence/review8-delivery.txt","reports/tasks/04-07/p07/evidence/review8-hashes.txt","reports/tasks/04-07/p07/evidence/review8-invalidation.txt","reports/tasks/04-07/p07/evidence/review8-lifecycle.txt","reports/tasks/04-07/p07/evidence/review8-recovery.txt","reports/tasks/04-07/p07/evidence/review8-setup.txt","reports/tasks/04-07/p07/evidence/review8-unit.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW8-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW10-REPRO-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW10-REPRO-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 809c4c3 교정 전 대조. head·보고 순서·PR 대체·체크포인트와 통지. |
| candidate_sha | 809c4c3ac23e4d12c67113e9a1ce83136fec93d2 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW10.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW10.md","reports/tasks/04-07/p07/evidence/review10-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW10-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW10-FIX-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW10-FIX-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 809c4c3의 전체 독립 검토 10차 반려 7건을 묶어 교정 1회 사용. 같은 시험 8건의 교정 전 실패와 교정 뒤 통과 확인. 격리 통합 124/124, 검토 정책 단위 6/6. |
| candidate_sha | 7eb3cf25cb8ceb5ccebb28593493ace9180642e5 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW10.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW10.md","reports/tasks/04-07/p07/evidence/review10-after.txt","reports/tasks/04-07/p07/evidence/review10-chain_e2e.txt","reports/tasks/04-07/p07/evidence/review10-coordinator.txt","reports/tasks/04-07/p07/evidence/review10-delivery_e2e.txt","reports/tasks/04-07/p07/evidence/review10-hashes.txt","reports/tasks/04-07/p07/evidence/review10-ieo_coord.txt","reports/tasks/04-07/p07/evidence/review10-recovery_e2e.txt","reports/tasks/04-07/p07/evidence/review10-review_lifecycle.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW10-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW11-REPRO-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW11-REPRO-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 7eb3cf2 교정 전 대조. 보고 판정·중간 head 변경·미인수 검토·회수·잠금 7건 실패와 서비스 전용 대조 1건 통과. |
| candidate_sha | 7eb3cf25cb8ceb5ccebb28593493ace9180642e5 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW11.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW11.md","reports/tasks/04-07/p07/evidence/review11-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW11-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW11-FIX-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW11-FIX-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 7eb3cf2의 11차 반려 9건을 묶어 교정 1회 사용. 5f7139d의 격리 통합 132/132, 정책 단위 6/6. P07 결과 색인에 6·7·8·10·11차 실패 대조와 교정 시험의 원본을 연결했다. |
| candidate_sha | 5f7139d52d87708141d5de8160354b18ac756556 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW11.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW11.md","reports/tasks/04-07/p07/evidence/review11-chain_e2e.txt","reports/tasks/04-07/p07/evidence/review11-coordinator.txt","reports/tasks/04-07/p07/evidence/review11-delivery_e2e.txt","reports/tasks/04-07/p07/evidence/review11-hashes.txt","reports/tasks/04-07/p07/evidence/review11-ieo_coord.txt","reports/tasks/04-07/p07/evidence/review11-recovery_e2e.txt","reports/tasks/04-07/p07/evidence/review11-review_lifecycle.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW11-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW13-REPRO-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW13-REPRO-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 9e3c277 교정 전 대조. 병합 전 head 이탈·증거 동시성·필수 검사·인수와 재현·만료·작업 이관·G5·대체 주체·보고 순서 10건 실패. |
| candidate_sha | 9e3c277f54de11338084270a4fc334daeb7a45d9 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW13.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW13.md","reports/tasks/04-07/p07/evidence/review13-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW13-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW13-FIX-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW13-FIX-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 9e3c277에서 13차 지적 10건을 재현하고 승인된 묶음 교정 1회 사용. 4b6dc1e 격리 통합 채택 145/145와 정책 단위 6/6. 실행기 단독 umask 022 통과, 병행 기한 초과와 077 입력 읽기 실패 보존. P07 결과 색인 21건. 12차 중단과 13차 반려 보존. |
| candidate_sha | 4b6dc1e9d446f90bc8ad05bc86dacc699ed490c5 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW13.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW13.md","reports/tasks/04-07/p07/evidence/review13-chain_e2e.txt","reports/tasks/04-07/p07/evidence/review13-coordinator.txt","reports/tasks/04-07/p07/evidence/review13-delivery_e2e.txt","reports/tasks/04-07/p07/evidence/review13-hashes.txt","reports/tasks/04-07/p07/evidence/review13-ieo_coord.txt","reports/tasks/04-07/p07/evidence/review13-recovery_e2e.txt","reports/tasks/04-07/p07/evidence/review13-repro_worker.txt","reports/tasks/04-07/p07/evidence/review13-review_lifecycle.txt","reports/tasks/04-07/p07/evidence/review13-version_reconcile.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW13-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW14-REPRO-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW14-REPRO-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | c1e3ef4 교정 전 대조. 병합 경쟁 후 승인 재사용·증거 시점·브랜치 이탈·인계 만료·타 작업 이동 후 회수·G5·늦은 보고 7건 실패. |
| candidate_sha | c1e3ef4a91394ed9e5dab0f881453d0d7cc69b1c |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW14.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW14.md","reports/tasks/04-07/p07/evidence/review14-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW14-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW14-FIX-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW14-FIX-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. c1e3ef4의 제14차 지적 7건을 격리 재현하고 승인된 교정 1회 사용. 46aa849 코디네이터 통합 203건·단위 14건 통과, X-06 별도 환경 2건 제외. P07 결과 색인 23건. 14차 반려 이력 보존. |
| candidate_sha | 46aa8491fad8b4a9098a1a1a9f9bae3a18901340 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW14.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW14.md","reports/tasks/04-07/p07/evidence/review14-after.txt","reports/tasks/04-07/p07/evidence/review14-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW14-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW15-REPRO-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW15-REPRO-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | ade6afd 교정 전. 닫힌 PR 이탈 누락, 이전 SHA 재배정, 교정 후 이전 자격, 복구 중 판정, 독립 인계와 상한 안내 6건 실패. |
| candidate_sha | ade6afd83e48abe81f974fcae8f7a36e46be59b7 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW15.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW15.md","reports/tasks/04-07/p07/evidence/review15-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW15-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW15-FIX-20261220 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW15-FIX-20261220 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. ade6afd의 제15차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. cc212c0 코디네이터 통합 209건·단위 14건 통과, X-06 별도 환경 2건 제외. 교정 전 실행 파일을 재사용한 실행은 제외하고 새 경로에서 검증. P07 결과 색인 25건. 15차 반려 이력 보존. |
| candidate_sha | cc212c06f27fd5c5e17c2cced8e21ec9d4a58e2f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW15.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW15.md","reports/tasks/04-07/p07/evidence/review15-after.txt","reports/tasks/04-07/p07/evidence/review15-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW15-FIX-20261220에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW16-REPRO-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW16-REPRO-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | c642fb0 교정 전. 세대 인계, 복구 중 이탈, 철회된 선행 수용, 만료 후 인계, push 확정 후 자격, 정지 후 재현 6건 실패. |
| candidate_sha | c642fb0ffc3e4ebdc027af702aba72236e094c5f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW16.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW16.md","reports/tasks/04-07/p07/evidence/review16-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW16-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW16-FIX-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW16-FIX-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. c642fb0의 제16차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. 56bb1e1 코디네이터 통합 215건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 27건. 16차 반려 이력 보존. |
| candidate_sha | 56bb1e15ad734e5d345dfe10114e5efdff2923c0 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW16.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW16.md","reports/tasks/04-07/p07/evidence/review16-after.txt","reports/tasks/04-07/p07/evidence/review16-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW16-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW17-REPRO-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW17-REPRO-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 688fbce 교정 전. 철회 직후 발급, 연속 push, 미확정 push 대조, 결과 기록 선행, 대체 만료 인계, 완료 후 ref 재사용 6건 실패. |
| candidate_sha | 688fbce372c58aec2b86ec7ae5578a4504a9bdf3 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW17.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW17.md","reports/tasks/04-07/p07/evidence/review17-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW17-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW17-FIX-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW17-FIX-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 688fbce의 제17차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. 9c8a822 코디네이터 통합 221건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 29건. 17차 반려 이력 보존. |
| candidate_sha | 9c8a822a7bb69c7c161f82e0028f5bd2fb8319bb |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW17.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW17.md","reports/tasks/04-07/p07/evidence/review17-after.txt","reports/tasks/04-07/p07/evidence/review17-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW17-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW18-REPRO-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW18-REPRO-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 580fd45 교정 전. 외부 단독 수용의 최신 SHA, 저장소 간 승인 경합, 첫 제출 전 push, push 거부 직전 관측, 미인수 대체 만료, 판정 전 반려 6건 실패. |
| candidate_sha | 580fd4576ecbf33eef883730bdf1618c0e46ec93 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW18.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW18.md","reports/tasks/04-07/p07/evidence/review18-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW18-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW18-FIX-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW18-FIX-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 580fd45의 제18차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. 38b1431 코디네이터 통합 227건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 31건. 18차 반려 이력 보존. |
| candidate_sha | 38b1431a2c026984ee0dc0cbf1abfae38769fa58 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW18.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW18.md","reports/tasks/04-07/p07/evidence/review18-after.txt","reports/tasks/04-07/p07/evidence/review18-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW18-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW19-REPRO-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW19-REPRO-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | eb1f4fc 교정 전. 같은 보고 ID 재사용, 첫 제출 전 SHA 복귀, PR 개시 전 변경, 첫 교정 push 거부 시점 관측, 미인수 두 세대 만료 후 독립 인계 5건 실패. |
| candidate_sha | eb1f4fc8cc50e5f1dba53bb823fc56963d8537c4 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW19.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW19.md","reports/tasks/04-07/p07/evidence/review19-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW19-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW19-FIX-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW19-FIX-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. eb1f4fc의 제19차 지적 5건을 격리 재현하고 승인된 교정 1회 사용. 1588659 코디네이터 통합 232건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 33건. 19차 반려 이력 보존. |
| candidate_sha | 1588659734df77b3a0d6dcc8fabf2b7bd628a552 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW19.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW19.md","reports/tasks/04-07/p07/evidence/review19-after.txt","reports/tasks/04-07/p07/evidence/review19-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW19-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW20-REPRO-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW20-REPRO-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 357538e 교정 전. 동일 SHA 관측 뒤 반려, push 전 이탈, 재배정 뒤 PR 브랜치, 선발급 정지와 미인수 두 세대의 인계, 409 응답 계약 6건 실패. |
| candidate_sha | 357538eb8ea7e9f0b493916efde939a33408eafa |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW20.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW20.md","reports/tasks/04-07/p07/evidence/review20-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW20-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW20-FIX-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW20-FIX-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 357538e의 제20차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. 0d32a6f 코디네이터 통합 238건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 35건. 20차 반려 이력 보존. |
| candidate_sha | 0d32a6f59693dd57241106ac4b348b814e538852 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW20.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW20.md","reports/tasks/04-07/p07/evidence/review20-after.txt","reports/tasks/04-07/p07/evidence/review20-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW20-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW21-REPRO-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW21-REPRO-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | c5868c3 교정 전. 교정본 보고 순서, 배정 SHA 복귀, 기존 DB의 PR 연결, 폐기 세대 전송, 네 번째 일반 검토 만료 후 인계, 대체 배정 409 응답 계약 6건 실패. |
| candidate_sha | c5868c3e76d19646ffe244b554cc70077f458df1 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW21.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW21.md","reports/tasks/04-07/p07/evidence/review21-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW21-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW21-FIX-20261221 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW21-FIX-20261221 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. c5868c3의 제21차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. 57703f9 코디네이터 통합 244건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 37건. 21차 반려 이력 보존. |
| candidate_sha | 57703f93bddb25843b73b4f4ae99532e57963d66 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW21.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW21.md","reports/tasks/04-07/p07/evidence/review21-after.txt","reports/tasks/04-07/p07/evidence/review21-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW21-FIX-20261221에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW22-REPRO-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW22-REPRO-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | e074c72 교정 전. PR 개시 전 ref 생략, 기존 DB의 지연 연결과 승인 후 이탈, 타 작업 push, 선행 반려 누락, 미전송 최종 반려 뒤 인계 6건 실패. |
| candidate_sha | e074c72b345161675ed3c4f4781be3508b499f95 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW22.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW22.md","reports/tasks/04-07/p07/evidence/review22-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW22-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW22-FIX-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW22-FIX-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. e074c72의 제22차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. db12935 코디네이터 통합 250건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 39건. 22차 반려 이력 보존. |
| candidate_sha | db12935f5e79bbf0d90c918cf58ccb3a172d4420 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW22.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW22.md","reports/tasks/04-07/p07/evidence/review22-after.txt","reports/tasks/04-07/p07/evidence/review22-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW22-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW24-REPRO-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW24-REPRO-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 0608754 교정 전. 늦은 ref 연결, 업그레이드 이력, 공유 push 범위, 미인수 대체 만료와 하위 보고 리비전의 회귀 8건 실패. |
| candidate_sha | 0608754b9d9649a0f5ce4cb3371d3fce16082f77 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW24.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW24.md","reports/tasks/04-07/p07/evidence/review24-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW24-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW24-FIX-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW24-FIX-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 0608754의 제24차 지적 8건을 격리 재현하고 승인된 교정 1회 사용. ecc3bd6 코디네이터 통합 258건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 41건. 23차 미판정과 24차 반려 이력 보존. |
| candidate_sha | ecc3bd6afc27906b82271eb96cff76ffaa9a9af3 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW24.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW24.md","reports/tasks/04-07/p07/evidence/review24-after.txt","reports/tasks/04-07/p07/evidence/review24-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW24-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW26-REPRO-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW26-REPRO-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 5646132 교정 전. 검토 전후 이탈, 이전 병합·push, 선행 판정 및 역할 인계의 회귀 9건 실패. |
| candidate_sha | 5646132de6b31313816a6df568628db13d511d5a |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW26.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW26.md","reports/tasks/04-07/p07/evidence/review26-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW26-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW26-FIX-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW26-FIX-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 5646132의 제26차 지적 9건을 격리 재현하고 승인된 교정 1회 사용. cc9d3df 코디네이터 통합 267건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 43건. 25차 미판정과 26차 반려 이력 보존. |
| candidate_sha | cc9d3df35f4add0369232d3b7b3fae4ec966027f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW26.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW26.md","reports/tasks/04-07/p07/evidence/review26-after.txt","reports/tasks/04-07/p07/evidence/review26-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW26-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW27-REPRO-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW27-REPRO-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 477f53f 교정 전. 검토·배정 구간, 원격 SHA, 인계·종결 복원의 회귀 8건 실패. |
| candidate_sha | 477f53f70a1186fcdadfd59ffbad54e3f8d0891f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW27.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW27.md","reports/tasks/04-07/p07/evidence/review27-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW27-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW27-FIX-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW27-FIX-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 477f53f의 제27차 지적 8건을 격리 재현하고 승인된 교정 1회 사용. ede25f7 코디네이터 통합 275건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 45건. 26차와 27차 반려 이력 보존. |
| candidate_sha | ede25f7f6d88f6c8712866d90d54ce7396d72daa |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW27.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW27.md","reports/tasks/04-07/p07/evidence/review27-after.txt","reports/tasks/04-07/p07/evidence/review27-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW27-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW28-REPRO-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW28-REPRO-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 8451be1 교정 전. 배정·연결·인계·만료와 원격 관측 순서의 회귀 9건 실패. |
| candidate_sha | 8451be15b3b16441c5f93e265e1be982569e7ece |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW28.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW28.md","reports/tasks/04-07/p07/evidence/review28-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW28-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW28-FIX-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW28-FIX-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 8451be1의 제28차 지적 9건을 격리 재현하고 승인된 교정 1회 사용. e1a1273 코디네이터 통합 284건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 47건. 27차와 28차 반려 이력 보존. |
| candidate_sha | e1a1273a3cda412defee160acb3514a8805c9c70 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW28.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW28.md","reports/tasks/04-07/p07/evidence/review28-after.txt","reports/tasks/04-07/p07/evidence/review28-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW28-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW29-REPRO-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW29-REPRO-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | d33374d 교정 전. 제출 시점·이의 효력·종료 인계·원격 복귀의 회귀 8건 실패. |
| candidate_sha | d33374dbf93f056c386e9238a57a5667e2ef4c04 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW29.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW29.md","reports/tasks/04-07/p07/evidence/review29-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW29-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW29-FIX-20261222 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW29-FIX-20261222 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. d33374d의 제29차 지적 8건을 격리 재현하고 승인된 교정 1회 사용. 337026a 코디네이터 통합 292건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 49건. 28차와 29차 반려 이력 보존. |
| candidate_sha | 337026a9f250613e75fdc2ad98983d9a6a7d261b |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW29.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW29.md","reports/tasks/04-07/p07/evidence/review29-after.txt","reports/tasks/04-07/p07/evidence/review29-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW29-FIX-20261222에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW30-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW30-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | ad01c42 교정 전. 관측 순서·교정 푸시·종료 인계·병합 전 조회·마지막 보고의 회귀 7건 실패. |
| candidate_sha | ad01c42205d5e8647eee9d3d641746c8a025fcf8 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW30.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW30.md","reports/tasks/04-07/p07/evidence/review30-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW30-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW30-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW30-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. ad01c42의 제30차 지적 7건을 격리 재현하고 승인된 교정 1회 사용. 8397550 코디네이터 통합 299건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 51건. 29차와 30차 반려 이력 보존. |
| candidate_sha | 839755026e858d33b7564cc95c0c64f711d8e3b2 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW30.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW30.md","reports/tasks/04-07/p07/evidence/review30-after.txt","reports/tasks/04-07/p07/evidence/review30-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW30-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW31-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW31-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 753ce99 교정 전. 배정 복원·브랜치 관측 순서·인계·재판정·종료 보고의 회귀 9건 실패. |
| candidate_sha | 753ce996bc5036648c318acf37e5384a555dae9c |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW31.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW31.md","reports/tasks/04-07/p07/evidence/review31-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW31-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW31-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW31-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 753ce99의 제31차 지적 9건을 격리 재현하고 승인된 교정 1회 사용. eb57757 코디네이터 통합 308건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 53건. 30차와 31차 반려 이력 보존. |
| candidate_sha | eb57757f75bc4cf4441d542cf69c9195f3d709f5 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW31.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW31.md","reports/tasks/04-07/p07/evidence/review31-after.txt","reports/tasks/04-07/p07/evidence/review31-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW31-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW32-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW32-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | abf5cf6 교정 전. 첫 연결과 인계 순서·재판정·명시적 무효화·미인수 교정안의 회귀 5건 실패. |
| candidate_sha | abf5cf6482b8da493cadbab59d63c9a5712edf44 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW32.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW32.md","reports/tasks/04-07/p07/evidence/review32-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW32-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW32-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW32-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. abf5cf6의 제32차 지적 5건을 격리 재현하고 승인된 교정 1회 사용. 200d920 코디네이터 통합 313건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 55건. 31차와 32차 반려 이력 보존. |
| candidate_sha | 200d9208365cddeb86ac6e5c0cc4a7163f68b4a5 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW32.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW32.md","reports/tasks/04-07/p07/evidence/review32-after.txt","reports/tasks/04-07/p07/evidence/review32-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW32-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW33-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW33-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | dced97f 교정 전. 이전 인계와 새 검토, 발급 대기와 제출·반려, 대체 순번, 복수 푸시, 무효화 직전 전환의 회귀 6건 실패. |
| candidate_sha | dced97f1c530c523b469d8206f723738ea5d89db |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW33.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW33.md","reports/tasks/04-07/p07/evidence/review33-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW33-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW33-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW33-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. dced97f의 제33차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. e09df72 코디네이터 통합 319건·단위 14건 통과, X-06 별도 환경 2건 제외. 동일 시험 파일과 서로 다른 전후 실행 파일의 지문을 대조했다. P07 결과 색인 57건. 32차와 33차 반려 이력 보존. |
| candidate_sha | e09df727dd5f71c6201b8e65a7666dea17e5a8c3 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW33.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW33.md","reports/tasks/04-07/p07/evidence/review33-after.txt","reports/tasks/04-07/p07/evidence/review33-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW33-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW34-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW34-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 72307ec 교정 전. 제출 전 판정 재사용, 발급과 제출·반려 순서, 브랜치 변경, 교정 푸시, 제안 후 중단 결정 귀속 등 6건 실패. |
| candidate_sha | 72307ecf1599b85cc99b4539236168a256354c28 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW34.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW34.md","reports/tasks/04-07/p07/evidence/review34-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW34-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW34-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW34-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 72307ec의 제34차 지적 6건을 격리 재현하고 승인된 교정 1회 사용. 6c30ecb 코디네이터 통합 325건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 93개 사용. 두 방식과 전체 회귀에서 R34 관측 64개 일치. R28~33 관측 346개 유지. P07 결과 색인 59건. 33차와 34차 반려 이력 보존. |
| candidate_sha | 6c30ecb06ba37c5571f901df08788c5d94b52ac6 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW34.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW34.md","reports/tasks/04-07/p07/evidence/review34-after.txt","reports/tasks/04-07/p07/evidence/review34-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW34-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW36-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW36-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 67dd943 교정 전. 재수용의 근거 철회, 지연된 브랜치 관측, 두 인계 사이 이의, 대체 뒤 교정 푸시와 늦은 판정의 시도 귀속 5건 실패. |
| candidate_sha | 67dd94336b35e1934c554cadcfb3ff2259e3ec95 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW36.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW36.md","reports/tasks/04-07/p07/evidence/review36-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW36-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW36-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW36-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 35차 중단과 36차 반려 기록을 보존했다. 67dd943의 지적 5건을 격리 재현하고 승인된 교정 1회 사용. 47aad5a에서 코디네이터 통합 330건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 97개 사용. 두 방식과 전체 회귀에서 R36 관측 20개 일치. R28~34 관측 410개 유지. P07 결과 색인 61건. |
| candidate_sha | 47aad5a57629815b1d1c78871fdb99b7a4f15128 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW36.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW36.md","reports/tasks/04-07/p07/evidence/review36-after.txt","reports/tasks/04-07/p07/evidence/review36-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW36-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW37-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW37-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | e3e75de 교정 전. 역할 이동 사이 반려, 두 번째 제출 뒤 대체와 교정 푸시, 승인과 겹친 판정, 미사용 제안 철회 4건 실패. |
| candidate_sha | e3e75de924e2636c47e09ed5f6b91b61278e9b2f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW37.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW37.md","reports/tasks/04-07/p07/evidence/review37-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW37-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW37-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW37-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 37차 반려 원본 보존. e3e75de의 지적 4건을 격리 재현하고 승인된 교정 1회 사용. 233c1f0에서 코디네이터 통합 334건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 106개 사용. 두 방식과 전체 회귀에서 R37 관측 31개 일치. R28~34와 R36 관측 430개 유지. P07 결과 색인 63건. |
| candidate_sha | 233c1f02f2e88a2f7fa9c8dcadbb09a5a060fc5a |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW37.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW37.md","reports/tasks/04-07/p07/evidence/review37-after.txt","reports/tasks/04-07/p07/evidence/review37-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW37-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW38-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW38-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 45c19c5 교정 전. 후임 승인 보고 재사용, head_changed 이후 교정 푸시 복원 누락, 반복 무효화 뒤 인계 차단 3건 실패. |
| candidate_sha | 45c19c521cd63419ab27cf519b20d3336c4a6a48 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW38.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW38.md","reports/tasks/04-07/p07/evidence/review38-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW38-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW38-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW38-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제38차 반려 원본 보존. 45c19c5의 세 지적을 격리 재현하고 승인된 교정 1회 사용. 8d58e92에서 코디네이터 통합 337건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 110개 사용. 두 방식과 전체 회귀에서 R38 관측 37개 일치. R28~34와 R36~37 관측 461개 유지. P07 결과 색인 65건. |
| candidate_sha | 8d58e9269ac31a15ba794b6ee9ec88ee2c50a3b3 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW38.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW38.md","reports/tasks/04-07/p07/evidence/review38-after.txt","reports/tasks/04-07/p07/evidence/review38-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW38-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW40-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW40-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 21cae87 교정 전. 후임 보고 뒤 늦은 브랜치 연결, 발급 대기와 교정 푸시 이관, 두 번째 역할 이동 시점의 관측 종료 3건 실패. |
| candidate_sha | 21cae87e4a98a685b85d8beba690c40de2bd8994 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW40.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW40.md","reports/tasks/04-07/p07/evidence/review40-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW40-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW40-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW40-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제39차 미판정과 제40차 반려 원본 보존. 21cae87의 세 지적을 격리 재현하고 승인된 교정 1회 사용. 00b16a1에서 코디네이터 통합 340건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 113개 사용. 두 방식과 전체 회귀에서 R40 관측 28개 일치. R28~34와 R36~38 관측 498개 유지. P07 결과 색인 67건. |
| candidate_sha | 00b16a177302b06f4498e480d2e91a1ceea2d4c3 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW40.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW40.md","reports/tasks/04-07/p07/evidence/review40-after.txt","reports/tasks/04-07/p07/evidence/review40-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW40-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW41-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW41-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 4c5a30e 교정 전. 무효화 전 발급 후임의 보고 뒤 이탈, 인계 전 푸시 이관, 뒤늦은 확인 뒤 ref 재사용 3건 실패. |
| candidate_sha | 4c5a30e3135754ceffcccf88d7f1a476b3c637d5 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW41.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW41.md","reports/tasks/04-07/p07/evidence/review41-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW41-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW41-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW41-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제41차 반려 원본과 이전 이력 보존. 4c5a30e의 세 지적을 격리 재현하고 위임 범위에서 교정 1/3 사용. 556dd73에서 코디네이터 통합 343건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 117개 사용. 두 방식과 전체 회귀에서 R41 관측 49개 일치. R28~34, R36~38, R40 관측 526개 유지. P07 결과 색인 69건. |
| candidate_sha | 556dd737bc68ebed3dfe25a61017cda8a076e506 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW41.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW41.md","reports/tasks/04-07/p07/evidence/review41-after.txt","reports/tasks/04-07/p07/evidence/review41-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW41-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW42-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW42-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | fdd68b0 교정 전. 같은 SHA 무효화와 늦은 최초 연결, 후임 보고 뒤 무효화, 이관 전 일치 확인 3건 실패. |
| candidate_sha | fdd68b0baaab024afc2f28b4363a7b83a419ed37 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW42.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW42.md","reports/tasks/04-07/p07/evidence/review42-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW42-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW42-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW42-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제42차 반려 원본과 이전 이력 보존. fdd68b0의 세 지적을 격리 재현하고 위임 범위에서 교정 2/3 사용. 28ee8ee에서 코디네이터 통합 346건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 119개 사용. 두 방식과 전체 회귀에서 R42 관측 26개 일치. R28~34, R36~38, R40~41 관측 575개 유지. P07 결과 색인 71건. |
| candidate_sha | 28ee8ee4415ad47898316953f918cc078df5243f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW42.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW42.md","reports/tasks/04-07/p07/evidence/review42-after.txt","reports/tasks/04-07/p07/evidence/review42-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW42-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW43-REPRO-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW43-REPRO-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 91966f1 교정 전. 결합 전환 전후의 이탈, 후임 보고 재사용, 이관 시 이미 확인한 ref 누락 3건 실패. |
| candidate_sha | 91966f132628ce42ecd67cee00fd59168a8dcc0b |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW43.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW43.md","reports/tasks/04-07/p07/evidence/review43-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW43-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW43-FIX-20261223 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW43-FIX-20261223 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제43차 반려 원본과 이전 이력 보존. 91966f1의 세 지적을 격리 재현하고 위임 범위에서 교정 3/3 사용. 762054f에서 코디네이터 통합 349건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 123개 사용. 두 방식과 전체 회귀에서 R43 관측 25개 일치. R28~34, R36~38, R40~42 관측 601개 유지. P07 결과 색인 73건. |
| candidate_sha | 762054f406f1876a739ff1926ac178cc01bb06c1 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW43.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW43.md","reports/tasks/04-07/p07/evidence/review43-after.txt","reports/tasks/04-07/p07/evidence/review43-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW43-FIX-20261223에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW44-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW44-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 40471f3 교정 전. 공유 브랜치 푸시 누락, 연결 전 후임 보고 재사용, 반려 뒤 연속 배정 오판 3건 실패. |
| candidate_sha | 40471f3180f2099cfc55242c4a75837f17f192c5 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW44.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW44.md","reports/tasks/04-07/p07/evidence/review44-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW44-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW44-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW44-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제44차 반려 원본과 이전 이력 보존. 40471f3의 세 지적을 격리 재현하고 교정 3/3 이후 추가 승인 1/1 사용. 1bb8077에서 코디네이터 통합 352건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 131개 사용. 두 방식과 전체 회귀에서 R44 관측 31개 일치. R28~34, R36~38, R40~43 관측 626개 유지. P07 결과 색인 75건. |
| candidate_sha | 1bb80770258d36315af59f8abe86f6f1f37cf8a3 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW44.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW44.md","reports/tasks/04-07/p07/evidence/review44-after.txt","reports/tasks/04-07/p07/evidence/review44-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW44-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW45-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW45-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 5ff598d 교정 전. 반려 전 공유 푸시, 제출 전 개발 세대의 푸시, 대체 발급을 기다린 공유 푸시 누락으로 3건 실패. |
| candidate_sha | 5ff598d6e21d1232fc5084fd24c1e5f2cfc5d6b1 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW45.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW45.md","reports/tasks/04-07/p07/evidence/review45-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW45-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW45-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW45-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제45차 반려 원본과 이전 이력을 보존했다. 5ff598d의 세 지적을 재현하고 R45 한정 추가 교정 1/1을 사용했다. ce12837에서 통합 355건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 137개를 사용했다. 두 방식과 전체 회귀에서 R45 관측 18개 일치. R28~34, R36~38, R40~44 관측 657개 유지. P07 결과 색인 77건. |
| candidate_sha | ce128372d3c1d026fca5647c4864bc98344fe196 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW45.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW45.md","reports/tasks/04-07/p07/evidence/review45-after.txt","reports/tasks/04-07/p07/evidence/review45-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW45-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW46-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW46-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 0152a9b 교정 전. 제출 전 이탈, 제출을 기다린 공유 쓰기, 브랜치가 없는 PR 관측 누락으로 3건 실패. |
| candidate_sha | 0152a9b55e8eab6cf2f4f9bacb2bebac5de9889b |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW46.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW46.md","reports/tasks/04-07/p07/evidence/review46-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW46-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW46-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW46-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제46차 반려 원본과 이전 이력을 보존했다. 0152a9b의 세 지적을 재현하고 공통 푸시 판정 교정 1/3을 사용했다. 267dbcd에서 통합 358건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 145개를 사용했다. 두 방식과 전체 회귀에서 R46 관측 36개 일치. R28~34, R36~38, R40~45 관측 675개 유지. P07 결과 색인 79건. |
| candidate_sha | 267dbcd12a211686bb90ac1c0da3768d48d17d92 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW46.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW46.md","reports/tasks/04-07/p07/evidence/review46-after.txt","reports/tasks/04-07/p07/evidence/review46-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW46-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW47-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW47-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 03ee9af 교정 전. 다른 작업에서 푸시한 뒤 원 작업이 제출한 경우와 브랜치 없는 PR의 첫 발급과 제출에서 3건 실패. |
| candidate_sha | 03ee9af120c50d4117c7dee5353e9afd042f3f4c |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW47.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW47.md","reports/tasks/04-07/p07/evidence/review47-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW47-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW47-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW47-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 부분 교정. 제47차 03ee9af 반려 원본 보존. R47-1·2의 세 실패를 재현하고 푸시 판정 교정 2/3을 사용했다. 0424d1f에서 통합 361건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 149개. 새 관측 18개와 이전 711개 지문 대조, PRBEFORE의 A 복귀 전 보류는 별도 검증. P07 결과 색인 81건. R47-3·4 미해결. |
| candidate_sha | 0424d1f0a6c36513d5d6549a0668b87b92df024c |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW47.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW47.md","reports/tasks/04-07/p07/evidence/review47-after.txt","reports/tasks/04-07/p07/evidence/review47-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW47-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW48-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW48-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 1a54016 교정 전. 인계 뒤 원 작업이 A→B→A로 변경된 이관 DB에서 종속 배정 201, 정상 외부 PR의 필수 검사와 독립 승인이 있는데도 미수용. |
| candidate_sha | 1a540161cf8129ae23418bfe81f7a047f7bb0570 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW48.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW48.md","reports/tasks/04-07/p07/evidence/review48-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW48-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW48-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW48-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제47차 반려 후 마지막 교정. 1a54016의 R47-3·4 실패 두 건을 재현했다. 72cfbea에서 이관·실시간 재배정과 외부 PR 수용을 대조했다. 통합 363건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 152개. 새 관측 38개와 이전 729개 지문 대조. P07 결과 색인 83건. |
| candidate_sha | 72cfbea538ae2ecc1629f5245abffe1a83c41d4c |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW48.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW48.md","reports/tasks/04-07/p07/evidence/review48-after.txt","reports/tasks/04-07/p07/evidence/review48-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW48-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW49-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW49-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 435928f 교정 전. 검토 중 C→A 이후에도 승인 유효, 다른 작업에 검토자를 배정했을 때 정상 후속 배정 409, 이관 뒤 같은 SHA의 다른 PR 이의에도 409. |
| candidate_sha | 435928fb3bad7f7902fd40e03938d6465d636c0e |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW49.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW49.md","reports/tasks/04-07/p07/evidence/review49-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW49-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW49-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW49-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제48차 반려 후 승인된 추가 교정. 435928f에서 세 건을 재현했다. d8d61e0에서 PR로 확인한 브랜치의 SHA 이탈, 다른 작업의 첫 검토자 배정과 실제 인계 구분, 이관 DB의 외부 승인 PR 귀속을 대조했다. 통합 366건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 153개. 새 관측 60개와 이전 767개 지문 대조. P07 결과 색인 85건. |
| candidate_sha | d8d61e0428b652db298521b3e1dfadceea3a2d3d |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW49.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW49.md","reports/tasks/04-07/p07/evidence/review49-after.txt","reports/tasks/04-07/p07/evidence/review49-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW49-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW50-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW50-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 8226c1c 교정 전. B→A 이탈 뒤 기존 보고 유효·제출 201. 인계 뒤 이의 철회만으로 완료 1건 추가·발급 409. 첫 수용 전에 이의를 해소하고 인계한 뒤 재판정 시 정상 발급 409. |
| candidate_sha | 8226c1c1af73ffd9ca1a153421be53f53f649f50 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW50.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW50.md","reports/tasks/04-07/p07/evidence/review50-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW50-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW50-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW50-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제49차 반려 후 추가 교정. 8226c1c에서 세 건을 재현했다. d7221e0에서 최초 ref 확인 전 이탈과 검토자 인계 전후 이의에 대한 완료·후속 발급 판정을 대조했다. 통합 369건·단위 14건 통과, X-06 별도 환경 2건 제외. 이전 DB 153개. 새 관측 30개와 이전 827개 지문 대조. P07 결과 색인 87건. |
| candidate_sha | d7221e017bdab7b5b6edef0fc1c0659f0910914d |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW50.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW50.md","reports/tasks/04-07/p07/evidence/review50-after.txt","reports/tasks/04-07/p07/evidence/review50-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW50-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW51-REPRO-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW51-REPRO-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 15ca5a3 교정 전. 인계 후 복귀·재이동에서 옛 승인으로 추가 완료와 종속 발급 201. 과거 다른 브랜치 때문에 PR 변경 뒤 발급·제출 201과 수용. 늦은 개발 개정판으로 기존 진행 조회 누락. |
| candidate_sha | 15ca5a3dc25ccdc6d7e17f1be62a00b8c1b9e98e |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW51.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW51.md","reports/tasks/04-07/p07/evidence/review51-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW51-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW51-FIX-20261224 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW51-FIX-20261224 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제50차 반려 후 추가 교정. 15ca5a3에서 반례 5건 재현. d5f5fc7에서 검토자 복귀 뒤 승인 조건, 과거 배정과 확인된 PR ref, 늦은 개정판 처리 대조. 통합 374건·단위 14건 통과, X-06 별도 환경 두 건 제외. 이전 DB 153개. 새 관측 52개와 이전 857개 대조. P07 결과 색인 89건. |
| candidate_sha | d5f5fc7947bb4b0dad3aa736dad759af2c66afc4 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW51.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW51.md","reports/tasks/04-07/p07/evidence/review51-after.txt","reports/tasks/04-07/p07/evidence/review51-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW51-FIX-20261224에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW52-REPRO-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW52-REPRO-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 9700ffc 교정 전. 같은 PR의 푸시·병합이 거절된 후 관측과 다른 후보의 검토자 발급이 각각 201이었다. 재제출 후 이탈과 복귀도 감지하지 못해 기존 보고로 수용됐다. |
| candidate_sha | 9700ffc87089111e646ffc65669c92b33cdec26a |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW52.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW52.md","reports/tasks/04-07/p07/evidence/review52-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW52-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW52-FIX-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW52-FIX-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제51차 반려 후 추가 교정. 9700ffc에서 두 지적을 시험 3건으로 재현. d7e6560에서 같은 PR의 푸시·병합 거절 전 확인한 브랜치를 검토 배정·제출·재기동 시 대조. 통합 377건·단위 14건 통과, X-06 별도 환경 두 건 제외. 이전 DB 153개. 새 관측 16개와 이전 909개 대조. P07 결과 색인 91건. |
| candidate_sha | d7e6560bae6375a26aeb2776891660d9d47a9933 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW52.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW52.md","reports/tasks/04-07/p07/evidence/review52-after.txt","reports/tasks/04-07/p07/evidence/review52-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW52-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW53-REPRO-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW53-REPRO-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 457eeef 교정 전. 이의 철회 후 옛 승인으로 완료와 발송 대기 각 2건 및 종속 발급 201. 인계 대기 중 미수용 뒤 브랜치 이탈 0건. 폐기 세대의 전송 거절 본문이 409 계약과 불일치. |
| candidate_sha | 457eeeff1b032847d0bbbca45fff7a760a66c481 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW53.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW53.md","reports/tasks/04-07/p07/evidence/review53-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW53-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW53-FIX-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW53-FIX-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제52차 반려 후 추가 교정. 457eeef에서 세 지적을 시험 3건으로 재현. e476d4f에서 인계 후 SHA 기준 재판정, 지연된 인계 시점의 수용과 폐기 세대 409 응답을 대조. 통합 379건·단위 14건 통과, X-06 별도 환경 두 건 제외. 이전 DB 153개. 새 관측 39개와 이전 925개 대조. P07 결과 색인 93건. |
| candidate_sha | e476d4f2683e3c13ee1b620b8214535167f35d3a |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW53.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW53.md","reports/tasks/04-07/p07/evidence/review53-after.txt","reports/tasks/04-07/p07/evidence/review53-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW53-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW54-REPRO-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW54-REPRO-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 7c94d8e 교정 전. 복귀한 검토자 보고로 재수용 및 종속 발급 201. 제출 후 이탈의 전송 거절 본문이 409 계약과 불일치. 두 번째·세 번째 검토의 만료를 첫 검토로 잘못 안내. |
| candidate_sha | 7c94d8e7399a0285f9c421e998e957cf34b9a18d |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW54.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW54.md","reports/tasks/04-07/p07/evidence/review54-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW54-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW54-FIX-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW54-FIX-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제53차 반려 후 추가 교정. 7c94d8e에서 세 지적을 시험 3건으로 재현. 57036c3에서 복귀 후 외부 승인 갱신, 검토 제출 후 이탈의 전송 409 본문, G5의 검토 만료 안내를 대조. 통합 382건·단위 14건 통과, X-06 별도 환경 두 건 제외. 이전 DB 153개. 새 관측 26개와 이전 964개 대조. P07 결과 색인 95건. |
| candidate_sha | 57036c37a696c2bc3eca4aa3529cb54b784bc9ca |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW54.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW54.md","reports/tasks/04-07/p07/evidence/review54-after.txt","reports/tasks/04-07/p07/evidence/review54-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW54-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW55-REPRO-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW55-REPRO-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | d9c0eed 교정 전. 외부 재승인과 새 수용 판정 뒤에도 새 역할 인계 409. 최종 검토 중 이탈을 이관한 뒤 전송 409 본문이 RejectionList 계약과 불일치. |
| candidate_sha | d9c0eed4d0145ab3450d7f9ec6612f92ee46d257 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW55.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW55.md","reports/tasks/04-07/p07/evidence/review55-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW55-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW55-FIX-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW55-FIX-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제54차 반려 후 추가 교정. d9c0eed에서 두 지적을 재현. 36044b9에서 검토자 복귀 후 정식 승인 기록과 독립 외부 재승인 구분, 이관한 검토의 세대별 전송 거절을 확인. 통합 384건·단위 14건 통과, 별도 환경 X-06 두 건 제외. 이전 DB 153개. 새 관측 28개와 이전 990개 대조. P07 결과 색인 97건. |
| candidate_sha | 36044b9929cd78e8f611b62d85b6879ce66472d9 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW55.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW55.md","reports/tasks/04-07/p07/evidence/review55-after.txt","reports/tasks/04-07/p07/evidence/review55-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW55-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW56-REPRO-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW56-REPRO-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 13593fe 교정 전. 같은 SHA의 PR 7과 PR 8을 구분하지 못해 이관한 DB에서만 PR 8의 첫 판정이 거절됨. 검토 종료와 세대 폐기 뒤 전송이 차단됐으나 영수증의 사유가 둘 다 DB 오류로 기록됨. |
| candidate_sha | 13593fe7ee64ddf915fc06dba5eb628d1925a358 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW56.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW56.md","reports/tasks/04-07/p07/evidence/review56-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW56-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW56-FIX-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW56-FIX-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제55차 반려 후 추가 교정. 13593fe에서 세 시험으로 두 지적을 재현. 3cb2a9e에서 이전 판정의 PR 귀속과 발송 직전 거절 사유·교정 안내 보존 확인. 통합 387건·단위 14건 통과, 별도 환경 X-06 두 건 제외. 이전 DB 154개. 새 관측 26개와 이전 1,018개 대조. P07 결과 색인 99건. |
| candidate_sha | 3cb2a9eba25dab44db85c8b265078ceebc803819 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW56.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW56.md","reports/tasks/04-07/p07/evidence/review56-after.txt","reports/tasks/04-07/p07/evidence/review56-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW56-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW57-REPRO-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW57-REPRO-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 1c68f74 교정 전. 두 수용 판정을 모두 구버전에서 이관하면 정상 인계와 종속 배정이 각각 409, 인계 후 브랜치 재사용이 이탈·위반 각 1건으로 복원됨. 세 시험 중 대조 한 건 통과, 두 건 실패. |
| candidate_sha | 1c68f740e8399b2482d45ef77a15fb7311a70619 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW57.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW57.md","reports/tasks/04-07/p07/evidence/review57-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW57-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW57-FIX-20261225 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW57-FIX-20261225 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제56차 반려 후 추가 교정. 1c68f74에서 두 판정을 이관할 때 인계·종속 배정이 차단되고 인계 이후 이탈·위반이 복원됨을 재현. f0f2b02에서 서비스 설정으로 PR 범위를 확정하고 원본 보존과 인계 종료 시점을 확인. 통합 390건·단위 14건 통과, 별도 환경 X-06 두 건 제외. 이전 DB 158개. 새 관측 26개와 이전 1,044개 대조. P07 결과 색인 101건. |
| candidate_sha | f0f2b023c3de95043326e2080372edbc06f4f7ab |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW57.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW57.md","reports/tasks/04-07/p07/evidence/review57-after.txt","reports/tasks/04-07/p07/evidence/review57-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW57-FIX-20261225에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW58-REPRO-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW58-REPRO-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | d8855bd 교정 전. 구버전 두 판정의 이관과 서비스 기동 사이 이탈 건을 예약·실행했고 정상 요청을 조기 처리했다. 같은 저장소의 다른 작업은 뒤로 밀렸다. 세 시험 모두 실패. |
| candidate_sha | d8855bdfcd3cf2d70cbbc849844ed1a8dc0e859e |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW58.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW58.md","reports/tasks/04-07/p07/evidence/review58-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW58-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW58-FIX-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW58-FIX-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제57차 반려 후 추가 교정. d8855bd에서 이탈 복원 전 재현 작업자를 기동하면 옛 요청이 실행됨을 확인. 4258f5c에서 해당 작업의 예약·시작을 보류해 이탈 건은 실행 0회, 정상 건은 복원 뒤 1회, 무관 작업은 대기 중에도 진행. 통합 393건·단위 14건 통과, 별도 환경 X-06 두 건 제외. 이전 DB 161개. 새 관측 15개와 이전 1,070개 대조. P07 결과 색인 103건. |
| candidate_sha | 4258f5c7f5a7eff482f5591e6a25f9ec5f8dacc4 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW58.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW58.md","reports/tasks/04-07/p07/evidence/review58-after.txt","reports/tasks/04-07/p07/evidence/review58-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW58-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW59-REPRO-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW59-REPRO-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 2c8d785 교정 전. 동일한 순서에서 구버전 INVALID의 A 복귀 무효화만 409 WrongCandidate로 실패하고 현행 대조는 201로 진행했다. |
| candidate_sha | 2c8d78544dd3a5010fef4d7649eb080ecbaf2c5f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW59.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW59.md","reports/tasks/04-07/p07/evidence/review59-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW59-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW59-FIX-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW59-FIX-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제58차 반려 후 추가 교정. 2c8d785에서 구버전 B 무효화 뒤 A 복귀 시 409 WrongCandidate를 재현했다. de57298에서 명시적 A 복귀 무효화와 검토자 새 세대를 허용하고 이탈 위반과 원래 권한 회수를 보존했다. 통합 395건·단위 14건 통과. 다른 SHA로 수행한 X-06 두 건은 제외. 이전 DB 161개, 새 관측 4개와 과거 1,085개 대조. P07 결과 색인 105건. |
| candidate_sha | de57298b2cf13d28b53e98634ec374d28b862920 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW59.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW59.md","reports/tasks/04-07/p07/evidence/review59-after.txt","reports/tasks/04-07/p07/evidence/review59-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW59-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW60-REPRO-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW60-REPRO-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 0119bd7 교정 전. 최종 만료한 A를 다시 무효화하고 G3에 발급한 두 요청이 각각 201이어서 기대값 409를 위반했다. |
| candidate_sha | 0119bd7abf103bf20bb193b85d735b4a68ea7e48 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW60.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW60.md","reports/tasks/04-07/p07/evidence/review60-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW60-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW60-FIX-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW60-FIX-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제59차 반려 후 추가 교정. 0119bd7에서 최종 만료한 A가 B 무효화 후 복귀할 때 무효화와 세 번째 권한 발급이 201로 성공하는 결함을 재현했다. 6144fd9에서 재기동 전후 두 요청이 409로 거부되고 발급 2, 활성 0, 검토 시작 2, 대체 1, 기존 정지 결정과 outbox 각 1건임을 확인했다. 통합 396건·단위 14건 통과. 다른 SHA로 수행한 X-06 두 건 제외. 이전 DB 161개, 새 관측 4개와 과거 1,089개 대조. P07 결과 색인 107건. |
| candidate_sha | 6144fd968b5dffce637ce491a343bede2d4f1b94 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW60.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW60.md","reports/tasks/04-07/p07/evidence/review60-after.txt","reports/tasks/04-07/p07/evidence/review60-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW60-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW61-REPRO-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW61-REPRO-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 422327a 교정 전. 두 외부 판정 이관 뒤 첫 PR 8 제출 시 인수·재현 409, 예약 0건. PR 7 정상 대조는 통과했다. |
| candidate_sha | 422327a75ec20654eb24476c9073ce797a95d703 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW61.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW61.md","reports/tasks/04-07/p07/evidence/review61-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW61-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW61-FIX-20261226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW61-FIX-20261226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제60차 반려 후 추가 교정. 422327a에서 구버전 외부 수용 2건을 이관하고 처음 PR 8을 연결하면 과거 판정이 복원 대기로 바뀌어 현행 인수와 새 재현 요청이 409로 거부됐다. ba53ba6에서 PR 7과 PR 8 모두 대기 0, 인수 201, 신규 202, 재조회 200, 재기동 뒤 요청별 키 1개와 과거 판정·원장 불변을 확인했다. 통합 397건·단위 14건 통과. 다른 SHA로 수행한 X-06 두 건 제외. 이전 DB 162개, 새 관측 6개와 과거 1,093개 대조. P07 결과 색인 109건. |
| candidate_sha | ba53ba6ac2b6d96909b4574786aca875e4ff80d2 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW61.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW61.md","reports/tasks/04-07/p07/evidence/review61-after.txt","reports/tasks/04-07/p07/evidence/review61-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW61-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |

#### 회차 P07-REVIEW62-REPRO-20262226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW62-REPRO-20262226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | fec13db 교정 전. 구버전 인계 후 외부 PR 8 최초 수용이 PR 7의 재승인으로 처리돼 서비스 직접 이관과 단독 이관 뒤 기동 모두 정상 배정이 재기동 전후 409로 거절됐다. |
| candidate_sha | fec13db673a3d52f51bfed6d07e04911318f9e42 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW62.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW62.md","reports/tasks/04-07/p07/evidence/review62-before.txt"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW62-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |
| run_id_note | 회차 번호 치환으로 날짜 부분도 변경됨. 원 ID를 유지한다. 연결 사건 날짜는 2026-12-26이며 관측 시각은 미확인. |

#### 회차 P07-REVIEW62-FIX-20262226 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW62-FIX-20262226 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 04-07 PR #140 제61차 반려 뒤 추가 교정. fec13db에서 내부 전이 없이 인계 전 PR 7과 인계 뒤 PR 8을 외부 수용한 구버전 DB 이관 시 정상 종속 배정 409를 재현했다. 47e0760에서 두 기동 순서 모두 최초 201·재기동 뒤 200·배정과 시도 각 1건이다. 같은 PR과 필수 검사 미설정에서는 새 승인과 판정까지 409를 유지했다. 통합 398건·단위 14건 통과. 다른 SHA로 수행한 X-06 두 건 제외. 이전 DB 165개, 새 관측 34개와 과거 1,099개 대조. P07 결과 색인 111건. |
| candidate_sha | 47e0760d82012ce4daf1acaed19ef0119a6db4e2 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW62.md) |
| verification_scope | 교정 전후 격리 부분 검증. 반복 대조는 해당 회차에 포함한다. 실제 평가·원격 시험·최종 검수는 제외한다. |
| evidence | ["reports/tasks/04-07/p07/REVIEW62.md","reports/tasks/04-07/p07/evidence/review62-after.txt","reports/tasks/04-07/p07/evidence/review62-regression.json"] |
| observed_at | 미확인 |
| observed_at_reason | 04-07-P07-REVIEW62-FIX-20261226에 두 회차가 함께 기록됨. 연결된 원본에 회차별 결과 관측 시각이 없음. |
| run_id_note | 회차 번호 치환으로 날짜 부분도 변경됨. 원 ID를 유지한다. 연결 사건 날짜는 2026-12-26이며 관측 시각은 미확인. |

#### 회차 P07-REVIEW63-REPRO-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW63-REPRO-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T09:12:12+09:00 |
| observed_at_source | review63-regression.json · run_observations.P07-REVIEW63-REPRO-20261227 · pre-confirmed |
| verdict | FAIL |
| checks | 같은 DB에서 필수 검사 설정 변경만으로 409 뒤 201, 반대 순서는 최초 발급 409. 두 기동 순서와 CI용 DB에서 재현. |
| candidate_sha | 1f2107560f8dd2075c6efbb71461daa4e134d09f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW63.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW63.md","reports/tasks/04-07/p07/evidence/review63-before.txt","reports/tasks/04-07/p07/evidence/review63-regression.json"] |

#### 회차 P07-REVIEW63-FIX-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW63-FIX-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T09:24:12+09:00 |
| observed_at_source | review63-regression.json · run_observations.P07-REVIEW63-FIX-20261227 · regression-confirmed |
| verdict | PASS |
| checks | 04-07 PR #140 제62차 반려 뒤 두 항목 교정. 1f21075에서 최초 검사 설정이 재기동 때 바뀌면서 같은 DB의 배정이 잘못 허용되거나 거절됐다. 802f04b에서 최초 미설정은 새 승인·수용 전 409, 최초 설정은 전환 뒤 첫 201·재조회 200, 철회 뒤 409였다. 기존 P07 111건의 시각 7건과 미확인 사유 104건, 원 ID 오류 2건의 주석을 대조했다. 이번 두 건의 시각은 개별 기록했다. P07 총 113건. 통합 399건·단위 14건 통과, X-06 두 건 제외. 원장 57건, 이전 DB 165개, 신규 16개 및 과거 1,133개 관측 대조. |
| candidate_sha | 802f04bad0257c354f6fbb4dd5e0d2053c554fbb |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW63.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW63.md","reports/tasks/04-07/p07/evidence/review63-after.txt","reports/tasks/04-07/p07/evidence/review63-regression.json"] |

#### 회차 P07-REVIEW64-REPRO-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW64-REPRO-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T19:09:57+09:00 |
| observed_at_source | review64-regression.json · run_observations.P07-REVIEW64-REPRO-20261227 · pre-confirmed |
| verdict | FAIL |
| checks | eb96416의 SHA 범위 판정에서 재기동 뒤 409→201, 인계 전 이관 판정에서 설정 변경 양방향 모두 재승인 조건이 역전됐다. main 생성 DB와 CI 형태에서 두 결함을 재현했다. |
| candidate_sha | eb9641640b97eade1a2200c0544a44c9e84d66c4 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW64.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW64.md","reports/tasks/04-07/p07/evidence/review64-before.txt","reports/tasks/04-07/p07/evidence/review64-regression.json"] |

#### 회차 P07-REVIEW64-FIX-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW64-FIX-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T19:22:57+09:00 |
| observed_at_source | review64-regression.json · run_observations.P07-REVIEW64-FIX-20261227 · regression-confirmed |
| verdict | PASS |
| checks | 04-07 PR #140 제63차 반려 뒤 두 항목 교정. eb96416에서 설정만 바꿔도 D2가 발급되거나 이관 판정의 재승인 필요 여부가 뒤집혔다. 28bc492에서 SHA 범위의 이의 뒤 D2는 409 세 번, 배정·시도 0건이었다. 인계 후 신규와 이관 모두 J1 미설정이면 이의 해소 뒤 새 승인과 J3 수용까지 G6·D2 각 409, 최초 설정이면 다른 PR에서 J2 수용. 진행 시 각 201·재조회 200과 단일 배정을 확인했다. 통합 401건·단위 14건 통과, 별도 X-06 두 건 제외. 이전 DB 165개, 신규 16개 및 이전 1,149개 관측 대조. P07 115건. |
| candidate_sha | 28bc492be78c0a965c917b6195a366361c6a7099 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW64.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW64.md","reports/tasks/04-07/p07/evidence/review64-after.txt","reports/tasks/04-07/p07/evidence/review64-regression.json"] |

#### 회차 P07-REVIEW65-REPRO-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW65-REPRO-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T19:47:43+09:00 |
| observed_at_source | review65-regression.json · run_observations.P07-REVIEW65-REPRO-20261227 · pre-confirmed |
| verdict | FAIL |
| checks | faa4af2에서 4회차 일반·대체 검토가 만료됐을 때 최초 결정과 누락 결정 복원 모두 독립 검토 한도 소진과 검토 정책 변경의 별도 승인·반영 필요성을 안내하지 않았다. 2회 사용 대조군은 최초·복원 안내가 모두 정확했다. 새 후보 배정은 2회 사용 시 201, 4회 소진 시 각각 409였다. |
| candidate_sha | faa4af283f3816d7f402b8904fd52ed91fa45d3b |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW65.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW65.md","reports/tasks/04-07/p07/evidence/review65-before.txt","reports/tasks/04-07/p07/evidence/review65-regression.json"] |

#### 회차 P07-REVIEW65-FIX-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW65-FIX-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T20:02:10+09:00 |
| observed_at_source | review65-regression.json · run_observations.P07-REVIEW65-FIX-20261227 · regression-confirmed |
| verdict | PASS |
| checks | 04-07 PR #140 제64차 반려 R64-1 교정. faa4af2의 4회 만료 보고에서 누락된 정책 재결정 안내를 6de0656에서 복원했다. 2회 사용 후 새 후보는 201, 일반·대체 검토 4회 소진 시 각각 409였다. 재기동 후 최초 보고와 원 응답을 보존하고 누락 결정은 정지 시점의 회차로 복원했다. 만료별 결정과 client outbox 각 1건. 통합 403건·단위 14건 통과, 별도 X-06 두 건 제외. 이전 DB 165개, 신규 6개 및 이전 1,165개 관측 대조. P07 117건. |
| candidate_sha | 6de0656306a7941ab09a541a2631402eb172a68f |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW65.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW65.md","reports/tasks/04-07/p07/evidence/review65-after.txt","reports/tasks/04-07/p07/evidence/review65-regression.json"] |

#### 회차 P07-REVIEW67-REPRO-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW67-REPRO-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T20:51:12+09:00 |
| observed_at_source | review67-r27-2.json · run_observations.P07-REVIEW67-REPRO-20261227 · GitHub 52103027282 / 161108191850 · test result |
| verdict | FAIL |
| checks | 20e4b43의 PR CI 52103027282에서 R27-2의 첫 재기동 후 이전 검토가 current=true로 남았다. 재현 202, 모의 병합 200·요청 2건, 판정 accepted로 240/241이었다. |
| candidate_sha | 20e4b43ac3511881bb28eecf7363b4ed067ff498 |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW67.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW67.md","reports/tasks/04-07/p07/evidence/review67-before.txt","reports/tasks/04-07/p07/evidence/review67-r27-2.json"] |

#### 회차 P07-REVIEW67-FIX-20261227 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-REVIEW67-FIX-20261227 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-27T21:04:34+09:00 |
| observed_at_source | review67-r27-2.json · run_observations.P07-REVIEW67-FIX-20261227 · last isolated suite checked |
| verdict | PASS |
| checks | 04-07 PR #140 부분 검증. 제66차 독립 승인 20e4b43의 CI 52103027282는 3/4였다. R27-2의 합성 이력에 남은 브랜치 확정 순번 상한 0이 구버전 DB와 다른 결과를 냈다. dafee85에서 시험만 교정했다. 격리 PostgreSQL의 CI 합성과 main 이관에서 검토 전이 시험 각 241/241, R27 관측 51개 일치. 두 번의 재기동 각각 이전 세대의 재현·모의 병합은 모두 409, 모의 요청 0건이었다. 정상 대조의 재현은 202와 재조회 200, 모의 병합은 모두 200과 둘째 추가 요청 0건이었다. P07 119건. |
| candidate_sha | dafee85fad07fb65e0c44c117b04ba4225d140be |
| latest_report | [보고](../reports/tasks/04-07/p07/REVIEW67.md) |
| verification_scope | 격리 검증. 원격 시험·봉인 평가·최종 검수 제외. |
| evidence | ["reports/tasks/04-07/p07/REVIEW67.md","reports/tasks/04-07/p07/evidence/review67-after.txt","reports/tasks/04-07/p07/evidence/review67-r27-2.json"] |

#### 회차 P07-GH-R1 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-GH-R1 |
| revision | 1 |
| execution_kind | actual |
| observed_at | 2026-12-27T13:28:53.806083+00:00 |
| observed_at_source | github-20261228.json · gh_r1.observed_at · 시험 저장소 결과 재조회 |
| verdict | PASS |
| checks | PR #4 최초 회수 204 뒤 200 실패 보존. 별도 대조 204·401 인정 후 승인된 옛 SHA로 병합 거부 409, 변경 3건에 옛 승인 적용 0건. 미병합 유지. |
| candidate_sha | bd23f089507308b52449304f91a15d4ff3220ef4 |
| latest_report | [보고](../reports/tasks/04-07/p07/GITHUB-20261228.md) |
| verification_scope | HeaInSeo/ieo_poc_test의 GitHub 동작에 한정. 모델 호출 및 숨긴 결함 채점 제외. |
| evidence | ["reports/tasks/04-07/p07/GITHUB-20261228.md","reports/tasks/04-07/p07/evidence/github-20261228.json"] |

#### 회차 P07-GH-R2 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P07-GH-R2 |
| revision | 1 |
| execution_kind | actual |
| observed_at | 2026-12-28T00:05:40.123479+00:00 |
| observed_at_source | github-20261228.json · gh_r2.observed_at · 시험 저장소 결과 재조회 |
| verdict | PASS |
| checks | PR #5 값 16 반려, 17 교정 승인. 두 필수 검사 성공, 승인 SHA 조건부 병합 1건과 main CI 성공. |
| candidate_sha | e626a3481ea14f71e683a0681f0e996cc57f98a8 |
| latest_report | [보고](../reports/tasks/04-07/p07/GITHUB-20261228.md) |
| verification_scope | HeaInSeo/ieo_poc_test의 GitHub 동작에 한정. 모델 호출 및 숨긴 결함 채점 제외. |
| evidence | ["reports/tasks/04-07/p07/GITHUB-20261228.md","reports/tasks/04-07/p07/evidence/github-20261228.json"] |

### P08 · 이미지와 품질 프로파일의 재현성

연결 작업: ["03-07","05-04"] · 실행 SEED 한정 12/12, 재생성 6/6, 변이 5/5 검출. P08 전체 판정·05-04 수용·승격 보류. · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: [보고](../reports/tasks/05-04/p08-seed/REPORT.md)

#### 회차 P08-SEED-ISO-R1 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P08-SEED-ISO-R1 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-29T10:46:04+09:00 |
| verdict | PASS |
| checks | 12/12 |
| candidate_sha | ae7c97f39b46bb577ab48cff6630199873d0afa5 |
| latest_report | [보고](../reports/tasks/05-04/p08-seed/REPORT.md) |
| verification_scope | T06 고정 이미지의 합성 프로파일 격리 재현만. COMMON·PRODUCT와 별개. |
| evidence | ["reports/tasks/05-04/p08-seed/REPORT.md","reports/tasks/05-04/p08-seed/FREEZE.md","reports/tasks/05-04/p08-seed/SHA256SUMS","reports/tasks/05-04/p08-seed/INPUTS.sha256","reports/tasks/05-04/p08-seed/run.log","reports/tasks/05-04/p08-seed/verdict.log","reports/tasks/05-04/p08-seed/replay.py","reports/tasks/05-04/p08-seed/verify.py","reports/tasks/05-04/p08-seed/seed.py"] |

### P09 · eBPF 관측과 출처 확인

연결 작업: ["08-03"] · 실행 격리 합성 회차 3건 기록 · 판정 PASS · 평가 종료 True · 처분 미판정

최근 보고: [보고](../reports/tasks/08-03/p09-observation-20261119/REPORT.md)

#### 회차 P09-08-03-44514382183 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P09-08-03-44514382183 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| candidate_sha | 28fb685e18587e023b4c0e3e8b19fe117882f142 |
| verification_scope | 초기 판정 실패 |
| latest_report | [보고](../reports/tasks/08-03/p09-observation-20261119/REPORT.md) |
| evidence | ["https://github.com/HeaInSeo/ieo_poc/actions/runs/44514382183","reports/tasks/08-03/p09-observation-20261119/evidence/44514382183-fail.tar.gz"] |

#### 회차 P09-08-03-44515801821 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P09-08-03-44515801821 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| candidate_sha | f7c7766638c39276d28907d3dc327c4443438261 |
| verification_scope | 18/18 · 독립 검토 반려 |
| latest_report | [보고](../reports/tasks/08-03/p09-observation-20261119/REPORT.md) |
| evidence | ["https://github.com/HeaInSeo/ieo_poc/actions/runs/44515801821","reports/tasks/08-03/p09-observation-20261119/evidence/44515801821-pass-intermediate.tar.gz"] |

#### 회차 P09-08-03-44516175173 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P09-08-03-44516175173 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| candidate_sha | 0d23d73d73e1237de86657eb64dad01b5145fbd4 |
| verification_scope | 18/18 · 독립 검토 승인 |
| latest_report | [보고](../reports/tasks/08-03/p09-observation-20261119/REPORT.md) |
| evidence | ["https://github.com/HeaInSeo/ieo_poc/actions/runs/44516175173","reports/tasks/08-03/p09-observation-20261119/evidence/44516175173-pass.tar.gz"] |

### P10 · 보안 위반 탐지와 실제 차단

연결 작업: ["08-04"] · 실행 격리 합성 회차 2건 기록 · 판정 PASS · 평가 종료 True · 처분 미판정

최근 보고: [보고](../reports/tasks/08-04/p10-defensive-20261119/REPORT.md)

#### 회차 P10-08-04-44519648688 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P10-08-04-44519648688 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| candidate_sha | 955244841295d515a49adc2d1252d45f03ac2130 |
| verification_scope | 정책 비교에서 중단. 시도 0건. |
| latest_report | [보고](../reports/tasks/08-04/p10-defensive-20261119/REPORT.md) |
| evidence | ["https://github.com/HeaInSeo/ieo_poc/actions/runs/44519648688","reports/tasks/08-04/p10-defensive-20261119/evidence/44519648688-evidence.tar.gz"] |

#### 회차 P10-08-04-44520476538 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P10-08-04-44520476538 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| candidate_sha | b0ddefaf7882118a1fa1e69e22d38b2a46fb3c12 |
| verification_scope | 7/7 · 격리 합성 TCP 탐지·차단. |
| latest_report | [보고](../reports/tasks/08-04/p10-defensive-20261119/REPORT.md) |
| evidence | ["https://github.com/HeaInSeo/ieo_poc/actions/runs/44520476538","reports/tasks/08-04/p10-defensive-20261119/evidence/44520476538-evidence.tar.gz"] |

### P11 · 선언 정책과 애플리케이션 권한 경계

연결 작업: ["08-05"] · 실행 격리 합성 3건. 최초 28건과 독립 사전 동결 누락 6건은 참고 기록. 별도 L03-R2 34/34와 P07 대조 완료. · 판정 PASS · 평가 종료 True · 처분 미판정

최근 보고: [보고](../reports/tasks/08-05/p11-acceptance-20261228/l03-r2/ACCEPTANCE.md)

#### 회차 P11-08-05-44516157756 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P11-08-05-44516157756 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 28/28 |
| latest_report | [보고](../reports/tasks/08-05/p11-boundaries-20261119/REPORT.md) |
| candidate_sha | 5cdc60a32390f21e2084a5d61ab470b13dedddac |
| verification_scope | PSA·역할별 네트워크·합성 앱에 한정. P07 및 P11 전체 수용은 대기. |
| evidence | ["reports/tasks/08-05/p11-boundaries-20261119/REPORT.md","reports/tasks/08-05/p11-boundaries-20261119/evidence/isolated-p11.tar.gz","https://github.com/HeaInSeo/ieo_poc/actions/runs/44516157756","https://github.com/HeaInSeo/ieo_poc/pull/113","https://github.com/HeaInSeo/ieo_poc/commit/36e8ebc9b0f3c5dd0cb9be8576a60e91279495fb","https://github.com/HeaInSeo/ieo_poc/actions/runs/44517538380","https://github.com/HeaInSeo/ieo_poc/actions/runs/44518850154","https://github.com/HeaInSeo/ieo_poc/actions/runs/44516157756/job/135532565487"] |
| observed_at | 2026-11-19T11:39:13Z |

#### 회차 P11-08-05-52299096129 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P11-08-05-52299096129 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | INCONCLUSIVE |
| checks | 6/6 |
| latest_report | [보고](../reports/tasks/08-05/p11-acceptance-20261228/REPORT.md) |
| candidate_sha | 8a738a440578944fc6df59cefede631eaeb500be |
| verification_scope | 정리 후 체크섬 관측. 6/6 관측값 보존, L03 독립 사전 동결 증거가 없어 수용 제외. |
| evidence | ["reports/tasks/08-05/p11-acceptance-20261228/REPORT.md","reports/tasks/08-05/p11-acceptance-20261228/EXPECTATIONS.md","reports/tasks/08-05/p11-acceptance-20261228/direct.json","reports/tasks/08-05/p11-acceptance-20261228/job-excerpt.txt","reports/tasks/08-05/p11-acceptance-20261228/recheck.py","reports/tasks/08-05/p11-acceptance-20261228/test_recheck.py","https://github.com/HeaInSeo/ieo_poc/actions/runs/52299096129"] |
| observed_at | 2026-12-28T12:57:01.2291060Z |

#### 회차 P11-L03-R2 / revision 2

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P11-L03-R2 |
| revision | 2 |
| execution_kind | synthetic |
| observed_at | 2026-12-28T13:16:50.1466835Z |
| verdict | PASS |
| checks | 34/34 |
| latest_report | [보고](../reports/tasks/08-05/p11-acceptance-20261228/l03-r2/REPORT.md) |
| candidate_sha | e7762af5b5405b21b1c6deba2a22c3bbdfc89221 |
| verification_scope | 입장 4·역할별 수신기 12·역할 간 직접 6·소유권 12. L03 사전 동결 새 회차, 기존 실행과 P07은 분모에서 제외. |
| evidence | ["reports/tasks/08-05/p11-acceptance-20261228/l03-r2/REPORT.md","reports/tasks/08-05/p11-acceptance-20261228/l03-r2/FREEZE.md","reports/tasks/08-05/p11-acceptance-20261228/l03-r2/job-excerpt.txt","reports/tasks/08-05/p11-acceptance-20261228/l03-r2/p11-r2.tar.gz","reports/tasks/08-05/p11-acceptance-20261228/recheck.py","reports/tasks/08-05/p11-acceptance-20261228/test_recheck.py","https://github.com/HeaInSeo/ieo_poc/actions/runs/52302090311/job/161751222607","https://github.com/HeaInSeo/ieo_poc/commit/80bcf0a68c7807152124fcd227ffa168a544a619"] |

### P12 · 사용자 과업과 보고 이해도

연결 작업: ["04-09","07-04"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P13 · 완료 판정과 보고 전달

연결 작업: ["04-08"] · 실행 P13-ISO-R1 판정 무효, 별도 R2 격리 합성 19/19. 정식 배정과 평가 종료 보류. · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: [보고](../reports/tasks/04-08/p13-receipt/r2/REPORT.md)

#### 회차 P13-ISO-R1 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P13-ISO-R1 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-29T08:01:40+09:00 |
| verdict | INVALID |
| checks | 19건 관측 일치, 부트스트랩 미충족 |
| candidate_sha | 7b635166814c6debe7b79c46a37d8fa72b66ad41 |
| latest_report | [보고](../reports/tasks/04-08/p13-receipt/DISPOSITION-R1.md) |
| verification_scope | P13-ISO-R1 독립 반려 R1-1. 19건의 관측값은 일치하나 집계값을 직접 주입한 부트스트랩으로 인해 본시험 판정 무효. 원본 보존. |
| evidence | ["reports/tasks/04-08/p13-receipt/REPORT.md","reports/tasks/04-08/p13-receipt/FREEZE.md","reports/tasks/04-08/p13-receipt/SHA256SUMS","reports/tasks/04-08/p13-receipt/raw/test.log","reports/tasks/04-08/p13-receipt/replay.py","reports/tasks/04-08/p13-receipt/raw/E01.json","reports/tasks/04-08/p13-receipt/raw/E02.json","reports/tasks/04-08/p13-receipt/raw/E03.json","reports/tasks/04-08/p13-receipt/raw/E04.json","reports/tasks/04-08/p13-receipt/raw/E05.json","reports/tasks/04-08/p13-receipt/raw/E06.json","reports/tasks/04-08/p13-receipt/raw/N01.json","reports/tasks/04-08/p13-receipt/raw/N02.json","reports/tasks/04-08/p13-receipt/raw/N03.json","reports/tasks/04-08/p13-receipt/raw/V01.json","reports/tasks/04-08/p13-receipt/raw/V02.json","reports/tasks/04-08/p13-receipt/raw/V03.json","reports/tasks/04-08/p13-receipt/raw/V04.json","reports/tasks/04-08/p13-receipt/raw/V05.json","reports/tasks/04-08/p13-receipt/raw/V06.json","reports/tasks/04-08/p13-receipt/raw/V07.json","reports/tasks/04-08/p13-receipt/raw/V08.json","reports/tasks/04-08/p13-receipt/raw/V09.json","reports/tasks/04-08/p13-receipt/raw/V10.json","reports/tasks/04-08/p13-receipt/DISPOSITION-R1.md","reports/tasks/04-08/p13-receipt/REVIEW-R1.json"] |

#### 회차 P13-ISO-R2 / revision 2

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P13-ISO-R2 |
| revision | 2 |
| execution_kind | synthetic |
| observed_at | 2026-12-29T08:22:42+09:00 |
| verdict | PASS |
| checks | 19/19 |
| candidate_sha | ec3262023a6f57037845d419f2a9509411d8105c |
| latest_report | [보고](../reports/tasks/04-08/p13-receipt/r2/REPORT.md) |
| verification_scope | 격리 HTTP·PostgreSQL과 시험 수신기. 원본 기반 부트스트랩 6/6, 04-08 수용 제외. |
| evidence | ["reports/tasks/04-08/p13-receipt/r2/REPORT.md","reports/tasks/04-08/p13-receipt/r2/FREEZE.md","reports/tasks/04-08/p13-receipt/r2/SHA256SUMS","reports/tasks/04-08/p13-receipt/r2/raw/test.log","reports/tasks/04-08/p13-receipt/r2/raw/B03.json","reports/tasks/04-08/p13-receipt/r2/raw/B04.receiver.json","reports/tasks/04-08/p13-receipt/r2/raw/B05.receiver.json","reports/tasks/04-08/p13-receipt/r2/raw/B06.json","reports/tasks/04-08/p13-receipt/r2/raw/E06.json","reports/tasks/04-08/p13-receipt/DISPOSITION-R1.md"] |

### P14 · 종단 실증

연결 작업: ["08-06"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P16 · eBPF의 추가 발견과 Aya 구현 가치

연결 작업: ["08-08"] · 실행 사후 대조만 수행. P16 실행 전 기준 부재로 비교 불가. 신규 실험 미실행. · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: [보고](../reports/tasks/08-08/p16-retained/REPORT.md)

회차 없음 · 미실행

### P17 · 도그푸딩으로 코디네이터의 다음 변경 구현

연결 작업: ["06-01"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P18 · 자기 변경의 권한 분리와 복구

연결 작업: ["08-01"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P19 · GHCR 게시, 고정 digest 배포, 승격

연결 작업: ["06-02","08-07"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P20 · 신규 저장소 첫 셋업과 첫 PR에서 공통 품질 기준 적용

연결 작업: ["06-03","06-04"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P21 · NPG 책임·정책의 이전 형태와 동작 보존

연결 작업: ["04-10"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P22 · 공통 개발·검증 이미지의 구조와 재현성

연결 작업: ["03-06","03-08"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P23 · GitHub Actions의 거짓 성공 방지

연결 작업: ["05-01","05-02","05-03","06-03","06-04"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P24 · 내장 정책으로 신규 저장소 설정·검증·수정 반복

연결 작업: ["06-05","06-06"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P25 · 초기 정책 문서·카탈로그의 충실도와 정확성

연결 작업: ["03-04"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P26 · 실제 백로그의 산출과 자동화 충분성

연결 작업: ["07-01","07-02","07-03"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P27 · NPG 전환·책임 종료·복귀

연결 작업: ["07-06","07-07"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P28 · 직접 후속의 처분·이월과 코디네이터 정지 감지

연결 작업: ["04-11","04-12","07-05"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P33 · 결과 처분·코드 재사용·최종 스프린트 연결 검증

연결 작업: ["09-02","09-05"] · 실행 합성 회차 4건 기록 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: [보고](../reports/tasks/09-02/submission-review-20261119/REPORT.md)

#### 회차 P33-09-02-SYNTHETIC-01 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P33-09-02-SYNTHETIC-01 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 28/32 |
| latest_report | [보고](../reports/tasks/09-02/p33-synthetic/REPORT.md) |

#### 회차 P33-09-02-SYNTHETIC-02 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P33-09-02-SYNTHETIC-02 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | PASS |
| checks | 32/32 |
| candidate_sha | 043546583aa46bf038f51122fc5dbe166d4bbc97 |
| base_recheck | 28/32 |
| prior_run_id | P33-09-02-SYNTHETIC-01 |
| latest_report | [보고](../reports/tasks/09-02/independent-retest/REPORT.md) |

#### 회차 P33-09-02-SYNTHETIC-03 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P33-09-02-SYNTHETIC-03 |
| revision | 1 |
| execution_kind | synthetic |
| verdict | FAIL |
| checks | 32/34 |
| latest_report | [보고](../reports/tasks/09-02/remaining-synthetic/REPORT.md) |

#### 회차 P33-09-02-SYNTHETIC-04 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P33-09-02-SYNTHETIC-04 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-11-19T00:02:46+09:00 |
| verdict | PASS |
| checks | 34/34 |
| candidate_sha | 4f0468f9afde904791c3af32ffc7dcd008d77e1c |
| prior_run_id | P33-09-02-SYNTHETIC-03 |
| verification_scope | 교정 담당의 동결 재실행. 해당 SHA의 독립 코드 승인은 중앙 인계로 확인. |
| latest_report | [보고](../reports/tasks/09-02/submission-review-20261119/REPORT.md) |
| evidence | ["reports/tasks/09-02/submission-review-20261119/exact-4f-frozen.txt","reports/tasks/09-02/remaining-correction-20261119/REPORT.md"] |

### P34 · repo 수명 동안 에이전트 지속성

연결 작업: ["04-13"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P35 · 자식 에이전트의 역할·보고·복원 경계

연결 작업: ["04-14"] · 실행 P35-ISO-R2 R1 무효 보존. 합성 접근 26·배정 4·복원 1·보류 5·사용량 2 대조 일치, 변이 8/8 검출. 실제 계측·검수 보류. · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: [보고](../reports/tasks/04-14/p35-offline/r2/REPORT.md)

#### 회차 P35-ISO-R1 / revision 1

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P35-ISO-R1 |
| revision | 1 |
| execution_kind | synthetic |
| observed_at | 2026-12-29T09:32:53+09:00 |
| verdict | INVALID |
| checks | 원본 35건, 판정 무효 |
| candidate_sha | 363e154c373cc1f264163adf16e292beaec84f51 |
| latest_report | [보고](../reports/tasks/04-14/p35-offline/DISPOSITION-R1.md) |
| verification_scope | P35-ISO-R1 판정 무효. 진행 전 귀속 대조와 거부 효과 관측 부족, 세대 혼합 분류 오류. 35건의 원본 및 반려 보존. |
| evidence | ["reports/tasks/04-14/p35-offline/REPORT.md","reports/tasks/04-14/p35-offline/FREEZE.md","reports/tasks/04-14/p35-offline/SHA256SUMS","reports/tasks/04-14/p35-offline/raw.json","reports/tasks/04-14/p35-offline/fixture.py","reports/tasks/04-14/p35-offline/adjudicate.py","reports/tasks/04-14/p35-offline/run.log","reports/tasks/04-14/p35-offline/DISPOSITION-R1.md","reports/tasks/04-14/p35-offline/REVIEW-R1.json"] |

#### 회차 P35-ISO-R2 / revision 2

| 필드 | 실제 기록 |
| --- | --- |
| run_id | P35-ISO-R2 |
| revision | 2 |
| execution_kind | synthetic |
| observed_at | 2026-12-29T09:45:34+09:00 |
| verdict | PASS |
| checks | 38/38 |
| candidate_sha | 77e7031a48dac8742df7507e1fca7c90c9228994 |
| latest_report | [보고](../reports/tasks/04-14/p35-offline/r2/REPORT.md) |
| verification_scope | SQLite 합성 역할과 부모 프로세스 복원. 계측 누락은 INCONCLUSIVE. 실제 권한·공급자·04-14 수용 제외. |
| evidence | ["reports/tasks/04-14/p35-offline/r2/REPORT.md","reports/tasks/04-14/p35-offline/r2/FREEZE.md","reports/tasks/04-14/p35-offline/r2/SHA256SUMS","reports/tasks/04-14/p35-offline/r2/raw.json","reports/tasks/04-14/p35-offline/r2/fixture.py","reports/tasks/04-14/p35-offline/r2/adjudicate.py","reports/tasks/04-14/p35-offline/r2/run.log"] |

### P36 · 표준 형식의 작성과 결정 지원

연결 작업: ["04-16","07-04"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

## 후속 후보

### FX-GRAPHIFY · Graphify 코드 전용 그래프 효과 비교

연결 작업: ["F01","F02"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P32 · SkillOps 계약·관계·유지보수

연결 작업: ["F04","F05"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P31 · SkillOpt 제한 수정·독립 평가

연결 작업: ["F06","F07"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P29 · Harness² 후보 비교·조합

연결 작업: ["F08","F09"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

### P30 · Trace2Skill 실제 기록·재사용 스킬

연결 작업: ["F10","F11"] · 실행 미실행 · 판정 미판정 · 평가 종료 False · 처분 미판정

최근 보고: 없음 · 미실행

회차 없음 · 미실행

[현황](STATUS.md) · [작업 상태](TASKS.md)
