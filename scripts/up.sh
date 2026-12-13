#!/usr/bin/env bash
set -euo pipefail
source scripts/env.sh
cat >.local/users.acl <<ACL
user default off
user session on #$(printf %s "$SESSION_PASSWORD"|openssl dgst -sha256 -r|cut -d' ' -f1) ~session:* +get +getdel +set +del +ping +client|setinfo
user quota on #$(printf %s "$RATE_PASSWORD"|openssl dgst -sha256 -r|cut -d' ' -f1) ~quota:* +eval +incr +expire +ttl +ping +client|setinfo
ACL
printf 'authorization {user: ronda, password: "%s"}\n' "$BUS_PASSWORD" >.local/ronda.conf
sed "s/__PASSWORD__/$TEST_PASSWORD/g" infra/realm.json >.local/realm.json
chmod 644 .local/{users.acl,ronda.conf,realm.json}
docker compose up -d
