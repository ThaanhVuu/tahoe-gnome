# Maintainer: thanhvu
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Local test build from a checkout:
#   TAHOE_GLASS_SRC="file://$PWD" makepkg -f
pkgname=tahoe-glass-git
pkgver=0.1.0.r0.g0000000
pkgrel=1
pkgdesc="macOS Tahoe style liquid glass look for GNOME Shell, with a tuning app"
arch=('x86_64')
url="https://github.com/CHANGE-ME/tahoe-glass"
license=('GPL-3.0-or-later')
depends=(
  'gtk4' 'libadwaita' 'gnome-shell' 'dconf' 'gnome-shell-extensions'
  'gnome-shell-extension-blur-my-shell>=78'
  'gnome-shell-extension-dash-to-dock'
  'mactahoe-gtk-theme' 'mactahoe-icon-theme'
)
makedepends=('cargo' 'git')
provides=('tahoe-glass')
conflicts=('tahoe-glass')
source=("tahoe-glass::git+${TAHOE_GLASS_SRC:-$url.git}")
sha256sums=('SKIP')

pkgver() {
  cd tahoe-glass
  printf '0.1.0.r%s.g%s' "$(git rev-list --count HEAD)" "$(git rev-parse --short=7 HEAD)"
}

prepare() {
  cd tahoe-glass/app
  export RUSTUP_TOOLCHAIN=stable
  cargo fetch --locked --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
  cd tahoe-glass/app
  export RUSTUP_TOOLCHAIN=stable CARGO_TARGET_DIR=target
  cargo build --frozen --release
}

check() {
  cd tahoe-glass/app
  export RUSTUP_TOOLCHAIN=stable CARGO_TARGET_DIR=target
  cargo test --frozen --release
}

package() {
  cd tahoe-glass
  local ext="$pkgdir/usr/share/gnome-shell/extensions/tahoe-glass@thanhvu.dev"
  install -Dm755 app/target/release/tahoe-glass "$pkgdir/usr/bin/tahoe-glass"
  install -Dm644 -t "$ext" extension/metadata.json extension/extension.js extension/stylesheet.css
  install -Dm644 -t "$pkgdir/usr/share/glib-2.0/schemas" data/org.gnome.shell.extensions.tahoe-glass.gschema.xml
  install -Dm644 -t "$pkgdir/usr/share/tahoe-glass/presets" data/presets/*.json
  install -Dm644 -t "$pkgdir/usr/share/applications" data/dev.thanhvu.TahoeGlass.desktop
  install -Dm644 -t "$pkgdir/usr/share/icons/hicolor/scalable/apps" data/dev.thanhvu.TahoeGlass.svg
  install -Dm644 -t "$pkgdir/usr/share/licenses/$pkgname" LICENSE
}
