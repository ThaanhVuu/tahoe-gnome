// SPDX-License-Identifier: GPL-3.0-or-later
//! Đọc, ghi và liệt kê preset (JSON).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use super::params::ParamError;
use super::values::{check_font_weight, Preset};

pub struct PresetDirs {
    pub builtin: PathBuf,
    pub user: PathBuf,
}

impl PresetDirs {
    pub fn system() -> Self {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
            });
        Self {
            builtin: PathBuf::from("/usr/share/tahoe-glass/presets"),
            user: config.join("tahoe-glass/presets"),
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum PresetError {
    #[error("Tên preset không hợp lệ: '{0}' (chỉ dùng chữ, số, dấu chấm, gạch ngang, gạch dưới)")]
    BadName(String),
    #[error("Không có preset '{0}'")]
    NotFound(String),
    #[error("File preset hỏng: {0}")]
    Parse(String),
    #[error("Preset có giá trị sai: {0}")]
    Param(#[from] ParamError),
    #[error("'{0}' là preset có sẵn, không xoá được")]
    BuiltIn(String),
    #[error("Không đọc/ghi được preset: {0}")]
    Io(#[from] std::io::Error),
}

fn check_name(name: &str) -> Result<(), PresetError> {
    let ok = !name.is_empty()
        && name != "."
        && name != ".."
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if ok {
        Ok(())
    } else {
        Err(PresetError::BadName(name.to_string()))
    }
}

/// Preset của người dùng thắng preset có sẵn cùng tên.
pub fn load(dirs: &PresetDirs, name: &str) -> Result<Preset, PresetError> {
    check_name(name)?;
    let file = format!("{name}.json");
    let path = [&dirs.user, &dirs.builtin]
        .into_iter()
        .map(|d| d.join(&file))
        .find(|p| p.is_file())
        .ok_or_else(|| PresetError::NotFound(name.to_string()))?;
    let raw: Preset =
        serde_json::from_str(&fs::read_to_string(path)?).map_err(|e| PresetError::Parse(e.to_string()))?;
    let font_weight = check_font_weight(i64::from(raw.font_weight))
        .ok_or_else(|| PresetError::Parse(format!("font_weight {} ngoài khoảng 100-900", raw.font_weight)))?;
    Ok(Preset { glass: raw.glass.normalized()?, bar: raw.bar.normalized()?, font_weight })
}

pub fn save(dirs: &PresetDirs, name: &str, preset: &Preset) -> Result<PathBuf, PresetError> {
    check_name(name)?;
    fs::create_dir_all(&dirs.user)?;
    let path = dirs.user.join(format!("{name}.json"));
    let json = serde_json::to_string_pretty(preset).map_err(|e| PresetError::Parse(e.to_string()))?;
    fs::write(&path, json + "\n")?;
    Ok(path)
}

fn names_in(dir: &std::path::Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let Ok(entries) = fs::read_dir(dir) else { return names };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "json") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.insert(stem.to_string());
            }
        }
    }
    names
}

/// Preset do người dùng lưu (những cái xoá được).
pub fn list_user(dirs: &PresetDirs) -> Vec<String> {
    names_in(&dirs.user).into_iter().collect()
}

/// Chỉ xoá preset của người dùng; preset có sẵn không đụng tới.
pub fn delete(dirs: &PresetDirs, name: &str) -> Result<(), PresetError> {
    check_name(name)?;
    let file = format!("{name}.json");
    let path = dirs.user.join(&file);
    if path.is_file() {
        fs::remove_file(path)?;
        Ok(())
    } else if dirs.builtin.join(&file).is_file() {
        Err(PresetError::BuiltIn(name.to_string()))
    } else {
        Err(PresetError::NotFound(name.to_string()))
    }
}

pub fn list(dirs: &PresetDirs) -> Vec<String> {
    let mut names = names_in(&dirs.builtin);
    names.extend(names_in(&dirs.user));
    names.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::params::Target;
    use std::fs;

    fn dirs() -> (tempfile::TempDir, PresetDirs) {
        let t = tempfile::tempdir().unwrap();
        let d = PresetDirs { builtin: t.path().join("builtin"), user: t.path().join("user") };
        fs::create_dir_all(&d.builtin).unwrap();
        (t, d)
    }

    fn shipped() -> PresetDirs {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/presets");
        PresetDirs { builtin: root, user: "/nonexistent/tahoe-glass".into() }
    }

    #[test]
    fn default_preset_file_loads_and_matches_table() {
        let p = load(&shipped(), "default").unwrap();
        // Kính trong: không mờ, không tint; chữ đọc được nhờ nén sáng nền.
        assert_eq!(p.glass.get("blur_radius"), 0.0);
        assert_eq!(p.glass.get("tint"), 0.0);
        assert_eq!(p.bar.get("tint"), 0.0);
        assert_eq!(p.glass.get("reach"), 36.0);
        assert_eq!(p.glass.get("brightness"), 0.75);
        assert_eq!(p.glass.get("contrast"), 0.7);
        assert_eq!(p.bar.get("blur_radius"), 0.5);
        assert_eq!(p.glass.tint_color, [0.12, 0.12, 0.15, 1.0]);
        assert_eq!(p.font_weight, 600);
    }

    #[test]
    fn every_shipped_preset_loads() {
        let d = shipped();
        let names = list(&d);
        assert!(names.contains(&"classic".to_string()) && names.contains(&"default".to_string()));
        for name in names {
            load(&d, &name).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        // "classic" là bộ khúc xạ gốc người dùng thích: thấu kính Snell, tán sắc mạnh.
        let classic = load(&d, "classic").unwrap();
        assert_eq!(classic.glass.get("refraction_style"), 1.0);
        assert_eq!(classic.glass.get("rgb_fringing"), 0.6);
    }

    #[test]
    fn roundtrip_save_load() {
        let (_t, d) = dirs();
        let mut p = Preset::defaults();
        p.values_mut(Target::Glass).set("reach", 42.0).unwrap();
        p.font_weight = 800;
        let path = save(&d, "mine", &p).unwrap();
        assert!(path.starts_with(&d.user));
        assert_eq!(load(&d, "mine").unwrap(), p);
    }

    #[test]
    fn user_preset_overrides_builtin() {
        let (_t, d) = dirs();
        let mut a = Preset::defaults();
        a.font_weight = 400;
        fs::write(d.builtin.join("x.json"), serde_json::to_string(&a).unwrap()).unwrap();
        let mut b = Preset::defaults();
        b.font_weight = 900;
        save(&d, "x", &b).unwrap();
        assert_eq!(load(&d, "x").unwrap().font_weight, 900);
        assert_eq!(list(&d), vec!["x".to_string()]);
    }

    #[test]
    fn corrupt_json_is_error_not_panic() {
        let (_t, d) = dirs();
        fs::write(d.builtin.join("bad.json"), "{ not json").unwrap();
        assert!(matches!(load(&d, "bad"), Err(PresetError::Parse(_))));
    }

    #[test]
    fn unknown_key_and_out_of_range_rejected() {
        let (_t, d) = dirs();
        fs::write(d.builtin.join("a.json"), r#"{"glass":{"params":{"edge_size":10}}}"#).unwrap();
        assert!(load(&d, "a").is_err());
        fs::write(d.builtin.join("b.json"), r#"{"glass":{"params":{"strength":9}}}"#).unwrap();
        assert!(load(&d, "b").is_err());
        fs::write(d.builtin.join("c.json"), r#"{"font_weight":5000}"#).unwrap();
        assert!(load(&d, "c").is_err());
        fs::write(d.builtin.join("e.json"), r#"{"surprise":1}"#).unwrap();
        assert!(load(&d, "e").is_err());
    }

    #[test]
    fn missing_params_filled_with_defaults() {
        let (_t, d) = dirs();
        fs::write(d.builtin.join("m.json"), r#"{"glass":{"params":{"reach":12}}}"#).unwrap();
        let p = load(&d, "m").unwrap();
        assert_eq!(p.glass.get("reach"), 12.0);
        assert_eq!(p.glass.get("strength"), 1.0);
        assert_eq!(p.bar, crate::core::values::PipelineValues::defaults());
        assert_eq!(p.font_weight, 600);
    }

    #[test]
    fn bad_preset_name_rejected() {
        let (_t, d) = dirs();
        let p = Preset::defaults();
        for n in ["../x", "a b", "", "a/b"] {
            assert!(matches!(save(&d, n, &p), Err(PresetError::BadName(_))), "{n}");
            assert!(matches!(load(&d, n), Err(PresetError::BadName(_))), "{n}");
        }
    }

    #[test]
    fn missing_preset_is_not_found() {
        let (_t, d) = dirs();
        assert!(matches!(load(&d, "nope"), Err(PresetError::NotFound(_))));
    }

    #[test]
    fn list_merges_sorted_unique() {
        let (_t, d) = dirs();
        let p = Preset::defaults();
        fs::write(d.builtin.join("b.json"), serde_json::to_string(&p).unwrap()).unwrap();
        fs::write(d.builtin.join("notes.txt"), "x").unwrap();
        save(&d, "a", &p).unwrap();
        save(&d, "b", &p).unwrap();
        assert_eq!(list(&d), vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn delete_removes_user_preset_only() {
        let (_t, d) = dirs();
        let p = Preset::defaults();
        fs::write(d.builtin.join("stock.json"), serde_json::to_string(&p).unwrap()).unwrap();
        save(&d, "mine", &p).unwrap();
        assert_eq!(list_user(&d), vec!["mine".to_string()]);

        delete(&d, "mine").unwrap();
        assert!(list_user(&d).is_empty());
        assert_eq!(list(&d), vec!["stock".to_string()]);

        assert!(matches!(delete(&d, "stock"), Err(PresetError::BuiltIn(_))));
        assert!(d.builtin.join("stock.json").exists());
        assert!(matches!(delete(&d, "nope"), Err(PresetError::NotFound(_))));
        assert!(matches!(delete(&d, "../x"), Err(PresetError::BadName(_))));
    }

    #[test]
    fn delete_user_copy_reveals_builtin_again() {
        let (_t, d) = dirs();
        let mut stock = Preset::defaults();
        stock.font_weight = 400;
        fs::write(d.builtin.join("x.json"), serde_json::to_string(&stock).unwrap()).unwrap();
        let mut mine = Preset::defaults();
        mine.font_weight = 900;
        save(&d, "x", &mine).unwrap();
        delete(&d, "x").unwrap();
        assert_eq!(load(&d, "x").unwrap().font_weight, 400);
    }
}
