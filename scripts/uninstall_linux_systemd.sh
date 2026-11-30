#!/usr/bin/env sh
# Uninstall the cannon systemd service and everything installed by its installer.

set -eu

APP="cannon"
SERVICE_USER="cannon"
SERVICE_GROUP="cannon"
SERVER_BIN="/usr/local/bin/cannon-server"
SYSTEM_CLIENT_BIN="/usr/local/bin/cannon"
UNIT_FILE="/etc/systemd/system/$APP.service"
CONFIG_DIR="/etc/$APP"
DATA_DIR="/var/lib/$APP"
CLIENT_USER="${SUDO_USER:-${DOAS_USER:-}}"

die() {
    printf '%s: %s\n' "${0##*/}" "$*" >&2
    exit 1
}

[ $# -eq 0 ] || die "this script takes no arguments"
[ "$(id -u)" -eq 0 ] || die "run with sudo, doas, or as root"
command -v systemctl >/dev/null 2>&1 || die "systemctl not found"

# Stop the service and remove its systemd enablement.
systemctl disable --now "$APP.service" 2>/dev/null || true
rm -f "$UNIT_FILE"
systemctl daemon-reload
systemctl reset-failed "$APP.service" 2>/dev/null || true

# Remove binaries, configuration, and persistent uploaded data.
rm -f "$SERVER_BIN" "$SYSTEM_CLIENT_BIN"
rm -rf "$CONFIG_DIR" "$DATA_DIR"

# Remove the per-user client installed by the installer.
if [ -n "$CLIENT_USER" ] && getent passwd "$CLIENT_USER" >/dev/null 2>&1; then
    CLIENT_HOME=$(getent passwd "$CLIENT_USER" | cut -d: -f6)
    rm -f "$CLIENT_HOME/.local/bin/cannon"
fi

# Remove the dedicated service account and group.
if getent passwd "$SERVICE_USER" >/dev/null 2>&1; then
    userdel "$SERVICE_USER"
fi
if getent group "$SERVICE_GROUP" >/dev/null 2>&1; then
    groupdel "$SERVICE_GROUP"
fi

printf 'Uninstalled %s\n' "$APP"
