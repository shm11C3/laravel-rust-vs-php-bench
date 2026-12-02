"""Collect job and step durations of bench-ci runs from the GitHub API.

usage: python3 ci_timings.py <results.json> <label>=<run-id> [<label>=<run-id> ...]
"""

import json
import subprocess
import sys
from datetime import datetime


def seconds(start, end):
    if not start or not end:
        return None
    parse = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00"))
    return (parse(end) - parse(start)).total_seconds()


def jobs(run_id):
    out = subprocess.run(
        ["gh", "api", f"repos/{{owner}}/{{repo}}/actions/runs/{run_id}/jobs", "--paginate"],
        capture_output=True, text=True, check=True,
    ).stdout
    result = {}
    for job in json.loads(out)["jobs"]:
        result[job["name"]] = {
            "conclusion": job["conclusion"],
            "seconds": seconds(job["started_at"], job["completed_at"]),
            "steps": {
                step["name"]: seconds(step["started_at"], step["completed_at"])
                for step in job["steps"]
                if step["conclusion"] == "success"
            },
        }
    return result


def main():
    out = sys.argv[1]
    try:
        results = json.load(open(out))
    except FileNotFoundError:
        results = {}
    for arg in sys.argv[2:]:
        label, run_id = arg.split("=", 1)
        results[label] = {"run_id": int(run_id), "jobs": jobs(run_id)}
        for name, job in sorted(results[label]["jobs"].items()):
            print(f"{label} {name}: {job['seconds']}s ({job['conclusion']})")
    with open(out, "w") as f:
        json.dump(results, f, indent=2)


if __name__ == "__main__":
    main()
