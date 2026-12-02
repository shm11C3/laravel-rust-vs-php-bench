"""Measure Rust build times as the number of CRUD resources grows.

usage: python3 bench_rust.py <pristine-app-dir> <work-dir> <results.json> [--compare-per-file] [N ...]

Apps use one feature-test binary; --compare-per-file also measures one-file-per-resource tests at the largest N.

sccache is disabled and an isolated build-dir is used so the shared cache is untouched.
"""

import json
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))

REPS_FRESH = 3
REPS_INCR = 5
REPS_TEST = 3


def run(cmd, cwd, env, check=True):
    start = time.perf_counter()
    proc = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    if check and proc.returncode != 0:
        sys.stderr.write(proc.stdout[-4000:] + proc.stderr[-4000:])
        raise SystemExit(f"command failed: {' '.join(cmd)} in {cwd}")
    return elapsed, proc


class Editor:
    """Makes a real source change each time so rustc must recompile, not just re-check mtimes."""

    def __init__(self, path, pattern, template):
        self.path, self.pattern, self.template, self.k = path, pattern, template, 0

    def __call__(self):
        self.k += 1
        with open(self.path) as f:
            text = f.read()
        new, count = re.subn(self.pattern, self.template.format(k=self.k), text)
        assert count == 1, f"edit pattern not found in {self.path}"
        with open(self.path, "w") as f:
            f.write(new)


def series(label, reps, edit, cmd, cwd, env):
    run(cmd, cwd, env)  # prime: make sure this command's artifacts are up to date
    times = []
    for _ in range(reps):
        edit()
        t, _ = run(cmd, cwd, env)
        times.append(t)
    print(f"  {label}: median {statistics.median(times):.2f}s  {['%.2f' % t for t in times]}", flush=True)
    return times


def generate(pristine, out, n, per_file=False):
    args = [sys.executable, os.path.join(HERE, "gen_rust.py"), pristine, out, str(n)]
    if per_file:
        args.append("--per-file-tests")
    subprocess.run(args, check=True)


def measure(pristine, work, n, env, per_file=False):
    name = f"app-{n}" + ("-per-file" if per_file else "")
    app = os.path.join(work, name)
    generate(pristine, app, n, per_file)
    print(f"[{name}]", flush=True)

    handler = Editor(
        os.path.join(app, "src/http/handlers/welcome.rs"),
        r"laravelVersion => laravel::VERSION[^}]*",
        "laravelVersion => laravel::VERSION, bench => {k} ",
    )
    model = Editor(
        os.path.join(app, "src/models/user.rs"),
        r'password: "password\d*"',
        'password: "password{k}"',
    )
    result = {"n": n, "single_test_binary": not per_file}

    if not per_file:
        run(["cargo", "build"], app, env)
        fresh = []
        for _ in range(REPS_FRESH):
            run(["cargo", "clean", "-p", "example-app"], app, env)
            t, _ = run(["cargo", "build"], app, env)
            fresh.append(t)
        print(f"  app_fresh_build: median {statistics.median(fresh):.2f}s  {['%.2f' % t for t in fresh]}", flush=True)
        result["app_fresh_build"] = fresh
        result["incr_build_handler"] = series("incr_build_handler", REPS_INCR, handler, ["cargo", "build"], app, env)
        result["incr_build_model"] = series("incr_build_model", REPS_INCR, model, ["cargo", "build"], app, env)
        result["incr_check_handler"] = series("incr_check_handler", REPS_INCR, handler, ["cargo", "check"], app, env)

    result["incr_test_build_handler"] = series(
        "incr_test_build_handler", REPS_TEST, handler, ["cargo", "test", "--no-run"], app, env
    )

    test_runs = []
    for _ in range(2):
        t, proc = run(["cargo", "test"], app, env)
        test_runs.append(t)
    passed = sum(int(m) for m in re.findall(r"(\d+) passed", proc.stdout))
    print(f"  test_run: {['%.2f' % t for t in test_runs]} ({passed} tests)", flush=True)
    result["test_run"] = test_runs
    result["tests_passed"] = passed

    if not per_file:
        binary = os.path.join(app, "target/debug/example-app")
        result["binary_bytes"] = os.path.getsize(binary)
        route_list = []
        for _ in range(3):
            t, proc = run([binary, "route:list"], app, env)
            route_list.append(t)
        result["route_list"] = route_list
        print(f"  route_list: {['%.3f' % t for t in route_list]}", flush=True)

    return result


def cold(pristine, work, n, env):
    app = os.path.join(work, f"cold-{n}")
    generate(pristine, app, n)
    shutil.rmtree(env["CARGO_BUILD_BUILD_DIR"], ignore_errors=True)
    t, _ = run(["cargo", "build"], app, env)
    print(f"[cold-{n}] full cold build (all dependencies): {t:.1f}s", flush=True)
    return t


def main():
    pristine, work, out = sys.argv[1], sys.argv[2], sys.argv[3]
    compare_per_file = "--compare-per-file" in sys.argv
    sizes = [int(n) for n in sys.argv[4:] if n.isdigit()] or [0, 10, 25, 50, 100]
    os.makedirs(work, exist_ok=True)

    env = dict(os.environ)
    env["RUSTC_WRAPPER"] = ""
    env["CARGO_BUILD_BUILD_DIR"] = os.path.join(work, "build-dir")
    env["CARGO_TERM_COLOR"] = "never"

    rustc = subprocess.run(["rustc", "--version"], capture_output=True, text=True).stdout.strip()
    cpu = subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True).stdout.strip()
    results = {
        "machine": {"cpu": cpu, "cores": os.cpu_count(), "os": platform.platform(), "rustc": rustc},
        "cold_build": {},
        "runs": [],
    }

    def save():
        with open(out, "w") as f:
            json.dump(results, f, indent=2)

    results["cold_build"][str(sizes[-1])] = cold(pristine, work, sizes[-1], env)
    results["cold_build"]["0"] = cold(pristine, work, 0, env)
    save()

    for n in sizes:
        results["runs"].append(measure(pristine, work, n, env))
        save()
    if compare_per_file:
        results["runs"].append(measure(pristine, work, sizes[-1], env, per_file=True))
        save()
    print("done", flush=True)


if __name__ == "__main__":
    main()
