#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Chụp ảnh giao diện trong một GNOME Shell thử, chạy ẩn, tách hẳn khỏi phiên đang dùng.
#
#   scripts/dev-shot.sh OUT.png
#
# Biến môi trường (đều tuỳ chọn):
#   PRE   lệnh chạy trước khi shell khởi động, trong hồ sơ cấu hình thử.
#         `tahoe-glass` ở đây là bản build trong app/target/debug.
#   JS    JavaScript chạy trong shell trước khi chụp. Mặc định: mở Quick Settings.
#   APP   lệnh mở một app trong shell thử (vd `nautilus`).
#   WAIT  số giây chờ sau JS/APP trước khi chụp (mặc định 3).
#   SIZE  cỡ màn hình ảo (mặc định 1600x900).
#
# Cách hoạt động: chép dconf thật sang một hồ sơ riêng trong thư mục tạm, dùng extension trong
# kho này (không phải bản đã cài), bật thêm extension `eyes` để shell thử cho phép chụp và chạy JS.
# Phiên thật không bị đụng tới: không ghi dconf thật, không bật unsafe mode ở phiên thật.
set -euo pipefail
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
out="$(realpath -m "${1:?cần đường dẫn file ảnh}")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

dconf dump / >"$work/real.dconf"
ext="$work/data/gnome-shell/extensions"
mkdir -p "$ext" "$work/cfg" "$work/bin"
cp -r "$repo/scripts/devshell/eyes@tahoe.dev" "$ext/"
mkdir -p "$ext/tahoe-glass@thanhvu.dev"
cp "$repo"/extension/* "$ext/tahoe-glass@thanhvu.dev/"
ln -s "$repo/app/target/debug/tahoe-glass" "$work/bin/tahoe-glass"
# Preset của kho đè lên preset của bản đã cài (thư mục người dùng được ưu tiên khi nạp).
mkdir -p "$work/cfg/tahoe-glass/presets"
cp "$repo"/data/presets/*.json "$work/cfg/tahoe-glass/presets/"

export XDG_CONFIG_HOME="$work/cfg" XDG_DATA_HOME="$work/data" XDG_STATE_HOME="$work/state"
export XDG_DATA_DIRS=/usr/local/share:/usr/share
export PATH="$work/bin:$PATH"
export OUT="$out" WORK="$work"
export PRE="${PRE:-}" APP="${APP:-}" WAIT="${WAIT:-3}" SIZE="${SIZE:-1600x900}"
export JS="${JS-Main.overview.hide(); Main.panel.statusArea.quickSettings.menu.open(); 1}"

dbus-run-session -- bash -c '
  call() { gdbus call --session --dest "$1" --object-path "$2" --method "$3" "${@:4}"; }
  dconf load / <"$WORK/real.dconf"
  dconf write /org/gnome/shell/disable-user-extensions false
  cur="$(dconf read /org/gnome/shell/enabled-extensions)"
  dconf write /org/gnome/shell/enabled-extensions "${cur%]}, \"eyes@tahoe.dev\"]"
  if [ -n "$PRE" ]; then bash -c "$PRE"; fi

  gnome-shell --headless --virtual-monitor "$SIZE" --wayland-display wl-tahoe-dev --no-x11 >"$WORK/shell.log" 2>&1 &
  shell=$!
  for _ in $(seq 1 60); do
    call org.gnome.Shell /org/gnome/Shell org.gnome.Shell.Eval 1 >/dev/null 2>&1 && break
    sleep 0.5
  done
  sleep 3
  app=""
  if [ -n "$APP" ]; then WAYLAND_DISPLAY=wl-tahoe-dev GDK_BACKEND=wayland setsid bash -c "$APP" >/dev/null 2>&1 & app=$!; sleep 3; fi
  if [ -n "$JS" ]; then call org.gnome.Shell /org/gnome/Shell org.gnome.Shell.Eval "$JS" >/dev/null; fi
  sleep "$WAIT"
  call org.gnome.Shell.Screenshot /org/gnome/Shell/Screenshot org.gnome.Shell.Screenshot.Screenshot false false "$OUT" >/dev/null
  grep -E "JS ERROR|Blur my Shell" "$WORK/shell.log" || true
  if [ -n "$app" ]; then kill -- -"$app" 2>/dev/null || true; fi
  kill "$shell"; wait "$shell" 2>/dev/null || true
' >"$work/session.log" 2>&1 </dev/null || true
grep -E "JS ERROR|Blur my Shell" "$work/session.log" | sort | uniq -c | head -10 || true

[ -s "$out" ] && echo "ảnh: $out" || { echo "không chụp được" >&2; exit 1; }
