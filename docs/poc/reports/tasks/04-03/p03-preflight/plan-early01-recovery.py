#!/usr/bin/env python3
"""Produce a read-only recovery plan from the original receipt and GitHub GET responses."""
import argparse
import json
from pathlib import Path

REPO = "HeaInSeo/ieo_poc_test"
BRANCH = "poc/early-01-poc01-result"
SHA = "5dfd988447e8e02081575bc0e9eea753bcc3024e"
BASE = "2ab9d8760012516f37674a9446ca2fb2699973c0"
ORIGINAL = "early01-poc01-publication-1"
CANDIDATE = {
    "repo_id": REPO, "sprint_id": "POC-01", "task_id": "00-01",
    "head_sha": SHA, "pull_request": 0,
    "assignment_id": "EARLY01-POC01-A", "generation": 0,
}


def plan(receipt, observation):
    expected_intent = {
        "candidate": CANDIDATE, "repository": REPO, "branch": BRANCH, "merge": False,
    }
    if (receipt["request_id"] != ORIGINAL or receipt["request"] != expected_intent
            or receipt["result"]["outcome"] != "unknown"):
        raise ValueError("original unknown receipt does not match the approved candidate")

    result = {
        "original_request_id": ORIGINAL, "original_outcome": "unknown",
        "recovery_request_id": "early01-poc01-publication-recovery-1",
        "assignment_id": CANDIDATE["assignment_id"], "generation": 0,
        "repository": REPO, "branch": BRANCH, "head_sha": SHA, "base_sha": BASE,
        "outcome": "hold", "operations": [],
    }
    main, ref, pulls = (observation[k] for k in ("main", "ref", "pulls"))
    if main["status"] != 200 or main["body"]["object"]["sha"] != BASE:
        return {**result, "reason": "approved main base unavailable or changed"}
    if pulls["status"] != 200 or not isinstance(pulls["body"], list):
        return {**result, "reason": "pull request lookup incomplete"}

    if ref["status"] == 200:
        if (ref["body"]["ref"] != f"refs/heads/{BRANCH}"
                or ref["body"]["object"]["sha"] != SHA):
            return {**result, "reason": "result ref points elsewhere"}
    elif ref["status"] != 404:
        return {**result, "reason": "result ref lookup incomplete"}

    if pulls["body"]:
        if ref["status"] != 200 or len(pulls["body"]) != 1:
            return {**result, "reason": "ambiguous pull request or ref evidence"}
        pr = pulls["body"][0]
        if (type(pr.get("number")) is int and pr["number"] > 1 and pr["state"] == "open"
                and pr["user"]["id"] == 362672181
                and pr["head"]["repo"]["full_name"] == REPO
                and pr["head"]["ref"] == BRANCH and pr["head"]["sha"] == SHA
                and pr["base"]["repo"]["full_name"] == REPO
                and pr["base"]["ref"] == "main" and pr["base"]["sha"] == BASE):
            return {**result, "outcome": "reuse", "pull_request": pr["number"]}
        return {**result, "reason": "existing pull request does not match"}

    if ref["status"] == 404:
        result["operations"].append("create_ref_with_empty_lease")
    result["operations"].append("create_pull_request_once")
    return {**result, "outcome": "approval_required"}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("receipt", type=Path)
    parser.add_argument("observation", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(plan(json.loads(args.receipt.read_text()),
                              json.loads(args.observation.read_text())), indent=2))
    except (ValueError, KeyError, TypeError, OSError) as error:
        parser.exit(2, f"recovery plan withheld: {error}\n")
