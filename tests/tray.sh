#!/bin/sh
# The tray icon and its menu in a private Xvfb (tests/tray.rs): docking in
# a fake system tray, painting, the menu opening and closing, and docking
# again in a tray that starts later.
#
#   tests/tray.sh [DISPLAY_NUMBER]     (default 81)
set -eu
cd "$(dirname "$0")/.."
n=${1:-81}
i=0
while [ -e "/tmp/.X$n-lock" ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
[ ! -e "/tmp/.X$n-lock" ] || { echo "display :$n is in use" >&2; exit 1; }
Xvfb ":$n" -screen 0 1280x800x24 -nolisten tcp >/dev/null 2>&1 &
xvfb=$!
trap 'kill $xvfb 2>/dev/null; wait $xvfb 2>/dev/null || true' EXIT INT TERM
i=0
until xdpyinfo -display ":$n" >/dev/null 2>&1 || [ $i -ge 100 ]; do sleep 0.1; i=$((i + 1)); done
DISPLAY=":$n" NIRUPRODRIVE_XVFB=1 cargo test ${CARGO_ARGS:---locked} --test tray -- --nocapture
