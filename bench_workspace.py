"""Measure how splitting N resources across K workspace crates changes Rust build times.

Edits: `leaf` changes a handler in the first domain crate, `core` changes the `User` factory
(every domain crate depends on it), and `app` changes the welcome handler in the application crate.

usage: python3 bench_workspace.py <pristine-app-dir> <work-dir> <results.json> <N> [K ...]
"""

import json
import os
import statistics
import subprocess
import sys

from bench_rust import REPS_FRESH, REPS_INCR, REPS_TEST, Editor, run, series

HERE = os.path.dirname(os.path.abspath(__file__))


def measure(pristine, work, n, k, env):
    app = os.path.join(work, f"ws-{n}-{k}")
    subprocess.run([sys.executable, os.path.join(HERE, "gen_workspace.py"), pristine, app, str(n), str(k)], check=True)
    print(f"[{n} resources / {k} crates]", flush=True)

    if k == 1:
        leaf_file = os.path.join(app, "src/http/handlers/posts.rs")
        user_file = os.path.join(app, "src/models/user.rs")
    else:
        leaf_file = os.path.join(app, "crates/domain-01/src/handlers/posts.rs")
        user_file = os.path.join(app, "crates/app-core/src/user.rs")
    leaf = Editor(leaf_file, r"pub fn bench_marker\(\) -> u32 \{\n    \d+\n\}", "pub fn bench_marker() -> u32 {{\n    {k}\n}}")
    core = Editor(user_file, r'password: "password\d*"', 'password: "password{k}"')
    app_edit = Editor(
        os.path.join(app, "src/http/handlers/welcome.rs"),
        r"laravelVersion => laravel::VERSION[^}]*",
        "laravelVersion => laravel::VERSION, bench => {k} ",
    )

    result = {"n": n, "crates": k}
    run(["cargo", "build"], app, env)
    fresh = []
    for _ in range(REPS_FRESH):
        run(["cargo", "clean", "--workspace"], app, env)
        t, _ = run(["cargo", "build"], app, env)
        fresh.append(t)
    print(f"  fresh_build: median {statistics.median(fresh):.2f}s  {['%.2f' % t for t in fresh]}", flush=True)
    result["fresh_build"] = fresh

    result["incr_build_leaf"] = series("incr_build_leaf", REPS_INCR, leaf, ["cargo", "build"], app, env)
    result["incr_build_core"] = series("incr_build_core", REPS_INCR, core, ["cargo", "build"], app, env)
    result["incr_build_app"] = series("incr_build_app", REPS_INCR, app_edit, ["cargo", "build"], app, env)
    result["incr_check_leaf"] = series("incr_check_leaf", REPS_INCR, leaf, ["cargo", "check", "--workspace"], app, env)
    result["incr_check_core"] = series("incr_check_core", REPS_INCR, core, ["cargo", "check", "--workspace"], app, env)
    result["incr_test_build_leaf"] = series(
        "incr_test_build_leaf", REPS_TEST, leaf, ["cargo", "test", "--workspace", "--no-run"], app, env
    )

    run(["cargo", "test", "--workspace"], app, env)
    t, _ = run(["cargo", "test", "--workspace"], app, env)
    result["test_run"] = t
    print(f"  test_run: {t:.2f}s", flush=True)
    return result


def main():
    pristine, work, out, n = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
    crate_counts = [int(k) for k in sys.argv[5:]] or [1, 2, 5, 10, 20]
    os.makedirs(work, exist_ok=True)

    env = dict(os.environ)
    env["RUSTC_WRAPPER"] = ""
    env["CARGO_BUILD_BUILD_DIR"] = os.path.join(work, "build-dir")
    env["CARGO_TERM_COLOR"] = "never"

    results = []
    for k in crate_counts:
        results.append(measure(pristine, work, n, k, env))
        with open(out, "w") as f:
            json.dump(results, f, indent=2)
    print("done", flush=True)


if __name__ == "__main__":
    main()
