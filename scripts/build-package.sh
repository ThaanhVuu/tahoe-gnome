#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build gói từ bản đã commit của kho này, ra một file tên gọn có phiên bản:
#   dist/tahoe-glass-<phiên bản>.r<số commit>.pkg.tar.zst   (vd tahoe-glass-0.1.0.r17.pkg.tar.zst)
# Chỉ giữ bản mới nhất trong dist/, kèm liên kết tahoe-glass-latest.pkg.tar.zst trỏ tới nó.
set -euo pipefail
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ -n "$(git -C "$repo" status --porcelain)" ]; then
    echo "Lưu ý: có thay đổi chưa commit; gói chỉ chứa những gì đã commit." >&2
fi
cp "$repo/PKGBUILD" "$work/"
(cd "$work" && TAHOE_GLASS_SRC="file://$repo" makepkg -f)
built="$(basename "$work"/tahoe-glass-git-*.pkg.tar.zst)"
# tahoe-glass-git-0.1.0.r17.g5f12f5d-1-x86_64.pkg.tar.zst -> 0.1.0.r17
version="$(sed -E 's/^tahoe-glass-git-(.*)\.g[0-9a-f]+-[0-9]+-[^-]+\.pkg\.tar\.zst$/\1/' <<<"$built")"
out="$repo/dist/tahoe-glass-$version.pkg.tar.zst"
mkdir -p "$repo/dist"
rm -f "$repo"/dist/tahoe-glass*.pkg.tar.zst
cp "$work/$built" "$out"
# Tên cố định trỏ tới bản mới nhất, để lệnh cài cũ không bị hỏng khi phiên bản đổi.
ln -sfn "$(basename "$out")" "$repo/dist/tahoe-glass-latest.pkg.tar.zst"
echo
echo "Xong: $out"
echo "Tên đầy đủ của makepkg: $built"
echo "Cài:  sudo pacman -U $repo/dist/tahoe-glass-latest.pkg.tar.zst"
