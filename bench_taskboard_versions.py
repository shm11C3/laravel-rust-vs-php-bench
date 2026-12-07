"""Measure the Taskboard Rust app (apps/taskboard/rust) against several laravel-rust versions.

Each version gets its own copy of the app. The app code is not changed: only the laravel-rust
crates in Cargo.lock are moved to that version (`cargo update --precise`). The version already in
Cargo.lock is measured as it is.

The commands, repetitions and edits are those of bench_taskboard.py's `rust` target, without the
steps that need Postgres (running the feature tests, edit -> first response).

usage: python3 bench_taskboard_versions.py <work-dir> <results.json> <version> [<version> ...]
                                           [--no-release=<version> ...]

--no-release=<version> skips the release builds for that version.
Set RUSTUP_TOOLCHAIN to pin the compiler (the published results use 1.99.1).
"""

import json
import os
import re
import shutil
import statistics
import sys

from bench_rust import REPS_FRESH, REPS_INCR, REPS_TEST, run, series
from bench_taskboard import APP, VARIANTS, clean_args, marked, passed

V = VARIANTS["rust"]


def locked_versions(app):
    with open(os.path.join(app, "Cargo.lock")) as f:
        lock = f.read()
    return dict(re.findall(r'name = "(laravel-rust[^"]*)"\nversion = "([^"]+)"', lock))


def prepare(work, version, env):
    app = os.path.join(work, f"v{version}")
    if os.path.exists(app):
        shutil.rmtree(app)
    shutil.copytree(
        os.path.join(APP, V["dir"]), app, ignore=shutil.ignore_patterns("target", "node_modules", ".DS_Store")
    )
    if locked_versions(app)["laravel-rust"] != version:
        run(["cargo", "update", "-p", "laravel-rust", "--precise", version], app, env)
    left = {name: v for name, v in locked_versions(app).items() if v != version}
    if left:
        raise SystemExit(f"not at {version} after cargo update: {left}")
    return app


def measure(app, env, release):
    domain = marked(app, V["domain"])
    handler = marked(app, V["handler"])
    model = marked(app, V["model"])
    result = {}

    t, _ = run(["cargo", "build"], app, env)
    result["cold_build"] = t
    print(f"  cold_build (with dependencies): {t:.2f}s", flush=True)

    fresh = []
    for _ in range(REPS_FRESH):
        run(clean_args(V["packages"]), app, env)
        t, _ = run(["cargo", "build"], app, env)
        fresh.append(t)
    result["fresh_build"] = fresh
    print(f"  fresh_build: median {statistics.median(fresh):.2f}s  {['%.2f' % t for t in fresh]}", flush=True)

    result["incr_build_domain"] = series("incr_build_domain", REPS_INCR, domain, ["cargo", "build"], app, env)
    result["incr_build_handler"] = series("incr_build_handler", REPS_INCR, handler, ["cargo", "build"], app, env)
    result["incr_build_model"] = series("incr_build_model", REPS_INCR, model, ["cargo", "build"], app, env)
    result["incr_check"] = series("incr_check", REPS_INCR, domain, ["cargo", "check"], app, env)
    result["incr_clippy"] = series("incr_clippy", REPS_TEST, domain, V["clippy"], app, env)
    result["incr_unit_test_build"] = series(
        "incr_unit_test_build", REPS_TEST, domain, V["unit"] + ["--no-run"], app, env
    )
    result["incr_feature_test_build"] = series(
        "incr_feature_test_build", REPS_TEST, domain, ["cargo", "test", "--test", "feature", "--no-run"], app, env
    )

    run(V["unit"], app, env)
    times, output = [], ""
    for _ in range(2):
        t, proc = run(V["unit"], app, env)
        times.append(t)
        output = proc.stdout
    result["unit_test_run"] = times
    result["unit_tests_passed"] = passed(output)
    print(f"  unit_test_run: {['%.2f' % t for t in times]} ({passed(output)} tests)", flush=True)

    if release:
        times = []
        run(["cargo", "build", "--release"], app, env)
        for _ in range(2):
            run(clean_args(V["packages"], release=True), app, env)
            t, _ = run(["cargo", "build", "--release"], app, env)
            times.append(t)
        result["release_fresh_build"] = times
        print(f"  release_fresh_build: {['%.2f' % t for t in times]}", flush=True)
    return result


def main():
    work, out = sys.argv[1], sys.argv[2]
    no_release = {a.split("=", 1)[1] for a in sys.argv[3:] if a.startswith("--no-release=")}
    versions = [a for a in sys.argv[3:] if not a.startswith("--")]
    os.makedirs(work, exist_ok=True)

    results = json.load(open(out)) if os.path.exists(out) else {}
    for version in versions:
        build_dir = os.path.join(work, f"build-dir-{version}")
        shutil.rmtree(build_dir, ignore_errors=True)
        env = dict(os.environ)
        env["RUSTC_WRAPPER"] = ""
        env["CARGO_BUILD_BUILD_DIR"] = build_dir
        env["CARGO_TERM_COLOR"] = "never"

        app = prepare(work, version, env)
        _, proc = run(["rustc", "--version"], app, env)
        rustc = proc.stdout.strip()
        print(f"[taskboard, laravel-rust {version}, {rustc}]", flush=True)
        results[version] = measure(app, env, version not in no_release)
        results[version]["rustc"] = rustc
        with open(out, "w") as f:
            json.dump(results, f, indent=2)
        shutil.rmtree(app)
        shutil.rmtree(build_dir, ignore_errors=True)
    print("done", flush=True)


if __name__ == "__main__":
    main()
