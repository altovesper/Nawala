#!/usr/bin/env bash
# Build the static site and upload it to /data/sites/nawala. No restart needed.
# Run from the repo root in Git Bash.
set -euo pipefail
host=arch-vps-public
(cd web && npm ci && npm run build)
tmp="$(mktemp -d)"
tar --force-local -czf "$tmp/nawala.tar.gz" -C web/dist .
scp "$tmp/nawala.tar.gz" "$host:/tmp/nawala.tar.gz"
rm -rf "$tmp"
ssh "$host" 'mkdir -p /data/sites/nawala && tar -xzf /tmp/nawala.tar.gz -C /data/sites/nawala && rm /tmp/nawala.tar.gz'
curl -s -o /dev/null -w "https://nawala.scripta.web.id/ %{http_code}\n" "https://nawala.scripta.web.id/"
