// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme cho app GTK4/libadwaita: chúng chỉ nhận theme qua ~/.config/gtk-4.0.
//!
//! Mình sinh ra `gtk.css` và `gtk-dark.css`: mỗi file `@import` file cùng tên của theme rồi thêm
//! các luật riêng (data/gtk4-overrides.css). Đường dẫn ảnh trong CSS của theme được tính theo
//! vị trí file được import, nên không cần chép hay liên kết thư mục ảnh.

use std::fs;
use std::io;
#[cfg(test)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// Dòng đầu của file do mình sinh: nhờ nó mà biết file nào được phép ghi đè hay xoá.
pub const MARKER: &str = "/* tahoe-glass: file sinh tự động, `tahoe-glass revert` sẽ xoá. Đừng sửa tay. */";
/// Các file CSS mình sinh ra.
pub const GENERATED: [&str; 2] = ["gtk.css", "gtk-dark.css"];
/// Liên kết tượng trưng mà các bản trước tạo; nay chỉ còn việc dọn chúng.
const LEGACY_LINKS: [&str; 4] = ["gtk.css", "gtk-dark.css", "assets", "windows-assets"];
const OVERRIDES: &str = include_str!("../../../data/gtk4-overrides.css");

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

/// Thứ do mình tạo: file bắt đầu bằng `MARKER`, hoặc liên kết trỏ vào `themes_root` (bản cũ).
fn is_ours(paths: &Gtk4Paths, dest: &Path) -> bool {
    match fs::read_link(dest) {
        Ok(target) => target.starts_with(&paths.themes_root),
        Err(_) => fs::read_to_string(dest).is_ok_and(|text| text.starts_with(MARKER)),
    }
}

fn remove_legacy_links(paths: &Gtk4Paths) -> io::Result<()> {
    for name in LEGACY_LINKS {
        let dest = paths.config.join(name);
        if fs::read_link(&dest).is_ok_and(|target| target.starts_with(&paths.themes_root)) {
            fs::remove_file(dest)?;
        }
    }
    Ok(())
}

/// Sinh `gtk.css` và `gtk-dark.css` trong `~/.config/gtk-4.0`.
/// File sẵn có của người dùng được giữ nguyên; tên của chúng được trả về.
pub fn link(paths: &Gtk4Paths, theme: &str) -> io::Result<Vec<String>> {
    let source = paths.themes_root.join(theme).join("gtk-4.0");
    if !source.join("gtk.css").is_file() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("không thấy {}", source.display())));
    }
    fs::create_dir_all(&paths.config)?;
    remove_legacy_links(paths)?;
    let mut skipped = Vec::new();
    for name in GENERATED {
        let dest = paths.config.join(name);
        if dest.symlink_metadata().is_ok() && !is_ours(paths, &dest) {
            skipped.push(name.to_string());
            continue;
        }
        // @import phải đứng trước mọi luật khác, nếu không GTK bỏ qua nó.
        let css = format!("{MARKER}\n@import url(\"file://{}\");\n\n{OVERRIDES}", source.join(name).display());
        fs::write(dest, css)?;
    }
    Ok(skipped)
}

/// Xoá những gì `link` (kể cả của bản cũ) đã tạo. Không đụng file nào khác.
pub fn unlink(paths: &Gtk4Paths) -> io::Result<()> {
    remove_legacy_links(paths)?;
    for name in GENERATED {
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
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("gtk.css"), theme).unwrap();
            fs::write(d.join("gtk-dark.css"), theme).unwrap();
        }
        let paths = Gtk4Paths { themes_root: themes, config: t.path().join("config/gtk-4.0") };
        Dirs { _t: t, paths }
    }

    fn read(d: &Dirs, name: &str) -> String {
        fs::read_to_string(d.paths.config.join(name)).unwrap()
    }

    #[test]
    fn link_writes_css_that_imports_the_theme_and_adds_our_rules() {
        let d = dirs();
        assert!(link(&d.paths, "MacTahoe-Dark-solid").unwrap().is_empty());
        for name in GENERATED {
            let css = read(&d, name);
            assert!(css.starts_with(MARKER), "{name}");
            let import = format!("@import url(\"file://{}/MacTahoe-Dark-solid/gtk-4.0/{name}\");", d.paths.themes_root.display());
            assert!(css.contains(&import), "{name}: {css}");
            assert!(css.contains(".sidebar-pane"), "{name}");
            // Luật của mình phải đứng sau @import, nếu không GTK bỏ qua @import.
            assert!(css.find("@import").unwrap() < css.find(".sidebar-pane").unwrap());
            assert!(!d.paths.config.join(name).symlink_metadata().unwrap().file_type().is_symlink());
        }
    }

    #[test]
    fn link_again_switches_theme() {
        let d = dirs();
        link(&d.paths, "MacTahoe-Dark-solid").unwrap();
        assert!(link(&d.paths, "MacTahoe-Light-solid").unwrap().is_empty());
        assert!(read(&d, "gtk.css").contains("MacTahoe-Light-solid/gtk-4.0/gtk.css"));
        assert!(!read(&d, "gtk.css").contains("MacTahoe-Dark-solid"));
    }

    #[test]
    fn link_replaces_symlinks_left_by_older_versions() {
        let d = dirs();
        fs::create_dir_all(&d.paths.config).unwrap();
        let theme = d.paths.themes_root.join("MacTahoe-Dark-solid/gtk-4.0");
        symlink(theme.join("gtk.css"), d.paths.config.join("gtk.css")).unwrap();
        symlink(&theme, d.paths.config.join("assets")).unwrap();
        assert!(link(&d.paths, "MacTahoe-Dark-solid").unwrap().is_empty());
        assert!(read(&d, "gtk.css").starts_with(MARKER));
        // Liên kết cũ tới thư mục ảnh không còn cần (đường dẫn ảnh tính theo file được @import).
        assert!(d.paths.config.join("assets").symlink_metadata().is_err());
    }

    #[test]
    fn link_never_touches_the_users_own_files() {
        let d = dirs();
        fs::create_dir_all(&d.paths.config).unwrap();
        fs::write(d.paths.config.join("gtk.css"), "mine").unwrap();
        let skipped = link(&d.paths, "MacTahoe-Dark-solid").unwrap();
        assert_eq!(skipped, vec!["gtk.css".to_string()]);
        assert_eq!(read(&d, "gtk.css"), "mine");
        assert!(read(&d, "gtk-dark.css").starts_with(MARKER));
    }

    #[test]
    fn link_missing_theme_is_error_and_creates_nothing() {
        let d = dirs();
        assert!(link(&d.paths, "Nope").is_err());
        assert!(!d.paths.config.join("gtk.css").exists());
    }

    #[test]
    fn unlink_removes_only_what_we_made() {
        let d = dirs();
        fs::create_dir_all(&d.paths.config).unwrap();
        fs::write(d.paths.config.join("settings.ini"), "keep").unwrap();
        fs::write(d.paths.config.join("gtk-dark.css"), "mine").unwrap();
        let theme = d.paths.themes_root.join("MacTahoe-Dark-solid/gtk-4.0");
        symlink(&theme, d.paths.config.join("windows-assets")).unwrap();
        link(&d.paths, "MacTahoe-Dark-solid").unwrap();
        unlink(&d.paths).unwrap();
        assert!(!d.paths.config.join("gtk.css").exists());
        assert!(d.paths.config.join("windows-assets").symlink_metadata().is_err());
        assert_eq!(read(&d, "gtk-dark.css"), "mine");
        assert_eq!(read(&d, "settings.ini"), "keep");
    }

    #[test]
    fn unlink_without_config_dir_is_ok() {
        let d = dirs();
        unlink(&d.paths).unwrap();
    }
}
