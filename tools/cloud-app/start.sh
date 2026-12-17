#!/usr/bin/env bash
# Start the SolidCraft desktop app on a virtual screen in the cloud sandbox.
#
#   tools/cloud-app/start.sh [APP_BINARY]
#
# APP_BINARY defaults to $SOLIDCRAFT_APP, then /tmp/solidcraft-app (unpacked from
# /mnt/project-files/tools/solidcraft-app-*.xz when missing). The app gets its own HOME
# (/tmp/schome), a 1600x1000 Xvfb screen on :99, Vulkan through Mesa lavapipe (CPU), and its
# control channel on 127.0.0.1:7878. Drive it with ui.sh (clicks, keys, screenshots) and
# scmcp.py (MCP bridged to the app). Stop it with: tools/cloud-app/start.sh stop
set -euo pipefail

DISPLAY_NUM=${DISPLAY_NUM:-99}
PORT=${SOLIDCRAFT_PORT:-7878}
APP_HOME=${APP_HOME:-/tmp/schome}
export DISPLAY=:$DISPLAY_NUM

if [[ "${1:-}" == "stop" ]]; then
  pkill -f "solidcraft-app --control" || true
  pkill -f "Xvfb :$DISPLAY_NUM" || true
  exit 0
fi

APP=${1:-${SOLIDCRAFT_APP:-/tmp/solidcraft-app}}
if [[ ! -x "$APP" ]]; then
  packed=$(ls /mnt/project-files/tools/solidcraft-app-*-linux-x86_64.xz 2>/dev/null | tail -1)
  [[ -n "$packed" ]] || { echo "no app binary: build it (see README.md)" >&2; exit 1; }
  echo "unpacking $packed -> $APP"
  xz -dc "$packed" > "$APP" && chmod +x "$APP"
fi

need=()
command -v xdotool >/dev/null || need+=(xdotool)
command -v import >/dev/null || need+=(imagemagick)
[[ -e /usr/share/vulkan/icd.d/lvp_icd.x86_64.json ]] || need+=(mesa-vulkan-drivers)
command -v Xvfb >/dev/null || need+=(xvfb)
# The app's file dialogs (Install plugin..., Open) fall back to zenity when no desktop portal runs.
command -v zenity >/dev/null || need+=(zenity)
dpkg -s libxkbcommon-x11-0 >/dev/null 2>&1 || need+=(libxkbcommon-x11-0)
if (( ${#need[@]} )); then
  apt-get install -y "${need[@]}" >/dev/null 2>&1 || { apt-get update -qq && apt-get install -y "${need[@]}" >/dev/null; }
fi

pgrep -f "Xvfb :$DISPLAY_NUM" >/dev/null || { Xvfb ":$DISPLAY_NUM" -screen 0 1600x1000x24 >/tmp/xvfb.log 2>&1 & sleep 2; }

mkdir -p "$APP_HOME/.local/share/solidcraft/plugins"
HOME=$APP_HOME WGPU_BACKEND=vulkan nohup "$APP" --control "$PORT" >/tmp/solidcraft-app.log 2>&1 &

for _ in $(seq 60); do
  win=$(xdotool search --name SolidCraft 2>/dev/null | head -1 || true)
  [[ -n "$win" ]] && grep -q "listening" /tmp/solidcraft-app.log && break
  sleep 1
done
[[ -n "${win:-}" ]] || { echo "app window did not appear; see /tmp/solidcraft-app.log" >&2; exit 1; }
sleep 5
# No window manager runs, so nothing gives the window the keyboard: focus it, or keys go nowhere.
xdotool windowfocus --sync "$win"
cat /tmp/solidcraft-app.log
echo "window $win on $DISPLAY; token $APP_HOME/.local/share/solidcraft/control/$PORT.token"
