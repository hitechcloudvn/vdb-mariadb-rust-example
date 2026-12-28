#!/usr/bin/env bash
# Start a TLS-only MariaDB for local development and CI on 127.0.0.1:3306.
# usage: scripts/start-mariadb.sh [version]     (default 11.4; vDB MariaDB offers 10.11, 11.4, 11.8)
# Needs: docker, certs from scripts/gen-certs.sh, env VDB_PASSWORD and DB_ROOT_PASSWORD.
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:-11.4}
: "${VDB_PASSWORD:?set VDB_PASSWORD}" "${DB_ROOT_PASSWORD:?set DB_ROOT_PASSWORD}"

docker rm -f vdb-rust-db >/dev/null 2>&1 || true
docker run -d --name vdb-rust-db -p 127.0.0.1:3306:3306 \
  -v "$(pwd)/certs:/certs:ro" \
  -e MARIADB_ROOT_PASSWORD="$DB_ROOT_PASSWORD" -e MARIADB_DATABASE="${VDB_DATABASE:-notes}" \
  -e MARIADB_USER="${VDB_USER:-app}" -e MARIADB_PASSWORD="$VDB_PASSWORD" \
  --health-cmd "healthcheck.sh --connect --innodb_initialized" --health-interval 3s --health-retries 40 \
  "mariadb:$version" \
  --ssl-ca=/certs/ca.pem --ssl-cert=/certs/server-cert.pem --ssl-key=/certs/server-key.pem \
  --require-secure-transport=ON \
  --character-set-server=utf8mb4 --collation-server=utf8mb4_uca1400_vietnamese_ai_ci \
  --innodb-ft-min-token-size=2 >/dev/null

for _ in $(seq 80); do
  if [ "$(docker inspect -f '{{.State.Health.Status}}' vdb-rust-db)" = healthy ]; then
    echo "MariaDB $version ready on 127.0.0.1:3306 (TLS only)"
    exit 0
  fi
  sleep 2
done
docker logs vdb-rust-db
exit 1
