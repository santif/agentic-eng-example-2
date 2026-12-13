#!/bin/sh
set -eu
psql -v ON_ERROR_STOP=1 --username postgres --set=p="$SCHEDULING_PASSWORD" --set=i="$ENROLLMENT_PASSWORD" <<'SQL'
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
CREATE ROLE scheduling LOGIN PASSWORD :'p';
CREATE ROLE enrollment LOGIN PASSWORD :'i';
CREATE SCHEMA scheduling AUTHORIZATION scheduling;
CREATE SCHEMA enrollment AUTHORIZATION enrollment;
ALTER ROLE scheduling SET search_path=scheduling;
ALTER ROLE enrollment SET search_path=enrollment;
SQL
