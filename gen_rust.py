"""Generate a copy of the Rust app with N CRUD resources cloned from templates/rust.

Feature tests go into one test binary (tests/resources/main.rs) unless --per-file-tests is given.
With --complex, files from templates/rust-complex replace or extend the CRUD templates: domain
logic with 20 unit tests, a policy, an event, a listener, mail, a queued job and an API client.

usage: python3 gen_rust.py <pristine-app-dir> <out-dir> <N> [--per-file-tests] [--complex]
"""

import os
import shutil
import subprocess
import sys

from nouns import NOUNS

HERE = os.path.dirname(os.path.abspath(__file__))
TEMPLATES = os.path.join(HERE, "templates", "rust")
COMPLEX = os.path.join(HERE, "templates", "rust-complex")
COMPLEX_MODULES = ["events", "listeners", "jobs", "mail", "services", "support"]


def render(text, noun):
    plural = noun + "s"
    return (
        text.replace("__Models__", plural.capitalize())
        .replace("__models__", plural)
        .replace("__Model__", noun.capitalize())
        .replace("__model__", noun)
    )


def template_files(root_dir):
    files = {}
    for root, _, names in os.walk(root_dir):
        for name in names:
            path = os.path.join(root, name)
            files[os.path.relpath(path, root_dir)] = path
    return files


def wire_complex_modules(out, nouns):
    modules = sorted(noun + "s" for noun in nouns)
    with open(os.path.join(out, "src/lib.rs")) as f:
        lib = f.read()
    for module in COMPLEX_MODULES:
        path = os.path.join(out, "src", module, "mod.rs")
        existing = open(path).read() + "\n" if os.path.exists(path) else ""
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write("".join(f"pub mod {m};\n" for m in modules) + ("\n" + existing if existing else ""))
        if f"pub mod {module};" not in lib:
            lib += f"pub mod {module};\n"
    with open(os.path.join(out, "src/lib.rs"), "w") as f:
        f.write(lib)


# The skeleton runs clippy::pedantic with -D warnings in CI; these don't fit generated handlers or the generated route list...
LINT_ALLOWS = """missing_errors_doc = "allow"
must_use_candidate = "allow"
unused_async = "allow"
too_many_lines = "allow"
"""


def finish(out):
    manifest = os.path.join(out, "Cargo.toml")
    with open(manifest) as f:
        text = f.read()
    if "missing_errors_doc" not in text:
        text = text.replace("[lints.clippy]\n", "[lints.clippy]\n" + LINT_ALLOWS, 1)
        with open(manifest, "w") as f:
            f.write(text)
    if shutil.which("cargo"):
        subprocess.run(["cargo", "fmt"], cwd=out, check=True)


def main():
    pristine, out, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
    single_test_binary = "--per-file-tests" not in sys.argv
    complex_ = "--complex" in sys.argv
    nouns = NOUNS[:n]

    if os.path.exists(out):
        shutil.rmtree(out)
    shutil.copytree(
        pristine,
        out,
        ignore=shutil.ignore_patterns("target", "node_modules", "bench", ".DS_Store"),
    )

    sources = template_files(TEMPLATES)
    if complex_:
        sources.update(template_files(COMPLEX))

    for i, noun in enumerate(nouns):
        for rel, source in sources.items():
            if rel.startswith("database/migrations/"):
                rel = f"database/migrations/2026_12_02_{i:06d}_create___models___table.rs"
            if single_test_binary and rel.startswith("tests/"):
                rel = "tests/resources/" + os.path.basename(rel)
            dest = os.path.join(out, render(rel, noun))
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with open(source) as f:
                text = f.read()
            with open(dest, "w") as f:
                f.write(render(text, noun))

    if complex_:
        wire_complex_modules(out, nouns)

    def policy(model):
        return f", {model.capitalize()}Policy" if complex_ and model != "user" else ""

    models = sorted(nouns + ["user"])
    with open(os.path.join(out, "src/models/mod.rs"), "w") as f:
        f.write("".join(f"mod {m};\n" for m in models))
        f.write("\n")
        f.write(
            "".join(
                f"pub use {m}::{{{m.capitalize()}, {m.capitalize()}Factory{policy(m)}}};\n"
                for m in models
            )
        )

    handlers = sorted([noun + "s" for noun in nouns] + ["welcome"])
    with open(os.path.join(out, "src/http/handlers/mod.rs"), "w") as f:
        f.write("".join(f"pub mod {h};\n" for h in handlers))

    resources = sorted(noun + "s" for noun in nouns)
    with open(os.path.join(out, "src/routes/web.rs"), "w") as f:
        f.write("use laravel::prelude::*;\n")
        if resources:
            f.write("use laravel::routing::resource;\n")
        f.write("\n")
        f.write(f"use crate::http::handlers::{{{', '.join(handlers)}}};\n\n")
        f.write("pub fn routes(route: &mut Router) {\n")
        f.write('    route.get("/", welcome::show);\n\n')
        for r in resources:
            f.write(f"    resource!({r});\n")
        if resources:
            f.write("\n")
        f.write("    route.fallback(async || laravel::abort(404));\n}\n")

    if single_test_binary and nouns:
        with open(os.path.join(out, "tests/resources/main.rs"), "w") as f:
            f.write("".join(f"mod {r};\n" for r in resources))

    finish(out)


if __name__ == "__main__":
    main()
