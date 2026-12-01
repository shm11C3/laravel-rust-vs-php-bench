"""Generate a copy of the Rust app with N CRUD resources cloned from templates/rust.

usage: python3 gen_rust.py <pristine-app-dir> <out-dir> <N> [--single-test-binary]
"""

import os
import shutil
import sys

from nouns import NOUNS

HERE = os.path.dirname(os.path.abspath(__file__))
TEMPLATES = os.path.join(HERE, "templates", "rust")


def render(text, noun):
    plural = noun + "s"
    return (
        text.replace("__Models__", plural.capitalize())
        .replace("__models__", plural)
        .replace("__Model__", noun.capitalize())
        .replace("__model__", noun)
    )


def main():
    pristine, out, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
    single_test_binary = "--single-test-binary" in sys.argv
    nouns = NOUNS[:n]

    if os.path.exists(out):
        shutil.rmtree(out)
    shutil.copytree(
        pristine,
        out,
        ignore=shutil.ignore_patterns("target", "node_modules", "bench", ".DS_Store"),
    )

    for i, noun in enumerate(nouns):
        for root, _, files in os.walk(TEMPLATES):
            for name in files:
                rel = os.path.relpath(os.path.join(root, name), TEMPLATES)
                if rel.startswith("database/migrations/"):
                    rel = f"database/migrations/2026_12_02_{i:06d}_create___models___table.rs"
                if single_test_binary and rel.startswith("tests/"):
                    rel = "tests/resources/" + os.path.basename(rel)
                dest = os.path.join(out, render(rel, noun))
                os.makedirs(os.path.dirname(dest), exist_ok=True)
                with open(os.path.join(root, name)) as f:
                    text = f.read()
                with open(dest, "w") as f:
                    f.write(render(text, noun))

    models = sorted(nouns + ["user"])
    with open(os.path.join(out, "src/models/mod.rs"), "w") as f:
        f.write("".join(f"mod {m};\n" for m in models))
        f.write("\n")
        f.write(
            "".join(
                f"pub use {m}::{{{m.capitalize()}, {m.capitalize()}Factory}};\n"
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


if __name__ == "__main__":
    main()
