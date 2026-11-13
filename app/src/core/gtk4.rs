// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme cho app GTK4/libadwaita: chúng chỉ nhận theme qua ~/.config/gtk-4.0.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// Những mục trong `gtk-4.0` của theme được liên kết vào thư mục cấu hình.
/// `windows-assets` chứa ảnh nút cửa sổ mà `gtk.css` tham chiếu.
pub const LINKED: [&str; 4] = ["gtk.css", "gtk-dark.css", "assets", "windows-assets"];

pub struct Gtk4Paths {
    /// Nơi cài theme, vd `/usr/share/themes`.
    pub themes_root: PathBuf,
    /// `~/.config/gtk-4.0`.
    pub config: PathBuf,
}

impl Gtk4Paths {
    pub fn system() -> Self {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
        Self { themes_root: PathBuf::from("/usr/share/themes"), config: config.join("gtk-4.0") }
    }
}

/// Liên kết tượng trưng do mình tạo: trỏ vào trong `themes_root`.
fn is_ours(paths: &Gtk4Paths, dest: &Path) -> bool {
    fs::read_link(dest).is_ok_and(|target| target.starts_with(&paths.themes_root))
}

/// Trỏ các mục trong `LINKED` của `~/.config/gtk-4.0` vào theme.
/// File sẵn có của người dùng được giữ nguyên; tên của chúng được trả về.
pub fn link(paths: &Gtk4Paths, theme: &str) -> io::Result<Vec<String>> {
    let source = paths.themes_root.join(theme).join("gtk-4.0");
    if !source.join("gtk.css").is_file() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("không thấy {}", source.display())));
    }
    fs::create_dir_all(&paths.config)?;
    let mut skipped = Vec::new();
    for name in LINKED {
        let dest = paths.config.join(name);
        if is_ours(paths, &dest) {
            fs::remove_file(&dest)?;
        } else if dest.symlink_metadata().is_ok() {
            skipped.push(name.to_string());
            continue;
        }
        // Theme không có mục này thì bỏ qua, không để lại liên kết hỏng.
        if source.join(name).exists() {
            symlink(source.join(name), &dest)?;
        }
    }
    Ok(skipped)
}

/// Gỡ các liên kết do `link` tạo. Không đụng file nào khác.
pub fn unlink(paths: &Gtk4Paths) -> io::Result<()> {
    for name in LINKED {
        let dest = paths.config.join(name);
        if is_ours(paths, &dest) {
            fs::remove_file(dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Dirs {
        _t: tempfile::TempDir,
        paths: Gtk4Paths,
    }

    fn dirs() -> Dirs {
        let t = tempfile::tempdir().unwrap();
        let themes = t.path().join("themes");
        for theme in ["MacTahoe-Dark-solid", "MacTahoe-Light-solid"] {
            let d = themes.join(theme).join("gtk-4.0");
            fs::create_dir_all(d.join("assets")).unwrap();
            fs::write(d.join("gtk.css"), theme).unwrap();
            fs::write(d.join("gtk-dark.css"), theme).unwrap();
        }
        let paths = Gtk4Paths { themes_root: themes, config: t.path().join("config/gtk-4.0") };
        Dirs { _t: t, paths }
    }

    #[test]
    fn link_creates_three_symlinks_into_the_theme() {
        let d = dirs();
        assert!(link(&d.paths, "MacTahoe-Dark-solid").unwrap().is_empty());
        for name in ["gtk.css", "gtk-dark.css", "assets"] {
            let dest = d.paths.config.join(name);
            assert!(dest.symlink_metadata().unwrap().file_type().is_symlink(), "{name}");
        }
        assert_eq!(fs::read_to_string(d.paths.config.join("gtk.css")).unwrap(), "MacTahoe-Dark-solid");
    }

    #[test]
    fn link_includes_windows_assets_and_skips_what_the_theme_lacks() {
        // gtk.css của theme lấy ảnh nút cửa sổ từ windows-assets/: thiếu liên kết này thì nút vô hình.
        let d = dirs();
        let dark = d.paths.themes_root.join("MacTahoe-Dark-solid/gtk-4.0");
        fs::create_dir_all(dark.join("windows-assets")).unwrap();
        assert!(LINKED.contains(&"windows-assets"));
        link(&d.paths, "MacTahoe-Dark-solid").unwrap();
        assert!(d.paths.config.join("windows-assets").is_dir());

        // Theme Light trong test không có windows-assets: không được để lại liên kết hỏng.
        link(&d.paths, "MacTahoe-Light-solid").unwrap();
        assert!(d.paths.config.join("windows-assets").symlink_metadata().is_err());
        assert!(d.paths.config.join("assets").is_dir());
    }

    #[test]
    fn link_again_switches_theme() {
        let d = dirs();
        link(&d.paths, "MacTahoe-Dark-solid").unwrap();
        assert!(link(&d.paths, "MacTahoe-Light-solid").unwrap().is_empty());
        assert_eq!(fs::read_to_string(d.paths.config.join("gtk.css")).unwrap(), "MacTahoe-Light-solid");
    }

    #[test]
    fn link_never_touches_the_users_own_files() {
        let d = dirs();
        fs::create_dir_all(&d.paths.config).unwrap();
        fs::write(d.paths.config.join("gtk.css"), "mine").unwrap();
        let skipped = link(&d.paths, "MacTahoe-Dark-solid").unwrap();
        assert_eq!(skipped, vec!["gtk.css".to_string()]);
        assert_eq!(fs::read_to_string(d.paths.config.join("gtk.css")).unwrap(), "mine");
        assert!(d.paths.config.join("gtk-dark.css").exists());
    }

    #[test]
    fn link_missing_theme_is_error_and_creates_nothing() {
        let d = dirs();
        assert!(link(&d.paths, "Nope").is_err());
        assert!(!d.paths.config.join("gtk.css").exists());
    }

    #[test]
    fn unlink_removes_only_our_symlinks() {
        let d = dirs();
        fs::create_dir_all(&d.paths.config).unwrap();
        fs::write(d.paths.config.join("settings.ini"), "keep").unwrap();
        fs::write(d.paths.config.join("gtk-dark.css"), "mine").unwrap();
        link(&d.paths, "MacTahoe-Dark-solid").unwrap();
        unlink(&d.paths).unwrap();
        assert!(!d.paths.config.join("gtk.css").exists());
        assert!(!d.paths.config.join("assets").exists());
        assert_eq!(fs::read_to_string(d.paths.config.join("gtk-dark.css")).unwrap(), "mine");
        assert_eq!(fs::read_to_string(d.paths.config.join("settings.ini")).unwrap(), "keep");
    }

    #[test]
    fn unlink_without_config_dir_is_ok() {
        let d = dirs();
        unlink(&d.paths).unwrap();
    }
}
