"""Generate the Rust app with N resources split across K workspace crates.

K = 1 keeps everything in the application crate. For K > 1, `User` moves to `crates/app-core`,
the resources are divided into `crates/domain-XX` packages that register their routes and
migrations through a service provider, and the application crate depends on all of them.
Feature tests stay in one test binary in the application crate.

usage: python3 gen_workspace.py <pristine-app-dir> <out-dir> <N> <K>
"""

import os
import re
import shutil
import subprocess
import sys

from nouns import NOUNS

HERE = os.path.dirname(os.path.abspath(__file__))
TEMPLATES = os.path.join(HERE, "templates", "rust")
LARAVEL_DEP = 'laravel-rust = { version = "0.1", features = ["database-postgres", "redis", "sqs"] }'
BENCH_MARKER = "\npub fn bench_marker() -> u32 {\n    0\n}\n"


def render(text, noun):
    plural = noun + "s"
    return (
        text.replace("__Models__", plural.capitalize())
        .replace("__models__", plural)
        .replace("__Model__", noun.capitalize())
        .replace("__model__", noun)
    )


def template(rel, noun):
    with open(os.path.join(TEMPLATES, rel)) as f:
        return render(f.read(), noun)


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def monolith(pristine, out, n):
    subprocess.run([sys.executable, os.path.join(HERE, "gen_rust.py"), pristine, out, str(n)], check=True)
    first = os.path.join(out, "src/http/handlers", NOUNS[0] + "s.rs")
    with open(first, "a") as f:
        f.write(BENCH_MARKER)


def chunks(items, k):
    return [items[i * len(items) // k:(i + 1) * len(items) // k] for i in range(k)]


def domain_crate(out, index, nouns, offset):
    name = f"domain-{index:02d}"
    root = os.path.join(out, "crates", name)
    resources = [noun + "s" for noun in nouns]

    write(os.path.join(root, "Cargo.toml"), f"""[package]
name = "{name}"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
app-core = {{ path = "../app-core" }}
{LARAVEL_DEP}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
""")
    write(os.path.join(root, "build.rs"), 'fn main() {\n    println!("cargo::rerun-if-changed=database/migrations");\n}\n')

    write(os.path.join(root, "src/lib.rs"), f"""use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::routing::resource;

use crate::handlers::{{{", ".join(resources)}}};

pub mod handlers;
pub mod models;

pub struct Provider;

impl ServiceProvider for Provider {{
    fn register(&self, app: &mut Registrar) {{
        app.routing().web(|route| {{
{"".join(f"            resource!({r});{chr(10)}" for r in resources)}        }});

        app.migrations().add(laravel::db::migrations!("database/migrations"));
    }}
}}
""")

    write(os.path.join(root, "src/handlers/mod.rs"), "".join(f"pub mod {r};\n" for r in resources))
    write(
        os.path.join(root, "src/models/mod.rs"),
        "".join(f"mod {noun};\n" for noun in nouns)
        + "\n"
        + "".join(f"pub use {noun}::{{{noun.capitalize()}, {noun.capitalize()}Factory}};\n" for noun in nouns),
    )

    for i, noun in enumerate(nouns):
        model = template("src/models/__model__.rs", noun).replace("use crate::models::User;", "use app_core::User;")
        write(os.path.join(root, f"src/models/{noun}.rs"), model)

        handler = template("src/http/handlers/__models__.rs", noun).replace(
            f"use crate::models::{{{noun.capitalize()}, User}};",
            f"use app_core::User;\n\nuse crate::models::{noun.capitalize()};",
        )
        if index == 1 and i == 0:
            handler += BENCH_MARKER
        write(os.path.join(root, f"src/handlers/{noun}s.rs"), handler)

        migration = template("database/migrations/create___models___table.rs", noun)
        write(os.path.join(root, f"database/migrations/2026_12_02_{offset + i:06d}_create_{noun}s_table.rs"), migration)

        test = template("tests/__models__.rs", noun)
        write(os.path.join(out, f"tests/resources/{noun}s.rs"), test)

        pages = os.path.join(TEMPLATES, "resources/js/pages/__Models__")
        for page in os.listdir(pages):
            write(
                os.path.join(out, "resources/js/pages", (noun + "s").capitalize(), page),
                template(f"resources/js/pages/__Models__/{page}", noun),
            )

    return name


def workspace(pristine, out, n, k):
    nouns = NOUNS[:n]

    if os.path.exists(out):
        shutil.rmtree(out)
    shutil.copytree(pristine, out, ignore=shutil.ignore_patterns("target", "node_modules", ".DS_Store"))

    core = os.path.join(out, "crates/app-core")
    write(os.path.join(core, "Cargo.toml"), f"""[package]
name = "app-core"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
{LARAVEL_DEP}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
""")
    os.makedirs(os.path.join(core, "src"), exist_ok=True)
    shutil.move(os.path.join(out, "src/models/user.rs"), os.path.join(core, "src/user.rs"))
    write(os.path.join(core, "src/lib.rs"), "mod user;\n\npub use user::{User, UserFactory};\n")

    crates, offset = [], 0
    for index, group in enumerate(chunks(nouns, k), start=1):
        crates.append(domain_crate(out, index, group, offset))
        offset += len(group)

    with open(os.path.join(out, "Cargo.toml")) as f:
        manifest = f.read()
    deps = 'app-core = { path = "crates/app-core" }\n' + "".join(
        f'{c} = {{ path = "crates/{c}" }}\n' for c in crates
    )
    manifest = manifest.replace("[dependencies]\n", "[dependencies]\n" + deps, 1)
    manifest += '\n[workspace]\nmembers = ["crates/*"]\n'
    write(os.path.join(out, "Cargo.toml"), manifest)

    write(
        os.path.join(out, "src/models/mod.rs"),
        "pub use app_core::{User, UserFactory};\n" + "".join(f"pub use {c.replace('-', '_')}::models::*;\n" for c in crates),
    )

    app_rs = os.path.join(out, "src/app.rs")
    with open(app_rs) as f:
        text = f.read()
    providers = "".join(f"            providers.add({c.replace('-', '_')}::Provider);\n" for c in crates)
    text, count = re.subn(
        r"Application::configure\(\)\n",
        "Application::configure()\n        .with_providers(|providers| {\n" + providers + "        })\n",
        text,
    )
    assert count == 1
    write(app_rs, text)

    write(os.path.join(out, "tests/resources/main.rs"), "".join(f"mod {noun}s;\n" for noun in sorted(nouns)))


def main():
    pristine, out, n, k = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    if k == 1:
        monolith(pristine, out, n)
    else:
        workspace(pristine, out, n, k)


if __name__ == "__main__":
    main()
