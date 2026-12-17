#!/usr/bin/env bash
# Drive the SolidCraft app started by start.sh, as a user would.
#
#   ui.sh click X Y          left click at screen pixel X,Y (the screen is 1600x1000)
#   ui.sh dclick X Y         double click
#   ui.sh key KEY...         key presses, xdotool names: Return Tab Escape ctrl+a BackSpace 6 0
#   ui.sh type TEXT          type text into the focused field (Latin letters only)
#   ui.sh paste TEXT         paste text into the focused field: Hebrew, Arabic, any language
#   ui.sh shot FILE [WxH+X+Y]  screenshot (whole screen, or a crop) after a repaint
#   ui.sh wait SECONDS       wait, then repaint
#   ui.sh pickfile PATH      answer an open file dialog (zenity) with PATH
#
# The app repaints only on input. Under Xvfb nothing else moves the pointer, so a preview or
# a result computed in the background stays off screen until something does. `shot` and
# `wait` wiggle the pointer first and put it back.
set -euo pipefail
export DISPLAY=${DISPLAY:-:99}

focus() { local w; w=$(xdotool search --name SolidCraft | head -1); xdotool windowfocus --sync "$w"; }
repaint() {
  eval "$(xdotool getmouselocation --shell)"
  xdotool mousemove $((X + 3)) $((Y + 3)); sleep 0.5; xdotool mousemove "$X" "$Y"; sleep 1.5
}

cmd=${1:?command}; shift
case "$cmd" in
  click)  focus; xdotool mousemove "$1" "$2" click 1 ;;
  dclick) focus; xdotool mousemove "$1" "$2" click --repeat 2 --delay 80 1 ;;
  key)    focus; xdotool key --delay 80 "$@" ;;
  type)   focus; xdotool type --delay 60 "$*" ;;
  wait)   sleep "$1"; repaint ;;
  pickfile)
          for _ in $(seq 20); do z=$(xdotool search --class zenity 2>/dev/null | tail -1 || true); [[ -n "$z" ]] && break; sleep 0.5; done
          [[ -n "${z:-}" ]] || { echo "no file dialog open" >&2; exit 1; }
          # Type the whole path at once: typed slowly, GTK autocompletes each folder as it is
          # typed and ends up appending "/" to the file's path.
          xdotool windowfocus --sync "$z"; xdotool key ctrl+l; sleep 0.5; xdotool key ctrl+a
          xdotool type --delay 0 "$1"; sleep 0.5; xdotool key Return; sleep 1
          # GTK opens the folder on the first Return when the path is new to it; a second one accepts.
          xdotool search --class zenity >/dev/null 2>&1 && { xdotool windowfocus --sync "$z" 2>/dev/null; xdotool key Return; } || true ;;
  paste)  focus; printf '%s' "$*" | xclip -selection clipboard; xdotool key ctrl+v ;;
  shot)   repaint
          if [[ -n "${2:-}" ]]; then import -window root -crop "$2" "$1"; else import -window root "$1"; fi ;;
  *) echo "unknown command $cmd" >&2; exit 2 ;;
esac
