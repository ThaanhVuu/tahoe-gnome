# Tahoe Glass

A macOS Tahoe style "liquid glass" look for GNOME Shell, with an app to tune it.

Tahoe Glass does not draw the glass itself. It configures
[Blur my Shell](https://github.com/aunetx/blur-my-shell) (version 78 or newer,
which ships the refraction effect), adds a small CSS-only extension for the
Quick Settings shapes, and gives you sliders for every parameter.

Status: 0.1, tested on GNOME Shell 51 only. Dark style is tuned; Light works
but is not polished yet.

## Install (Arch, AUR)

```bash
paru -S tahoe-glass-git
```

This pulls in Blur my Shell, Dash to Dock, the MacTahoe GTK/Shell theme and
icon theme.

## Use

```bash
tahoe-glass apply     # turn the look on (saves your current settings first)
tahoe-glass           # open the tuning window
tahoe-glass revert    # go back to exactly what you had before
```

Log out and back in after the first `apply`: GNOME on Wayland only loads newly
installed extensions at login.

Command line:

```bash
tahoe-glass show
tahoe-glass set glass reach 50
tahoe-glass set bar tint_color "(0.1, 0.1, 0.12, 1)"
tahoe-glass weight semibold
tahoe-glass preset save mine
tahoe-glass preset load mine
tahoe-glass preset delete mine
```

`glass` is popups and Quick Settings; `bar` is the top bar and the dock.

## What `apply` changes

Enabled extensions, GTK/icon/Shell theme, Blur my Shell settings (two pipelines
of its own, `pipeline_tahoe_glass` and `pipeline_tahoe_bar`; your other
pipelines are left alone). Everything it touches is saved to
`~/.local/state/tahoe-glass/before.json` first, and `revert` restores it.

## Fonts

SF Pro is not included (Apple's license does not allow it). Any font with
several weights works with `tahoe-glass weight`.

## Build from source

```bash
cd app && cargo build --release
```

Needs GTK 4.10+, libadwaita 1.5+.

## License

GPL-3.0-or-later. The glass effect belongs to Blur my Shell and its authors.
