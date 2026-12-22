#!/bin/sh
# Runs the app on a private virtual display and takes screenshots, for checking the interface by eye.
#   tools/shot.sh OUT_DIR [xdotool command]... 
# Each argument is one step: an xdotool command line ("mousemove 40 200 click 1", "key ctrl+z",
# "type hello"), "wait SECONDS", or "shot NAME", which writes OUT_DIR/NAME.png.
# Settings: SIZE=1440x900, BIN=target/debug/tabard, FRESH=0 to keep the autosaved design.
set -eu
out=$1; shift
mkdir -p "$out"
n=$((100 + $$ % 400))
size=${SIZE:-1440x900}
Xvfb ":$n" -screen 0 "${size}x24" >/dev/null 2>&1 & x=$!
app=
trap 'kill $app $x 2>/dev/null || true' EXIT
export DISPLAY=":$n" LIBGL_ALWAYS_SOFTWARE=1 WAYLAND_DISPLAY= XDG_SESSION_TYPE=x11
[ "${FRESH:-1}" = 0 ] || export HOME="$(mktemp -d)"
sleep 1
"${BIN:-target/debug/tabard}" >"$out/app.log" 2>&1 & app=$!
sleep "${START:-4}"
xdotool search --name '^Tabard' windowsize $(echo "$size" | tr x ' ') windowmove 0 0 windowfocus 2>/dev/null || true
sleep 1
for step in "$@"; do
  case $step in
    "wait "*) sleep "${step#wait }" ;;
    "shot "*) import -window root "$out/${step#shot }.png" ;;
    *) xdotool $step; sleep 0.3 ;;
  esac
done
kill -0 $app || { echo "the app has crashed:"; cat "$out/app.log"; exit 1; }
