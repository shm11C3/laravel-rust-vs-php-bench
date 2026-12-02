"""Measure the Taskboard app (apps/taskboard) in Rust and PHP.

Rust runs on a copy of apps/taskboard/rust with sccache off and its own build dir. PHP runs on a
copy inside the bench-php-app volume, served by `php artisan serve` with opcache revalidating on
every request, like bench_devloop.py.

`rust-split` measures apps/taskboard/rust-split, the same app split into a workspace of 10 crates.
It edits the same three files as `rust`: the domain and model files live in the core crate there and
the handler in a leaf crate.

`rust-trimmed` measures apps/taskboard/rust-trimmed, the single-crate app with its four belongs_to_many
relations replaced by queries through the pivot tables.

usage: python3 bench_taskboard.py <work-dir> <results.json> [rust|rust-trimmed|rust-split|php ...]
"""

import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import time

from bench_devloop import CONTAINER, PHP_PORT, RUST_PORT, get, in_container, timed_in_container, wait_until_up
from bench_rust import REPS_FRESH, REPS_INCR, REPS_TEST, Editor, run, series

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, "apps", "taskboard")
MARKER = "\n#[allow(dead_code)]\npub fn bench_marker() -> u32 {\n    0\n}\n"
MARKER_PATTERN = r"pub fn bench_marker\(\) -> u32 \{\n    \d+\n\}"
MARKER_TEMPLATE = "pub fn bench_marker() -> u32 {{\n    {k}\n}}"


def passed(output):
    return sum(int(m) for m in re.findall(r"(\d+) passed", output))


def marked(app, rel):
    path = os.path.join(app, rel)
    with open(path, "a") as f:
        f.write(MARKER)
    return Editor(path, MARKER_PATTERN, MARKER_TEMPLATE)


SPLIT_CRATES = ["core", "http", "domain", "account", "projects", "organizations", "tasks", "api", "listeners"]
VARIANTS = {
    "rust": {
        "dir": "rust",
        "packages": ["taskboard"],
        "binary": "taskboard",
        "domain": "src/support/recurrence.rs",
        "handler": "src/http/handlers/dashboard.rs",
        "model": "src/models/task.rs",
        "unit": ["cargo", "test", "--lib"],
        "clippy": ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
    },
    "rust-trimmed": {
        "dir": "rust-trimmed",
        "packages": ["taskboard-trimmed"],
        "binary": "taskboard-trimmed",
        "domain": "src/support/recurrence.rs",
        "handler": "src/http/handlers/dashboard.rs",
        "model": "src/models/task.rs",
        "unit": ["cargo", "test", "--lib"],
        "clippy": ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
    },
    "rust-split": {
        "dir": "rust-split",
        "packages": ["taskboard-split"] + [f"taskboard-{c}" for c in SPLIT_CRATES],
        "binary": "taskboard-split",
        "domain": "crates/core/src/support/recurrence.rs",
        "handler": "crates/account/src/handlers/dashboard.rs",
        "model": "crates/core/src/models/task.rs",
        "unit": ["cargo", "test", "-p", "taskboard-core", "--lib"],
        "clippy": ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"],
    },
}


def clean_args(packages, release=False):
    args = ["cargo", "clean"] + (["--release"] if release else [])
    for package in packages:
        args += ["-p", package]
    return args


def median(xs):
    return statistics.median(xs)


def rust(work, env, variant="rust"):
    v = VARIANTS[variant]
    app = os.path.join(work, v["dir"])
    if os.path.exists(app):
        shutil.rmtree(app)
    # Symlinks are copied as their targets, so rust-split's link to the shared pages still resolves...
    shutil.copytree(
        os.path.join(APP, v["dir"]), app, ignore=shutil.ignore_patterns("target", "node_modules", ".DS_Store")
    )
    domain = marked(app, v["domain"])
    handler = marked(app, v["handler"])
    model = marked(app, v["model"])
    result = {}
    print(f"[{variant} taskboard]", flush=True)

    t, _ = run(["cargo", "build"], app, env)
    result["cold_build"] = t
    print(f"  cold_build (with dependencies): {t:.2f}s", flush=True)

    fresh = []
    for _ in range(REPS_FRESH):
        run(clean_args(v["packages"]), app, env)
        t, _ = run(["cargo", "build"], app, env)
        fresh.append(t)
    result["fresh_build"] = fresh
    print(f"  fresh_build: median {median(fresh):.2f}s  {['%.2f' % t for t in fresh]}", flush=True)

    result["incr_build_domain"] = series("incr_build_domain", REPS_INCR, domain, ["cargo", "build"], app, env)
    result["incr_build_handler"] = series("incr_build_handler", REPS_INCR, handler, ["cargo", "build"], app, env)
    result["incr_build_model"] = series("incr_build_model", REPS_INCR, model, ["cargo", "build"], app, env)
    result["incr_check"] = series("incr_check", REPS_INCR, domain, ["cargo", "check"], app, env)
    result["incr_clippy"] = series(
        "incr_clippy", REPS_TEST, domain, v["clippy"], app, env
    )
    result["incr_unit_test_build"] = series(
        "incr_unit_test_build", REPS_TEST, domain, v["unit"] + ["--no-run"], app, env
    )
    result["incr_feature_test_build"] = series(
        "incr_feature_test_build", REPS_TEST, domain, ["cargo", "test", "--test", "feature", "--no-run"], app, env
    )

    for suite, command in [("unit", v["unit"]), ("feature", ["cargo", "test", "--test", "feature"])]:
        run(command, app, env)
        times, output = [], ""
        for _ in range(2):
            t, proc = run(command, app, env)
            times.append(t)
            output = proc.stdout
        result[f"{suite}_test_run"] = times
        result[f"{suite}_tests_passed"] = passed(output)
        print(f"  {suite}_test_run: {['%.2f' % t for t in times]} ({passed(output)} tests)", flush=True)

    binary = os.path.join(app, "target/debug", v["binary"])
    run([binary, "migrate:fresh"], app, env)
    totals = []
    for _ in range(3):
        handler()
        start = time.perf_counter()
        run(["cargo", "build"], app, env)
        server = subprocess.Popen([binary], cwd=app, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            wait_until_up(f"http://127.0.0.1:{RUST_PORT}/login")
        finally:
            server.terminate()
            server.wait()
        totals.append(time.perf_counter() - start)
    result["edit_to_response"] = totals
    result["binary_bytes"] = os.path.getsize(binary)
    print(f"  edit_to_response: median {median(totals):.2f}s", flush=True)

    release = []
    run(["cargo", "build", "--release"], app, env)
    for _ in range(2):
        run(clean_args(v["packages"], release=True), app, env)
        t, _ = run(["cargo", "build", "--release"], app, env)
        release.append(t)
    result["release_fresh_build"] = release
    print(f"  release_fresh_build: {['%.2f' % t for t in release]}", flush=True)

    run(clean_args(v["packages"]), app, env)
    run(["cargo", "build", "--timings"], app, env)
    result["fresh_build_units"] = timing_units(app, v["packages"])

    shutil.rmtree(app)
    return result


def timing_units(app, packages):
    """Start and duration of each workspace crate's lib/bin unit from the last `cargo build --timings`."""
    with open(os.path.join(app, "target/cargo-timings/cargo-timing.html")) as f:
        html = f.read()
    units = json.loads(re.search(r"const UNIT_DATA = (\[.*?\]);", html, re.S).group(1))
    rows = [
        {"name": u["name"], "target": u["target"].strip(), "start": round(u["start"], 2), "duration": round(u["duration"], 2)}
        for u in units
        if u["name"] in packages and "build-script" not in u["target"]
    ]
    for row in sorted(rows, key=lambda r: r["start"]):
        print(f"    {row['name']}{row['target'] and ' ' + row['target']}: start {row['start']:.1f}s, {row['duration']:.1f}s", flush=True)
    return rows


def php():
    stamp = int(time.time())
    root = f"/app/tb-{stamp}"
    subprocess.run(["docker", "rm", "-f", CONTAINER], capture_output=True)
    subprocess.run(
        [
            "docker", "run", "-d", "--name", CONTAINER,
            "--add-host=host.docker.internal:host-gateway",
            "-p", f"{PHP_PORT}:8000",
            "-e", f"APP={root}/php",
            "-v", "bench-php-app:/app",
            "-v", f"{APP}:/src:ro",
            "bench-php", "sh", "-c",
            "echo opcache.revalidate_freq=0 > /usr/local/etc/php/conf.d/zz-dev.ini"
            f" && mkdir -p {root}/rust/resources && cp -a /src/php {root}/php"
            f" && cp -a /src/rust/resources/js {root}/rust/resources/js && cd {root}/php"
            " && rm -f storage/framework/views/*.php bootstrap/cache/*.php"
            " && sed -i \"s/\\.\\.\\.parent::share(\\$request),/...parent::share(\\$request),\\n            'bench' => 0,/\""
            " app/Http/Middleware/HandleInertiaRequests.php"
            " && php artisan migrate:fresh --force > /dev/null"
            " && exec php artisan serve --host=0.0.0.0 --port=8000",
        ],
        check=True,
        capture_output=True,
    )
    url = f"http://127.0.0.1:{PHP_PORT}/login"
    result = {}
    print("[php taskboard]", flush=True)
    try:
        wait_until_up(url, deadline=180)
        get(url)
        result["request"] = [get(url)[0] for _ in range(10)]

        after_edit = []
        for k in range(1, 6):
            in_container(f"sed -i \"s/'bench' => [0-9]*/'bench' => {k}/\" $APP/app/Http/Middleware/HandleInertiaRequests.php")
            t, body = get(url)
            assert re.search(rf"&quot;bench&quot;:{k}\b|\"bench\":{k}\b", body), "edit not visible in response"
            after_edit.append(t)
        result["edit_to_response"] = after_edit
        print(f"  GET /login median {median(result['request']) * 1000:.1f}ms, edit->GET median {median(after_edit) * 1000:.1f}ms", flush=True)

        result["route_list"] = [timed_in_container("php artisan route:list") for _ in range(3)]
        print(f"  route:list median {median(result['route_list']):.2f}s", flush=True)

        for suite in ["Unit", "Feature"]:
            times = [timed_in_container(f"php artisan test --testsuite={suite}") for _ in range(2)]
            count = passed(in_container("tail -3 /tmp/out"))
            result[f"{suite.lower()}_test_run"] = times
            result[f"{suite.lower()}_tests_passed"] = count
            print(f"  {suite.lower()}_test_run: {['%.2f' % t for t in times]} ({count} tests)", flush=True)

        in_container("cd $APP && vendor/bin/phpstan clear-result-cache > /dev/null")
        result["phpstan_cold"] = timed_in_container("vendor/bin/phpstan analyse --no-progress --memory-limit=2G")
        incr = []
        for k in range(1, 4):
            in_container(f"echo '// bench {k}' >> $APP/app/Support/WipLimit.php")
            incr.append(timed_in_container("vendor/bin/phpstan analyse --no-progress --memory-limit=2G"))
        result["phpstan_incr"] = incr
        print(f"  phpstan cold {result['phpstan_cold']:.2f}s, after edit {['%.2f' % t for t in incr]}", flush=True)

        in_container("cd $APP && git checkout -- app/Support/WipLimit.php 2>/dev/null; sed -i '/^\\/\\/ bench [0-9]*$/d' app/Support/WipLimit.php")
        result["pint"] = [timed_in_container("vendor/bin/pint --test") for _ in range(3)]
        print(f"  pint --test {['%.2f' % t for t in result['pint']]}", flush=True)
    finally:
        subprocess.run(["docker", "rm", "-f", CONTAINER], capture_output=True)
        subprocess.run(
            ["docker", "run", "--rm", "-v", "bench-php-app:/app", "bench-php", "rm", "-rf", root], capture_output=True
        )
    return result


def main():
    work, out = sys.argv[1], sys.argv[2]
    targets = sys.argv[3:] or ["rust", "php"]
    os.makedirs(work, exist_ok=True)

    env = dict(os.environ)
    env["RUSTC_WRAPPER"] = ""
    env["CARGO_BUILD_BUILD_DIR"] = os.path.join(work, "build-dir")
    env["CARGO_TERM_COLOR"] = "never"
    env["SERVER_PORT"] = str(RUST_PORT)

    results = json.load(open(out)) if os.path.exists(out) else {}
    for target in targets:
        results[target] = php() if target == "php" else rust(work, env, target)
        with open(out, "w") as f:
            json.dump(results, f, indent=2)
    shutil.rmtree(os.path.join(work, "build-dir"), ignore_errors=True)
    print("done", flush=True)


if __name__ == "__main__":
    main()
