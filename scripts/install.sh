#!/usr/bin/env bash
# Install PaperHass on a reMarkable that has XOVI + AppLoad.
#   ./scripts/install.sh [tablet-ip] [package.zip]
# Default IP is 10.11.99.1 (USB). The script:
#   1. copies the app to /home/root/xovi/exthome/appload/paperhass
#   2. writes /home/root/.config/paperhass/config.toml (asks for URL, token, dashboard) if it does not exist
# You type the token yourself; it goes straight to the tablet (chmod 600) and is not stored on this computer.
set -euo pipefail
cd "$(dirname "$0")/.."

host="${1:-10.11.99.1}"
zip="${2:-$(ls -t dist/paperhass-*-rm2.zip 2>/dev/null | head -1 || true)}"
[ -f "$zip" ] || { echo "No package. Run ./scripts/build.sh rm2 or download a release zip."; exit 1; }

ssh_() { ssh -o ConnectTimeout=10 "root@$host" "$@"; }

echo "→ Checking tablet $host"
ssh_ 'test -d /home/root/xovi/exthome/appload' || {
  echo "AppLoad not found on the tablet. Install XOVI + AppLoad first (see README: 'Install XOVI and AppLoad')."
  exit 1
}

echo "→ Copying app"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
unzip -q "$zip" -d "$tmp"
# A CI artifact from GitHub wraps the package zip in one more zip: unpack that one too.
if [ ! -d "$tmp/paperhass" ] && inner=$(ls "$tmp"/paperhass-*.zip 2>/dev/null | head -1) && [ -n "$inner" ]; then
  unzip -q "$inner" -d "$tmp"
fi
[ -d "$tmp/paperhass" ] || { echo "No paperhass/ folder in $zip (is it a PaperHass package?)"; exit 1; }
ssh_ 'rm -rf /home/root/xovi/exthome/appload/paperhass.new'
scp -q -r "$tmp/paperhass" "root@$host:/home/root/xovi/exthome/appload/paperhass.new"
ssh_ 'cd /home/root/xovi/exthome/appload && rm -rf paperhass && mv paperhass.new paperhass && chmod +x paperhass/backend/entry'

if ssh_ 'test -f /home/root/.config/paperhass/config.toml'; then
  echo "→ Config exists, kept (edit /home/root/.config/paperhass/config.toml to change URL or token)"
else
  echo "→ Configuration"
  read -rp "Home Assistant URL (https://...): " url
  read -rp "Dashboard url_path [dashboard-tablet]: " dash; dash="${dash:-dashboard-tablet}"
  read -rsp "Long-lived access token (input hidden): " token; echo
  [ -n "$url" ] && [ -n "$token" ] || { echo "URL and token are required"; exit 1; }
  printf 'url = "%s"\ntoken = "%s"\ndashboard = "%s"\ncalendars = []\nwritable = []\n' "$url" "$token" "$dash" |
    ssh_ 'umask 077 && mkdir -p /home/root/.config/paperhass && cat > /home/root/.config/paperhass/config.toml'
  unset token
fi

echo "✓ Installed. On the tablet: open the AppLoad menu, tap 'Reload', then 'Home Assistant'."
