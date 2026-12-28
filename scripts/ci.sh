#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
node tests/contract.mjs
mkdir -p .local/mail-rd_test .local/mail-rd_e2e
export PGHOST=127.0.0.1 PGUSER=postgres
app_password=$(openssl rand -hex 32)
psql -v ON_ERROR_STOP=1 -v pass="$app_password" <<'SQL'
CREATE ROLE rd_app LOGIN PASSWORD :'pass';
CREATE DATABASE rd_test;
CREATE DATABASE rd_e2e;
SQL
cd backend
for name in test e2e; do
  cat >".env.$name" <<ENV
APP_ENV=$name
APP_ORIGIN=http://localhost:5173
DATABASE_URL=postgres://rd_app:$app_password@127.0.0.1:5432/rd_$name
MIGRATION_URL=postgres://postgres:$PGPASSWORD@127.0.0.1:5432/rd_$name
DATA_KEY=$(openssl rand -hex 32)
MAIL_DIR=../.local/mail-rd_$name
ENV
  RD_PROFILE=$name cargo run --locked -- migrate
done
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -- --test-threads=1
export RD_PROFILE=e2e
target/debug/rukundata bootstrap platform@example.test
target/debug/rukundata serve &
api_pid=$!
trap 'kill "$api_pid" "${web_pid:-}" 2>/dev/null || true' EXIT
cd ../frontend
npm ci
npm run lint
npm run typecheck
npm test -- --run
npm run build
npx playwright install --with-deps chromium
npm run dev &
web_pid=$!
curl --retry 10 --retry-connrefused -fsS http://localhost:5173/api/health/ready
npm run e2e
