"""Generate an overlay for the PHP Laravel app with N CRUD resources cloned from templates/php.

Copy the overlay on top of a pristine `laravel/laravel` + `inertiajs/inertia-laravel` app.

With --complex, files from templates/php-complex replace or extend the CRUD templates.

usage: python3 gen_php.py <out-overlay-dir> <N> [--complex]
"""

import os
import shutil
import sys

from nouns import NOUNS

HERE = os.path.dirname(os.path.abspath(__file__))
TEMPLATES = os.path.join(HERE, "templates", "php")
COMPLEX = os.path.join(HERE, "templates", "php-complex")
BASE = os.path.join(HERE, "templates", "php-base")

PHPUNIT = """<?xml version="1.0" encoding="UTF-8"?>
<phpunit xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:noNamespaceSchemaLocation="vendor/phpunit/phpunit/phpunit.xsd"
         bootstrap="vendor/autoload.php"
         colors="true"
>
    <testsuites>
        <testsuite name="Unit">
            <directory>tests/Unit</directory>
        </testsuite>
        <testsuite name="Feature">
            <directory>tests/Feature</directory>
        </testsuite>
    </testsuites>
    <source>
        <include>
            <directory>app</directory>
        </include>
    </source>
    <php>
        <env name="APP_ENV" value="testing"/>
        <env name="APP_MAINTENANCE_DRIVER" value="file"/>
        <env name="BCRYPT_ROUNDS" value="4"/>
        <env name="BROADCAST_CONNECTION" value="null"/>
        <env name="CACHE_STORE" value="array"/>
        <env name="DB_CONNECTION" value="pgsql"/>
        <env name="DB_HOST" value="host.docker.internal"/>
        <env name="DB_DATABASE" value="laravel_php_test"/>
        <env name="DB_USERNAME" value="postgres"/>
        <env name="DB_URL" value=""/>
        <env name="MAIL_MAILER" value="array"/>
        <env name="QUEUE_CONNECTION" value="sync"/>
        <env name="SESSION_DRIVER" value="array"/>
    </php>
</phpunit>
"""


def render(text, noun):
    plural = noun + "s"
    return (
        text.replace("__Models__", plural.capitalize())
        .replace("__models__", plural)
        .replace("__Model__", noun.capitalize())
        .replace("__model__", noun)
    )


def sort_imports(text):
    """Sort each block of top-level `use` lines, as Pint's ordered_imports expects after renaming."""
    lines, out, block = text.split("\n"), [], []
    for line in lines + [""]:
        if line.startswith("use ") and line.endswith(";"):
            block.append(line)
            continue
        out.extend(sorted(block, key=str.lower))
        block = []
        out.append(line)
    return "\n".join(out[:-1])


def template_files(root_dir):
    files = {}
    for root, _, names in os.walk(root_dir):
        for name in names:
            path = os.path.join(root, name)
            files[os.path.relpath(path, root_dir)] = path
    return files


def main():
    out, n = sys.argv[1], int(sys.argv[2])
    nouns = NOUNS[:n]

    if os.path.exists(out):
        shutil.rmtree(out)
    shutil.copytree(BASE, out)

    sources = template_files(TEMPLATES)
    if "--complex" in sys.argv:
        sources.update(template_files(COMPLEX))

    for i, noun in enumerate(nouns):
        for rel, source in sources.items():
            if rel.startswith("database/migrations/"):
                rel = f"database/migrations/2026_12_02_{i:06d}_create___models___table.php"
            dest = os.path.join(out, render(rel, noun))
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with open(source) as f:
                text = f.read()
            with open(dest, "w") as f:
                text = render(text, noun)
                f.write(sort_imports(text) if dest.endswith(".php") else text)

    controllers = sorted(noun.capitalize() for noun in nouns)
    os.makedirs(os.path.join(out, "routes"), exist_ok=True)
    with open(os.path.join(out, "routes/web.php"), "w") as f:
        f.write("<?php\n\n")
        for c in controllers:
            f.write(f"use App\\Http\\Controllers\\{c}Controller;\n")
        f.write("use Illuminate\\Support\\Facades\\Route;\nuse Inertia\\Inertia;\n\n")
        f.write(
            "Route::get('/', fn () => Inertia::render('Welcome', [\n"
            "    'laravelVersion' => app()->version(),\n"
            "    'bench' => 0,\n"
            "]));\n"
        )
        if controllers:
            f.write("\n")
        for c in controllers:
            f.write(f"Route::resource('{c.lower()}s', {c}Controller::class);\n")

    with open(os.path.join(out, "phpunit.xml"), "w") as f:
        f.write(PHPUNIT)


if __name__ == "__main__":
    main()
