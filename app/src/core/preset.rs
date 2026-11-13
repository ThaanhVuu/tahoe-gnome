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

pub fn list(dirs: &PresetDirs) -> Vec<String> {
    let mut names = BTreeSet::new();
    for dir in [&dirs.builtin, &dirs.user] {
        let Ok(entries) = fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "json") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    names.insert(stem.to_string());
                }
            }
        }
    }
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
        assert_eq!(p.glass.get("reach"), 36.0);
        assert_eq!(p.glass.get("brightness"), 0.95);
        assert_eq!(p.bar.get("blur_radius"), 2.0);
        assert_eq!(p.bar.get("saturation"), 1.1);
        assert_eq!(p.glass.tint_color, [0.12, 0.12, 0.15, 1.0]);
        assert_eq!(p.font_weight, 600);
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
}
