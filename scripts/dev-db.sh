#!/usr/bin/env bash
# Throwaway PostgreSQL cluster for Papan development and tests.
#   scripts/dev-db.sh start   create (first run) and start on port 54329
#   scripts/dev-db.sh stop    stop it
#   scripts/dev-db.sh url     print the DATABASE_URL to export
# Uses trust auth on localhost only; never point it at real data.
# Override PGBIN, PGDATA_DIR or PGPORT if your paths differ.
set -euo pipefail

PGPORT="${PGPORT:-54329}"
PGDATA_DIR="${PGDATA_DIR:-.pgdata}"
if [[ -n "${PGBIN:-}" ]]; then
  export PATH="$PGBIN:$PATH"
fi
URL="postgres://nawala@localhost:${PGPORT}/nawala"

case "${1:-start}" in
  start)
    if [[ ! -f "$PGDATA_DIR/PG_VERSION" ]]; then
      initdb -D "$PGDATA_DIR" -U nawala -A trust -E UTF8 >/dev/null
    fi
    pg_ctl -D "$PGDATA_DIR" -o "-p $PGPORT -c listen_addresses=localhost" -l "$PGDATA_DIR.log" start
    createdb -h localhost -p "$PGPORT" -U nawala nawala 2>/dev/null || true
    echo "export DATABASE_URL=$URL"
    ;;
  stop)
    pg_ctl -D "$PGDATA_DIR" stop
    ;;
  url)
    echo "$URL"
    ;;
  *)
    echo "usage: $0 [start|stop|url]" >&2
    exit 2
    ;;
esac
