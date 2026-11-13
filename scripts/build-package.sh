#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build gói từ bản đã commit của kho này, ra một file tên cố định:
#   dist/tahoe-glass.pkg.tar.zst
# Cài:  sudo pacman -U dist/tahoe-glass.pkg.tar.zst
set -euo pipefail
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ -n "$(git -C "$repo" status --porcelain)" ]; then
    echo "Lưu ý: có thay đổi chưa commit; gói chỉ chứa những gì đã commit." >&2
fi
cp "$repo/PKGBUILD" "$work/"
(cd "$work" && TAHOE_GLASS_SRC="file://$repo" makepkg -f)
mkdir -p "$repo/dist"
cp "$work"/tahoe-glass-git-*.pkg.tar.zst "$repo/dist/tahoe-glass.pkg.tar.zst"
echo
echo "Xong: $repo/dist/tahoe-glass.pkg.tar.zst"
echo "Bản: $(basename "$work"/tahoe-glass-git-*.pkg.tar.zst)"
