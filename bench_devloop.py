"""Measure the edit -> response loop for PHP (Docker) and server startup / request latency for Rust.

usage: python3 bench_devloop.py <rust-work-dir> <results.json> [N ...]

Run after bench_rust.py so <rust-work-dir>/app-N already holds built binaries.
"""

import json
import os
import re
import statistics
import subprocess
import sys
import time
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
RUST_PORT = 8200
PHP_PORT = 8100
CONTAINER = "bench-php-run"


def get(url):
    start = time.perf_counter()
    with urllib.request.urlopen(url, timeout=30) as response:
        body = response.read().decode()
    return time.perf_counter() - start, body


def wait_until_up(url, deadline=60):
    start = time.perf_counter()
    while time.perf_counter() - start < deadline:
        try:
            get(url)
            return time.perf_counter() - start
        except OSError:
            time.sleep(0.005)
    raise SystemExit(f"{url} never came up")


def rust(work, n):
    app = os.path.join(work, f"app-{n}")
    binary = os.path.join(app, "target/debug/example-app")
    env = dict(os.environ, SERVER_PORT=str(RUST_PORT))
    subprocess.run([binary, "migrate:fresh"], cwd=app, env=env, check=True, capture_output=True)

    startups, requests = [], []
    for _ in range(5):
        server = subprocess.Popen([binary], cwd=app, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            startups.append(wait_until_up(f"http://127.0.0.1:{RUST_PORT}/"))
            for _ in range(10):
                requests.append(get(f"http://127.0.0.1:{RUST_PORT}/")[0])
        finally:
            server.terminate()
            server.wait()

    print(f"[rust {n}] startup median {statistics.median(startups):.3f}s, GET / median {statistics.median(requests) * 1000:.1f}ms", flush=True)
    return {"n": n, "startup": startups, "request": requests}


def in_container(script):
    proc = subprocess.run(["docker", "exec", CONTAINER, "sh", "-c", script], capture_output=True, text=True, check=True)
    return proc.stdout


def timed_in_container(command):
    out = in_container(f"cd $APP && s=$(date +%s%N) && {command} > /tmp/out 2>&1; e=$(date +%s%N); echo $(( (e - s) / 1000000 ))")
    return int(out.strip().splitlines()[-1]) / 1000


def php(n, complex_=False):
    overlay = os.path.join(HERE, "out", f"php-overlay-{n}" + ("-complex" if complex_ else ""))
    args = [sys.executable, os.path.join(HERE, "gen_php.py"), overlay, str(n)]
    subprocess.run(args + (["--complex"] if complex_ else []), check=True)
    app = f"/app/run-{n}-{int(time.time())}"
    subprocess.run(["docker", "rm", "-f", CONTAINER], capture_output=True)
    subprocess.run(
        [
            "docker", "run", "-d", "--name", CONTAINER,
            "-p", f"{PHP_PORT}:8000",
            "-e", f"APP={app}",
            "-v", "bench-php-app:/app",
            "-v", f"{overlay}:/overlay:ro",
            "bench-php", "sh", "-c",
            f"echo opcache.revalidate_freq=0 > /usr/local/etc/php/conf.d/zz-dev.ini"
            f" && cp -a /app/base {app} && cp -a /overlay/. {app}/ && cd {app}"
            f" && exec php artisan serve --host=0.0.0.0 --port=8000",
        ],
        check=True,
        capture_output=True,
    )
    url = f"http://127.0.0.1:{PHP_PORT}/"
    try:
        wait_until_up(url, deadline=120)
        get(url)

        requests = [get(url)[0] for _ in range(10)]

        after_edit = []
        for k in range(1, 6):
            in_container(f"sed -i \"s/'bench' => [0-9]*/'bench' => {k}/\" $APP/routes/web.php")
            t, body = get(url)
            assert re.search(rf"&quot;bench&quot;:{k}\b|\"bench\":{k}\b", body), "edit not visible in response"
            after_edit.append(t)

        route_list = [timed_in_container("php artisan route:list") for _ in range(3)]
        suites = {}
        for suite in ["Unit", "Feature"] if complex_ else [None]:
            command = f"php artisan test --testsuite={suite}" if suite else "php artisan test"
            times = [timed_in_container(command) for _ in range(2)]
            summary = in_container("cat /tmp/out | tail -3")
            suites[suite or "all"] = (times, sum(int(m) for m in re.findall(r"(\d+) passed", summary)))
    finally:
        subprocess.run(["docker", "rm", "-f", CONTAINER], capture_output=True)

    tests = [sum(t) for t in zip(*(times for times, _ in suites.values()))]
    passed = sum(count for _, count in suites.values())
    print(
        f"[php {n}] GET / median {statistics.median(requests) * 1000:.1f}ms, "
        f"edit->GET median {statistics.median(after_edit) * 1000:.1f}ms, "
        f"route:list {statistics.median(route_list):.2f}s, test {statistics.median(tests):.2f}s ({passed} tests)",
        flush=True,
    )
    return {
        "n": n,
        "request": requests,
        "edit_to_response": after_edit,
        "route_list": route_list,
        "test_run": tests,
        "tests_passed": passed,
        "suites": {name: {"test_run": times, "tests_passed": count} for name, (times, count) in suites.items()},
    }


def main():
    work, out = sys.argv[1], sys.argv[2]
    sizes = [int(n) for n in sys.argv[3:]] or [0, 10, 25, 50]
    results = {"rust": [rust(work, n) for n in sizes], "php": [php(n) for n in sizes]}
    with open(out, "w") as f:
        json.dump(results, f, indent=2)


if __name__ == "__main__":
    main()
