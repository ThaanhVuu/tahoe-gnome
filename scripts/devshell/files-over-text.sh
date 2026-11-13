#!/usr/bin/env bash
# Chụp Files nằm đè lên một cửa sổ đầy chữ: kiểm sidebar kính với nền rối.
#   scripts/devshell/files-over-text.sh OUT.png
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
readme="$(realpath "$here/../../README.md")"
PRE="${PRE:-tahoe-glass apply}" WAIT=4 \
APP="kgx -- bash -c 'cat $readme; sleep 60' & sleep 3; nautilus" \
JS="Main.overview.hide(); for (const a of global.get_window_actors()) { const m = a.meta_window; if (m.get_wm_class() !== 'org.gnome.Nautilus') continue; m.unmaximize(); imports.gi.GLib.timeout_add(0, 500, () => { m.move_resize_frame(true, 260, 120, 900, 600); m.activate(global.get_current_time()); return false; }); } 1" \
exec "$here/../dev-shot.sh" "$@"
