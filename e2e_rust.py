"""Edit -> cargo build -> restart server -> first response, end to end (Rust).

usage: python3 e2e_rust.py <rust-work-dir> <results.json> [N ...]
"""

import json
import os
import statistics
import subprocess
import sys
import time

from bench_devloop import RUST_PORT, wait_until_up
from bench_rust import Editor, run


def main():
    work, out = sys.argv[1], sys.argv[2]
    sizes = [int(n) for n in sys.argv[3:]] or [0, 50]
    env = dict(os.environ, RUSTC_WRAPPER="", CARGO_BUILD_BUILD_DIR=os.path.join(work, "build-dir"), SERVER_PORT=str(RUST_PORT))
    results = []
    for n in sizes:
        app = os.path.join(work, f"app-{n}")
        binary = os.path.join(app, "target/debug/example-app")
        edit = Editor(os.path.join(app, "src/http/handlers/welcome.rs"), r"laravelVersion => laravel::VERSION[^}]*", "laravelVersion => laravel::VERSION, bench => {k} ")
        edit.k = 1000
        run(["cargo", "build"], app, env)
        builds, starts, totals = [], [], []
        for _ in range(5):
            edit()
            start = time.perf_counter()
            build, _ = run(["cargo", "build"], app, env)
            server = subprocess.Popen([binary], cwd=app, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                up = wait_until_up(f"http://127.0.0.1:{RUST_PORT}/")
            finally:
                server.terminate()
                server.wait()
            builds.append(build)
            starts.append(up)
            totals.append(time.perf_counter() - start)
        print(f"[rust {n}] edit->response median {statistics.median(totals):.2f}s (build {statistics.median(builds):.2f}s + start to first response {statistics.median(starts):.2f}s)", flush=True)
        results.append({"n": n, "total": totals, "build": builds, "start_to_first_response": starts})
    with open(out, "w") as f:
        json.dump(results, f, indent=2)


if __name__ == "__main__":
    main()
