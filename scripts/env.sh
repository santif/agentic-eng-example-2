#!/usr/bin/env bash
set -eu
mkdir -p .local
chmod 700 .local
if [ ! -e .local/.env ]; then
  (umask 077
   for k in PG_ADMIN SCHEDULING_PASSWORD ENROLLMENT_PASSWORD SESSION_PASSWORD RATE_PASSWORD BUS_PASSWORD INTERNAL TEST_PASSWORD; do
     printf '%s=%s\n' "$k" "$(openssl rand -hex 24)"
   done >.local/.env)
fi
set -a
source .local/.env
COMPOSE_ENV_FILES=.local/.env
SCHEDULING_DATABASE="postgres://scheduling:$SCHEDULING_PASSWORD@127.0.0.1:16432/postgres"
ENROLLMENT_DATABASE="postgres://enrollment:$ENROLLMENT_PASSWORD@127.0.0.1:16432/postgres"
RATE_URL="redis://quota:$RATE_PASSWORD@127.0.0.1:16379/"
SESSION_URL="redis://session:$SESSION_PASSWORD@127.0.0.1:16379/"
BUS_URL="nats://ronda:$BUS_PASSWORD@127.0.0.1:14222"
ISSUER=http://127.0.0.1:18081/realms/ronda
GATEWAY=http://127.0.0.1:18082
ORIGIN=http://127.0.0.1:18080
set +a
