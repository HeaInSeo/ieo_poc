"""Reconstruct the 2026-12-29 planning snapshot. No assignment or judgment writes."""
import argparse
from collections import Counter
from functools import lru_cache
from hashlib import sha256
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
DOCS = HERE.parents[3]
BASE = "6e91c5fc25a7abc4f6997d5b080c95f6452e7ad8"
PLAN = "Console_Coordinator_Sprints_v0.json"
STATE = "progress/state.json"
P07 = "reports/tasks/04-07/p07/"
PINS = {
    PLAN: "ae5c1e7f230b0101ccfa759ccd1050868d218cced28653a7b84c48a51bfe4e85",
    STATE: "8d82e69edfe4a62a2cf8f37bbf5f46bf02046c7ace16f5bfa6e8afc3a83a4a1e",
    P07 + "REPORT.md": "3a2aa18a4a0a148601a9daf568bfee65847c86f6ce7c6af9b458948617540d68",
    P07 + "S0-RESULT.md": "e8997fe16b4d1515fb4259c7ad4ce3f0ea8030fcd3d47d6c09d4633e07114a73",
    P07 + "GITHUB-20261228.md": "313b362305038e56da781960cf09f190394b80a6940dbb863eef6bcd63138803",
}
SCOPES = {
    "04-08": "합성 HTTP·DB·로컬 보고 수신",
    "04-13": "세션 복원 절차·합성 입력 준비",
    "04-14": "합성 역할 경계·부모 복원·비용 합산",
    "05-04": "격리 이미지·고정 프로파일 재현",
    "08-08": "기존 관측 증거·비용 대조",
}


def check(ok, why):
    if not ok:
        raise ValueError(why)


def load():
    raw = {}
    for path, digest in PINS.items():
        data = subprocess.check_output(
            ["git", "show", BASE + ":docs/poc/" + path], cwd=DOCS)
        check(sha256(data).hexdigest() == digest, path)
        raw[path] = data
    tasks = [t for sp in json.loads(raw[PLAN])["sprints"] for t in sp["tasks"]]
    rows = [t for t in json.loads(raw[STATE])["tasks"] if t["track"] == "main"]
    graph = {t["task_id"]: t["prerequisites"] for t in tasks}
    ledger = {t["task_id"]: t for t in rows}
    check(len(graph) == len(rows) == len(tasks) == 73 and graph.keys() == ledger.keys(),
          "task mismatch")
    return graph, ledger


def report(graph, ledger):
    def accepted(k):
        row = ledger[k]
        return (row["status"] == "검수 완료" and row["verification_level"] == "verified"
                and bool(row["latest_report"]) and bool(row["evidence"]))

    def ready(edge):
        k = edge["task_id"]
        state = edge["required_state"]
        check(edge["plan_version"] == "v1.3.3" and state in ("accepted", "result_recorded"), k)
        if state == "result_recorded" and k == "04-15":
            # A report for the inventory. No change to a coordinator verdict.
            row = ledger[k]
            return (row["status"] == "조건 대기" and "INCONCLUSIVE" in row["result_state"]
                    and row["latest_report"] == "reports/tasks/04-15/p05-q/REPORT.md"
                    and bool(row["latest_report"]) and bool(row["evidence"]))
        return accepted(k)

    @lru_cache(None)
    def ancestors(k):
        parents = {e["task_id"] for e in graph[k]}
        return parents.union(*(ancestors(p) for p in parents))

    lines = ["# 73개 작업의 선행 조건 대조", "",
             f"기준 main `{BASE}`의 변경 전 스냅샷이다. [일정 결정](DECISION.md)을 함께 적용한다.",
             "선행은 기본적으로 검수 완료를 뜻한다. 09-03의 *는 결과 기록만 대조한다.",
             "04-15의 INCONCLUSIVE 보고는 종합용 기록이고 검수 완료에 포함되지 않는다.",
             "P07 경로는 선행 그래프상의 위치다. 격리 허용 열은 정식 배정이나 수용 권한을 주지 않는다.", "",
             "| 작업 | 기준 상태 | 선행 전체 | 미충족 직전 선행 | P07 경로 | 격리 허용 |",
             "|---|---|---|---|---|---|"]
    allowed = set()
    counts = Counter()
    for k, edges in sorted(graph.items()):
        missing = {e["task_id"] for e in edges if not ready(e)}
        direct = {e["task_id"] for e in edges}
        path = ("본인" if k == "04-07" else "직접" if "04-07" in direct else
                "간접" if "04-07" in ancestors(k) else "없음")
        counts[path] += 1
        scope = "—"
        if (k in SCOPES and missing == {"04-07"} and ledger[k]["status"] == "미착수"
                and ledger["04-07"]["status"] == "진행"):
            scope = SCOPES[k]
            allowed.add(k)
        deps = ", ".join(e["task_id"] + ("*" if e["required_state"] == "result_recorded" else "")
                         for e in edges) or "—"
        lines.append(f'| {k} {ledger[k]["title"]} | {ledger[k]["status"]} | {deps} | '
                     f'{" · ".join(sorted(missing)) or "—"} | {path} | {scope} |')
    check(allowed == set(SCOPES) and sum(map(accepted, graph)) == 36, "scope mismatch")
    lines += ["", f'검수 완료 36/73. P07 직접 선행 {counts["직접"]}건, 간접 선행 {counts["간접"]}건. '
              f'독립적인 준비 또는 격리 시험 {len(allowed)}건. 이 결정으로 해제한 정식 배정과 최종 검수는 각각 0건.']
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    output = report(*load())
    if args.check:
        check(output == (HERE / "DEPENDENCIES.md").read_text(encoding="utf-8"), "stale")
        print(output.splitlines()[-1])
    else:
        print(output, end="")
