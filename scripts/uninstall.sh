#!/usr/bin/env bash
# Remove PaperHass from the tablet. Add --purge to also remove the config (with the token).
set -euo pipefail
host="${1:-10.11.99.1}"
ssh "root@$host" 'rm -rf /home/root/xovi/exthome/appload/paperhass'
if [ "${2:-}" = "--purge" ]; then ssh "root@$host" 'rm -rf /home/root/.config/paperhass'; fi
echo "✓ Removed from $host"
