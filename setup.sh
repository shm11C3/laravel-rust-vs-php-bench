#!/usr/bin/env bash
# Prepares everything the benchmarks need: Postgres, the PHP image and base app, and rust-app/.env.
set -euo pipefail
cd "$(dirname "$0")"

docker start bench-pg 2>/dev/null || docker run -d --name bench-pg -p 5432:5432 \
  -e POSTGRES_HOST_AUTH_METHOD=trust -e POSTGRES_DB=laravel postgres:17
until docker exec bench-pg pg_isready -U postgres >/dev/null 2>&1; do sleep 1; done
# refresh_database drops every table at once; with 100+ resources and parallel tests the default lock table runs out...
if [ "$(docker exec bench-pg psql -U postgres -tAc 'show max_locks_per_transaction')" != "1024" ]; then
  docker exec bench-pg psql -U postgres -c "ALTER SYSTEM SET max_locks_per_transaction = 1024"
  docker restart bench-pg >/dev/null
  until docker exec bench-pg pg_isready -U postgres >/dev/null 2>&1; do sleep 1; done
fi
for db in laravel_php laravel_php_test; do
  docker exec bench-pg psql -U postgres -tAc "select 1 from pg_database where datname = '$db'" | grep -q 1 \
    || docker exec bench-pg createdb -U postgres "$db"
done

docker build -t bench-php php-image
docker volume create bench-php-app >/dev/null
# php-app/ is laravel/laravel with inertia-laravel and Larastan, locked by composer.lock.
docker run --rm -v bench-php-app:/app -v "$PWD/php-app:/src:ro" -w /app bench-php sh -c '
  test -d base && exit 0
  cp -a /src base
  cd base
  composer install --no-interaction --no-progress
  cp .env.example .env
  php artisan key:generate
  touch database/database.sqlite
  php artisan migrate --force
'

if [ ! -f rust-app/.env ]; then
  cp rust-app/.env.example rust-app/.env
  (cd rust-app && cargo run --quiet -- key:generate)
fi
