#!/bin/sh
set -eu
psql -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v pass="$APP_PASSWORD" <<'SQL'
CREATE ROLE rd_app LOGIN PASSWORD :'pass';
CREATE DATABASE rd_test;
CREATE DATABASE rd_e2e;
SQL
