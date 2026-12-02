"""Measure the complex workload (domain logic, policy, event, mail, job, API client, 20 unit tests
per resource) in Rust and PHP.

usage: python3 bench_complex.py <pristine-app-dir> <work-dir> <results.json> [N ...]
"""

import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import time

from bench_devloop import RUST_PORT, php, wait_until_up
from bench_rust import REPS_FRESH, REPS_INCR, REPS_TEST, Editor, run, series

HERE = os.path.dirname(os.path.abspath(__file__))
BENCH_MARKER = "\npub fn bench_marker() -> u32 {\n    0\n}\n"


def passed(output):
    return sum(int(m) for m in re.findall(r"(\d+) passed", output))


def rust(pristine, work, n, env):
    app = os.path.join(work, f"complex-{n}")
    subprocess.run(
        [sys.executable, os.path.join(HERE, "gen_rust.py"), pristine, app, str(n), "--complex"], check=True
    )
    domain_file = os.path.join(app, "src/support/posts.rs")
    with open(domain_file, "a") as f:
        f.write(BENCH_MARKER)
    print(f"[rust complex {n}]", flush=True)

    domain = Editor(domain_file, r"pub fn bench_marker\(\) -> u32 \{\n    \d+\n\}", "pub fn bench_marker() -> u32 {{\n    {k}\n}}")
    handler = Editor(
        os.path.join(app, "src/http/handlers/welcome.rs"),
        r"laravelVersion => laravel::VERSION[^}]*",
        "laravelVersion => laravel::VERSION, bench => {k} ",
    )
    result = {"n": n}

    run(["cargo", "build"], app, env)
    fresh = []
    for _ in range(REPS_FRESH):
        run(["cargo", "clean", "-p", "example-app"], app, env)
        t, _ = run(["cargo", "build"], app, env)
        fresh.append(t)
    print(f"  fresh_build: median {statistics.median(fresh):.2f}s  {['%.2f' % t for t in fresh]}", flush=True)
    result["fresh_build"] = fresh
    result["incr_build_domain"] = series("incr_build_domain", REPS_INCR, domain, ["cargo", "build"], app, env)
    result["incr_build_handler"] = series("incr_build_handler", REPS_INCR, handler, ["cargo", "build"], app, env)
    result["incr_check_domain"] = series("incr_check_domain", REPS_INCR, domain, ["cargo", "check"], app, env)
    result["incr_unit_test_build"] = series(
        "incr_unit_test_build", REPS_TEST, domain, ["cargo", "test", "--lib", "--no-run"], app, env
    )
    result["incr_feature_test_build"] = series(
        "incr_feature_test_build", REPS_TEST, domain, ["cargo", "test", "--test", "resources", "--no-run"], app, env
    )

    for suite, command in [("unit", ["cargo", "test", "--lib"]), ("feature", ["cargo", "test", "--test", "resources"])]:
        run(command, app, env)
        times, output = [], ""
        for _ in range(2):
            t, proc = run(command, app, env)
            times.append(t)
            output = proc.stdout
        result[f"{suite}_test_run"] = times
        result[f"{suite}_tests_passed"] = passed(output)
        print(f"  {suite}_test_run: {['%.2f' % t for t in times]} ({passed(output)} tests)", flush=True)

    binary = os.path.join(app, "target/debug/example-app")
    run([binary, "migrate:fresh"], app, env)
    totals = []
    for _ in range(3):
        domain()
        start = time.perf_counter()
        run(["cargo", "build"], app, env)
        server = subprocess.Popen([binary], cwd=app, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            wait_until_up(f"http://127.0.0.1:{RUST_PORT}/")
        finally:
            server.terminate()
            server.wait()
        totals.append(time.perf_counter() - start)
    result["edit_to_response"] = totals
    result["binary_bytes"] = os.path.getsize(binary)
    print(f"  edit_to_response: median {statistics.median(totals):.2f}s", flush=True)
    return result


def main():
    pristine, work, out = sys.argv[1], sys.argv[2], sys.argv[3]
    sizes = [int(n) for n in sys.argv[4:]] or [25, 50, 100]
    os.makedirs(work, exist_ok=True)

    env = dict(os.environ)
    env["RUSTC_WRAPPER"] = ""
    env["CARGO_BUILD_BUILD_DIR"] = os.path.join(work, "build-dir")
    env["CARGO_TERM_COLOR"] = "never"
    env["SERVER_PORT"] = str(RUST_PORT)

    results = {"rust": [], "php": []}
    for n in sizes:
        results["rust"].append(rust(pristine, work, n, env))
        shutil.rmtree(os.path.join(work, f"complex-{n}"))
        print(f"  free disk: {shutil.disk_usage(work).free / 1e9:.1f} GB", flush=True)
        with open(out, "w") as f:
            json.dump(results, f, indent=2)
    for n in sizes:
        results["php"].append(php(n, complex_=True))
        with open(out, "w") as f:
            json.dump(results, f, indent=2)
    print("done", flush=True)


if __name__ == "__main__":
    main()
