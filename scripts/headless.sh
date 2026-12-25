#!/bin/sh
# Run a command against a display and a D-Bus session of its own, so GTK
# tests open windows nobody sees. Needs weston.
set -eu
runtime=$(mktemp -d)
export XDG_RUNTIME_DIR="$runtime"
# Without --idle-time=0 it blanks the screen after five minutes with no input,
# as long mutant runs take, and then lays no window out.
weston --backend=headless --idle-time=0 --socket=doorman-test >"$runtime/weston.log" 2>&1 &
weston=$!
trap 'kill $weston' EXIT
for _ in $(seq 50); do
    [ -S "$runtime/doorman-test" ] && break
    sleep 0.1
done
unset DISPLAY
export WAYLAND_DISPLAY=doorman-test GDK_BACKEND=wayland GSK_RENDERER=cairo
# No screen reader to talk to, and looking for one logs errors.
export GTK_A11Y=none
dbus-run-session -- "$@"
