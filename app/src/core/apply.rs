// SPDX-License-Identifier: GPL-3.0-or-later
//! Áp dụng giao diện và hoàn tác. Trạng thái cũ luôn được lưu trước khi đổi.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::params::Target;
use super::pipelines::{self, pipeline_id, PipelineError};
use super::store::{parse_string_list, print_string_list, Store, StoreError, DISABLED_KEY, ENABLED_KEY};
use super::values::{PipelineValues, Preset};

pub const BMS: &str = "/org/gnome/shell/extensions/blur-my-shell/";
const BMS_SCHEMA: &str = "org.gnome.shell.extensions.blur-my-shell";
pub const OWN_DIR: &str = "/org/gnome/shell/extensions/tahoe-glass/";
pub const FONT_WEIGHT_KEY: &str = "/org/gnome/shell/extensions/tahoe-glass/font-weight";
pub const SHELL_THEME_KEY: &str = "/org/gnome/shell/extensions/user-theme/name";
pub const USER_EXT_OFF_KEY: &str = "/org/gnome/shell/disable-user-extensions";
pub const BUTTON_LAYOUT_KEY: &str = "/org/gnome/desktop/wm/preferences/button-layout";
const DOCK: &str = "/org/gnome/shell/extensions/dash-to-dock/";
/// App id của Files, app duy nhất có sidebar kính ở bản này.
const FILES_APP_ID: &str = "org.gnome.Nautilus";
const INTERFACE: &str = "/org/gnome/desktop/interface/";

pub const EXT_UUIDS: [&str; 4] = [
    "user-theme@gnome-shell-extensions.gcampax.github.com",
    "blur-my-shell@aunetx",
    "dash-to-dock@micxgx.gmail.com",
    "tahoe-glass@thanhvu.dev",
];
/// Gói pacman cung cấp từng extension, cùng thứ tự với `EXT_UUIDS`.
const EXT_PACKAGES: [&str; 4] = [
    "gnome-shell-extensions",
    "gnome-shell-extension-blur-my-shell",
    "gnome-shell-extension-dash-to-dock",
    "tahoe-glass",
];

// Gói AUR mactahoe-gtk-theme chỉ cài bản "solid".
const THEME_DARK: &str = "MacTahoe-Dark-solid";
const THEME_LIGHT: &str = "MacTahoe-Light-solid";
const ICON_THEME: &str = "MacTahoe";

/// Thư mục dconf được lưu và khôi phục nguyên khối.
const SAVED_DIRS: [&str; 3] = [BMS, DOCK, OWN_DIR];

fn saved_keys() -> Vec<String> {
    let mut keys = vec![
        ENABLED_KEY.to_string(),
        DISABLED_KEY.to_string(),
        USER_EXT_OFF_KEY.to_string(),
        SHELL_THEME_KEY.to_string(),
        BUTTON_LAYOUT_KEY.to_string(),
    ];
    keys.extend(["gtk-theme", "icon-theme", "cursor-theme", "font-name"].map(|k| format!("{INTERFACE}{k}")));
    keys
}

#[derive(thiserror::Error, Debug)]
pub enum ApplyError {
    #[error("Thiếu gói: {}. Cài rồi chạy lại.", .0.join(", "))]
    MissingExtensions(Vec<String>),
    #[error("Chưa có gì để hoàn tác (chưa từng chạy apply)")]
    NothingToRevert,
    #[error("Chưa áp dụng giao diện. Chạy `tahoe-glass apply` trước.")]
    NotApplied,
    #[error("{0}")]
    Store(#[from] StoreError),
    #[error("{0}")]
    Pipeline(#[from] PipelineError),
    #[error("Không đọc/ghi được file trạng thái: {0}")]
    State(String),
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    /// `None` nghĩa là khoá chưa được đặt; hoàn tác sẽ `reset` nó.
    keys: BTreeMap<String, Option<String>>,
    dirs: BTreeMap<String, String>,
}

pub fn default_state_file() -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"));
    base.join("tahoe-glass/before.json")
}

fn missing_packages(store: &dyn Store) -> Vec<String> {
    EXT_UUIDS
        .iter()
        .zip(EXT_PACKAGES)
        .filter(|(uuid, _)| !store.extension_installed(uuid))
        .map(|(_, pkg)| pkg.to_string())
        .collect()
}

/// Những điều khiến chỉnh sửa "không có tác dụng".
pub fn warnings(store: &dyn Store) -> Vec<String> {
    let mut out: Vec<String> =
        missing_packages(store).into_iter().map(|pkg| format!("Chưa cài gói {pkg}.")).collect();
    let stored = store.read(&format!("{BMS}pipelines")).ok().flatten();
    if stored.and_then(|t| pipelines::parse(&t).ok()).is_some_and(|all| pipelines::pipeline(&all, "pipeline_default").is_none()) {
        out.push(
            "Cấu hình Blur my Shell thiếu pipeline_default nên nó đang bỏ qua mọi thông số kính. \
             Bấm Áp dụng (hoặc chạy một lệnh `tahoe-glass set`) để sửa."
                .to_string(),
        );
    }
    if store.read(USER_EXT_OFF_KEY).ok().flatten().as_deref() == Some("true") {
        out.push(
            "GNOME đang tắt mọi extension (disable-user-extensions = true, thường do shell vừa crash). \
             Chạy `tahoe-glass apply` để bật lại."
                .to_string(),
        );
    }
    out
}

/// Theme hợp với chế độ sáng/tối hiện tại của hệ thống.
pub fn theme_name(store: &dyn Store) -> &'static str {
    if store.prefers_dark() {
        THEME_DARK
    } else {
        THEME_LIGHT
    }
}

/// Danh sách pipeline hiện có, luôn kèm các pipeline mặc định của Blur my Shell.
/// Khoá chưa đặt (máy mới) thì bắt đầu từ mặc định của schema, không phải từ rỗng.
fn all_pipelines(store: &dyn Store) -> Result<glib::Variant, ApplyError> {
    let defaults = match store.schema_default(BMS_SCHEMA, "pipelines") {
        Some(text) => Some(pipelines::parse(&text)?),
        None => None,
    };
    let all = match store.read(&format!("{BMS}pipelines"))? {
        Some(text) => pipelines::parse(&text)?,
        None => defaults.clone().unwrap_or(pipelines::parse("")?),
    };
    Ok(match defaults {
        Some(defaults) => pipelines::with_defaults(&all, &defaults),
        None => all,
    })
}

pub fn read_values(store: &dyn Store, t: Target) -> Result<PipelineValues, ApplyError> {
    pipelines::read(&all_pipelines(store)?, t).ok_or(ApplyError::NotApplied)
}

/// Chỉ ghi khoá `pipelines` của Blur my Shell.
pub fn write_values(store: &dyn Store, t: Target, values: &PipelineValues) -> Result<(), ApplyError> {
    let all = pipelines::upsert(&all_pipelines(store)?, t, values);
    store.write(&format!("{BMS}pipelines"), &pipelines::print(&all))?;
    Ok(())
}

fn save_snapshot(store: &dyn Store, state_file: &Path) -> Result<(), ApplyError> {
    let mut snap = Snapshot { keys: BTreeMap::new(), dirs: BTreeMap::new() };
    for key in saved_keys() {
        let value = store.read(&key)?;
        snap.keys.insert(key, value);
    }
    for dir in SAVED_DIRS {
        snap.dirs.insert(dir.to_string(), store.dump(dir)?);
    }
    let io = |e: std::io::Error| ApplyError::State(e.to_string());
    if let Some(parent) = state_file.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    let json = serde_json::to_string_pretty(&snap).map_err(|e| ApplyError::State(e.to_string()))?;
    fs::write(state_file, json).map_err(io)
}

pub fn apply(store: &dyn Store, state_file: &Path, preset: &Preset) -> Result<(), ApplyError> {
    let missing = missing_packages(store);
    if !missing.is_empty() {
        return Err(ApplyError::MissingExtensions(missing));
    }
    // Đọc và kiểm pipelines trước, để lỗi dữ liệu không để lại trạng thái dở dang.
    let mut all = all_pipelines(store)?;
    if !state_file.exists() {
        save_snapshot(store, state_file)?;
    }

    store.write(USER_EXT_OFF_KEY, "false")?;
    for uuid in EXT_UUIDS {
        store.enable_extension(uuid)?;
    }

    let theme = theme_name(store);
    store.write(&format!("{INTERFACE}gtk-theme"), &format!("'{theme}'"))?;
    store.write(&format!("{INTERFACE}icon-theme"), &format!("'{ICON_THEME}'"))?;
    store.write(SHELL_THEME_KEY, &format!("'{theme}'"))?;

    for t in Target::ALL {
        all = pipelines::upsert(&all, t, preset.values(t));
    }
    all = pipelines::upsert_window(&all);
    store.write(&format!("{BMS}pipelines"), &pipelines::print(&all))?;
    for (component, target) in [("popup", Target::Glass), ("panel", Target::Bar), ("dash-to-dock", Target::Bar)] {
        store.write(&format!("{BMS}{component}/pipeline"), &format!("'{}'", pipeline_id(target)))?;
        store.write(&format!("{BMS}{component}/blur"), "true")?;
    }
    // Mặc định Blur my Shell làm mờ HÌNH NỀN cho bar và dock ("static blur"), nên chúng
    // trông đặc và không đổi theo thứ nằm phía sau. Tắt đi để có kính thật.
    store.write(&format!("{BMS}panel/static-blur"), "false")?;
    store.write(&format!("{BMS}dash-to-dock/static-blur"), "false")?;
    store.write(&format!("{BMS}panel/override-background"), "true")?;
    store.write(&format!("{BMS}panel/force-light-text"), "true")?;
    store.write(&format!("{BMS}panel/style-panel"), "0")?;
    store.write(&format!("{BMS}dash-to-dock/style-dash-to-dock"), "0")?;
    store.write(&format!("{BMS}popup/style-popup"), "0")?;

    // Sidebar kính của Files (CSS ở data/gtk4-overrides.css): cửa sổ tự trong suốt ở vùng sidebar,
    // Blur my Shell chỉ cần làm mờ phía sau, không được tự làm cả cửa sổ trong đi (opacity 255).
    let whitelist_key = format!("{BMS}applications/whitelist");
    let mut whitelist = store.read(&whitelist_key)?.map(|t| parse_string_list(&whitelist_key, &t)).transpose()?.unwrap_or_default();
    if !whitelist.iter().any(|app| app == FILES_APP_ID) {
        whitelist.push(FILES_APP_ID.to_string());
    }
    store.write(&whitelist_key, &print_string_list(&whitelist))?;
    store.write(&format!("{BMS}applications/blur"), "true")?;
    store.write(&format!("{BMS}applications/opacity"), "255")?;
    store.write(&format!("{BMS}applications/dynamic-opacity"), "false")?;
    store.write(&format!("{BMS}applications/pipeline"), &format!("'{}'", pipelines::WINDOW_PIPELINE_ID))?;
    // Khớp với bo góc 33px của Control Center trong extension/stylesheet.css.
    store.write(&format!("{BMS}popup/quick-settings-corner-radius"), "33")?;
    store.write(FONT_WEIGHT_KEY, &preset.font_weight.to_string())?;

    // Đủ ba nút cửa sổ, đặt bên phải.
    store.write(BUTTON_LAYOUT_KEY, "'appmenu:minimize,maximize,close'")?;
    // Dock không tự vẽ nền, để kính của Blur my Shell hiện ra.
    store.write(&format!("{DOCK}transparency-mode"), "'FIXED'")?;
    store.write(&format!("{DOCK}background-opacity"), "0.0")?;
    Ok(())
}

/// Nạp một preset vào giao diện đang bật: chỉ ghi hai pipeline và độ đậm chữ.
pub fn write_preset(store: &dyn Store, preset: &Preset) -> Result<(), ApplyError> {
    let mut all = all_pipelines(store)?;
    if Target::ALL.into_iter().any(|t| pipelines::read(&all, t).is_none()) {
        return Err(ApplyError::NotApplied);
    }
    for t in Target::ALL {
        all = pipelines::upsert(&all, t, preset.values(t));
    }
    store.write(&format!("{BMS}pipelines"), &pipelines::print(&all))?;
    store.write(FONT_WEIGHT_KEY, &preset.font_weight.to_string())?;
    Ok(())
}

pub fn revert(store: &dyn Store, state_file: &Path) -> Result<(), ApplyError> {
    if !state_file.is_file() {
        return Err(ApplyError::NothingToRevert);
    }
    let io = |e: std::io::Error| ApplyError::State(e.to_string());
    let snap: Snapshot = serde_json::from_str(&fs::read_to_string(state_file).map_err(io)?)
        .map_err(|e| ApplyError::State(e.to_string()))?;
    for (dir, dump) in &snap.dirs {
        store.load(dir, dump)?;
    }
    for (key, value) in &snap.keys {
        match value {
            Some(v) => store.write(key, v)?,
            None => store.reset(key)?,
        }
    }
    fs::rename(state_file, state_file.with_extension("json.reverted")).map_err(io)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::store::FakeStore;
    use std::collections::BTreeMap;

    fn ready_store() -> FakeStore {
        let s = FakeStore::default();
        for uuid in EXT_UUIDS {
            s.installed.borrow_mut().insert(uuid.to_string());
        }
        s.dark.set(true);
        s.write("/org/gnome/desktop/interface/gtk-theme", "'Adwaita'").unwrap();
        s.write(ENABLED_KEY, "['other@x']").unwrap();
        s.write(&format!("{BMS}panel/blur"), "false").unwrap();
        s.write(&format!("{BMS}pipelines"), "{'pipeline_default': {'name': <'Default'>, 'effects': <@av []>}}").unwrap();
        s.log.borrow_mut().clear();
        s
    }

    fn snapshot_of(s: &FakeStore) -> BTreeMap<String, String> {
        s.values.borrow().clone()
    }

    fn state() -> (tempfile::TempDir, std::path::PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("state/before.json");
        (t, p)
    }

    #[test]
    fn apply_saves_state_before_any_write() {
        let (s, (_t, file)) = (ready_store(), state());
        apply(&s, &file, &Preset::defaults()).unwrap();
        let saved = std::fs::read_to_string(&file).unwrap();
        assert!(saved.contains("Adwaita"), "{saved}");
        assert!(saved.contains("other@x"));
        assert!(!saved.contains("pipeline_tahoe_glass"));
        assert!(!saved.contains("MacTahoe"));
    }

    #[test]
    fn apply_then_revert_restores_every_key_and_dir() {
        let (s, (_t, file)) = (ready_store(), state());
        let before = snapshot_of(&s);
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_ne!(snapshot_of(&s), before);
        revert(&s, &file).unwrap();
        assert_eq!(snapshot_of(&s), before);
        assert!(!file.exists());
        assert!(file.with_extension("json.reverted").exists());
    }

    #[test]
    fn apply_twice_keeps_first_snapshot() {
        let (s, (_t, file)) = (ready_store(), state());
        let before = snapshot_of(&s);
        apply(&s, &file, &Preset::defaults()).unwrap();
        let first = std::fs::read_to_string(&file).unwrap();
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), first);
        revert(&s, &file).unwrap();
        assert_eq!(snapshot_of(&s), before);
    }

    #[test]
    fn revert_without_snapshot_is_nothing_to_revert() {
        let (s, (_t, file)) = (ready_store(), state());
        assert!(matches!(revert(&s, &file), Err(ApplyError::NothingToRevert)));
        assert!(s.log.borrow().is_empty());
    }

    #[test]
    fn apply_with_missing_extension_writes_nothing() {
        let (s, (_t, file)) = (ready_store(), state());
        s.installed.borrow_mut().remove("blur-my-shell@aunetx");
        let before = snapshot_of(&s);
        match apply(&s, &file, &Preset::defaults()) {
            Err(ApplyError::MissingExtensions(pkgs)) => {
                assert_eq!(pkgs, vec!["gnome-shell-extension-blur-my-shell".to_string()])
            }
            other => panic!("unexpected: {other:?}"),
        }
        assert_eq!(snapshot_of(&s), before);
        assert!(!file.exists());
    }

    #[test]
    fn apply_sets_pipelines_and_component_keys() {
        let (s, (_t, file)) = (ready_store(), state());
        let mut preset = Preset::defaults();
        preset.glass.set("reach", 36.0).unwrap();
        preset.font_weight = 700;
        apply(&s, &file, &preset).unwrap();
        let get = |k: &str| s.read(&format!("{BMS}{k}")).unwrap();
        assert_eq!(get("popup/pipeline").as_deref(), Some("'pipeline_tahoe_glass'"));
        assert_eq!(get("panel/pipeline").as_deref(), Some("'pipeline_tahoe_bar'"));
        assert_eq!(get("dash-to-dock/pipeline").as_deref(), Some("'pipeline_tahoe_bar'"));
        assert_eq!(get("popup/style-popup").as_deref(), Some("0"));
        assert_eq!(get("popup/quick-settings-corner-radius").as_deref(), Some("33"));
        for c in ["popup", "panel", "dash-to-dock"] {
            assert_eq!(get(&format!("{c}/blur")).as_deref(), Some("true"));
        }
        assert!(get("pipelines").unwrap().contains("pipeline_default"));
        assert_eq!(read_values(&s, Target::Glass).unwrap().get("reach"), 36.0);
        assert_eq!(s.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("700"));
        let enabled = s.enabled_extensions().unwrap();
        assert_eq!(enabled.len(), 5);
        assert!(EXT_UUIDS.iter().all(|u| enabled.iter().any(|e| e == u)));
    }

    #[test]
    fn apply_picks_theme_by_color_scheme() {
        let (s, (_t, file)) = (ready_store(), state());
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(s.read("/org/gnome/desktop/interface/gtk-theme").unwrap().as_deref(), Some("'MacTahoe-Dark-solid'"));
        assert_eq!(s.read(SHELL_THEME_KEY).unwrap().as_deref(), Some("'MacTahoe-Dark-solid'"));
        assert_eq!(s.read("/org/gnome/desktop/interface/icon-theme").unwrap().as_deref(), Some("'MacTahoe'"));

        let (s, (_t, file)) = (ready_store(), state());
        s.dark.set(false);
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(s.read(SHELL_THEME_KEY).unwrap().as_deref(), Some("'MacTahoe-Light-solid'"));
    }

    #[test]
    fn apply_picks_dark_when_dark_is_only_the_distro_default() {
        // CachyOS đặt prefer-dark làm mặc định: khoá không có trong dconf của người dùng.
        let (s, (_t, file)) = (ready_store(), state());
        assert_eq!(s.read("/org/gnome/desktop/interface/color-scheme").unwrap(), None);
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(s.read(SHELL_THEME_KEY).unwrap().as_deref(), Some("'MacTahoe-Dark-solid'"));
        assert_eq!(theme_name(&s), "MacTahoe-Dark-solid");
    }

    #[test]
    fn apply_sets_window_buttons_and_clear_dock_and_revert_restores() {
        let (s, (_t, file)) = (ready_store(), state());
        s.write(BUTTON_LAYOUT_KEY, "'appmenu:close'").unwrap();
        let before = snapshot_of(&s);
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(s.read(BUTTON_LAYOUT_KEY).unwrap().as_deref(), Some("'appmenu:minimize,maximize,close'"));
        // Kính phải làm mờ thứ nằm sau bar/dock, không phải hình nền.
        let bms = |k: &str| s.read(&format!("{BMS}{k}")).unwrap();
        assert_eq!(bms("panel/static-blur").as_deref(), Some("false"));
        assert_eq!(bms("dash-to-dock/static-blur").as_deref(), Some("false"));
        assert_eq!(bms("panel/override-background").as_deref(), Some("true"));
        assert_eq!(bms("panel/force-light-text").as_deref(), Some("true"));
        // Sidebar kính của Files: Blur my Shell làm mờ sau cửa sổ, không tự làm cửa sổ trong đi.
        assert_eq!(bms("applications/blur").as_deref(), Some("true"));
        assert_eq!(bms("applications/whitelist").as_deref(), Some("['org.gnome.Nautilus']"));
        assert_eq!(bms("applications/opacity").as_deref(), Some("255"));
        assert_eq!(bms("applications/dynamic-opacity").as_deref(), Some("false"));
        assert_eq!(bms("applications/pipeline").as_deref(), Some("'pipeline_tahoe_window'"));
        let dock = |k: &str| s.read(&format!("/org/gnome/shell/extensions/dash-to-dock/{k}")).unwrap();
        assert_eq!(dock("transparency-mode").as_deref(), Some("'FIXED'"));
        assert_eq!(dock("background-opacity").as_deref(), Some("0.0"));
        revert(&s, &file).unwrap();
        assert_eq!(snapshot_of(&s), before);
    }

    #[test]
    fn apply_turns_user_extensions_back_on_and_revert_restores() {
        let (s, (_t, file)) = (ready_store(), state());
        s.write(USER_EXT_OFF_KEY, "true").unwrap();
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(s.read(USER_EXT_OFF_KEY).unwrap().as_deref(), Some("false"));
        revert(&s, &file).unwrap();
        assert_eq!(s.read(USER_EXT_OFF_KEY).unwrap().as_deref(), Some("true"));
    }

    #[test]
    fn warnings_report_disabled_user_extensions_and_missing_packages() {
        let s = ready_store();
        assert!(warnings(&s).is_empty());
        s.write(USER_EXT_OFF_KEY, "true").unwrap();
        s.installed.borrow_mut().remove("dash-to-dock@micxgx.gmail.com");
        let w = warnings(&s);
        assert_eq!(w.len(), 2);
        assert!(w.iter().any(|m| m.contains("gnome-shell-extension-dash-to-dock")));
        assert!(w.iter().any(|m| m.contains("disable-user-extensions")));
    }

    #[test]
    fn read_values_without_pipeline_is_not_applied() {
        let s = ready_store();
        assert!(matches!(read_values(&s, Target::Glass), Err(ApplyError::NotApplied)));
        let empty = FakeStore::default();
        assert!(matches!(read_values(&empty, Target::Bar), Err(ApplyError::NotApplied)));
    }

    #[test]
    fn write_values_only_touches_pipelines_key() {
        let s = ready_store();
        let before = snapshot_of(&s);
        let mut v = PipelineValues::defaults();
        v.set("gloss", 0.2).unwrap();
        write_values(&s, Target::Bar, &v).unwrap();
        let after = snapshot_of(&s);
        let changed: Vec<_> = after.iter().filter(|(k, val)| before.get(*k) != Some(*val)).map(|(k, _)| k.clone()).collect();
        assert_eq!(changed, vec![format!("{BMS}pipelines")]);
        assert_eq!(read_values(&s, Target::Bar).unwrap().get("gloss"), 0.2);
    }

    #[test]
    fn write_values_on_corrupt_pipelines_is_error_and_no_write() {
        let s = ready_store();
        s.write(&format!("{BMS}pipelines"), "garbage{").unwrap();
        s.log.borrow_mut().clear();
        assert!(write_values(&s, Target::Bar, &PipelineValues::defaults()).is_err());
        assert!(s.log.borrow().is_empty());
    }

    #[test]
    fn write_preset_sets_both_targets_and_font_weight_only() {
        let (s, (_t, file)) = (ready_store(), state());
        apply(&s, &file, &Preset::defaults()).unwrap();
        let gtk_theme = s.read("/org/gnome/desktop/interface/gtk-theme").unwrap();
        let mut preset = Preset::defaults();
        preset.glass.set("reach", 77.0).unwrap();
        preset.bar.set("gloss", 0.1).unwrap();
        preset.font_weight = 900;
        s.log.borrow_mut().clear();
        write_preset(&s, &preset).unwrap();
        assert_eq!(read_values(&s, Target::Glass).unwrap().get("reach"), 77.0);
        assert_eq!(read_values(&s, Target::Bar).unwrap().get("gloss"), 0.1);
        assert_eq!(s.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("900"));
        assert_eq!(s.read("/org/gnome/desktop/interface/gtk-theme").unwrap(), gtk_theme);
        assert_eq!(s.log.borrow().len(), 2, "{:?}", s.log.borrow());
    }

    #[test]
    fn write_preset_before_apply_is_not_applied_and_writes_nothing() {
        let s = ready_store();
        assert!(matches!(write_preset(&s, &Preset::defaults()), Err(ApplyError::NotApplied)));
        assert!(s.log.borrow().is_empty());
    }

    /// Mặc định của schema Blur my Shell, rút gọn: thứ `gsettings get` trả về trên máy mới.
    const BMS_DEFAULT: &str = "{'pipeline_default': {'name': <'Default'>, 'effects': <@av []>}, 'pipeline_default_light': {'name': <'Light'>, 'effects': <@av []>}}";

    fn fresh_store() -> FakeStore {
        let s = ready_store();
        s.reset(&format!("{BMS}pipelines")).unwrap();
        s.defaults.borrow_mut().insert(format!("{BMS_SCHEMA} pipelines"), BMS_DEFAULT.to_string());
        s.log.borrow_mut().clear();
        s
    }

    #[test]
    fn apply_on_fresh_machine_keeps_blur_my_shell_default_pipelines() {
        // Blur my Shell coi cả khoá là hỏng nếu thiếu pipeline_default, rồi bỏ qua pipeline của mình.
        let (s, (_t, file)) = (fresh_store(), state());
        apply(&s, &file, &Preset::defaults()).unwrap();
        let written = s.read(&format!("{BMS}pipelines")).unwrap().unwrap();
        for id in ["pipeline_default", "pipeline_default_light", "pipeline_tahoe_glass", "pipeline_tahoe_bar"] {
            assert!(written.contains(id), "thiếu {id}");
        }
    }

    #[test]
    fn write_values_repairs_a_pipelines_key_that_lost_the_defaults() {
        let s = fresh_store();
        // Trạng thái hỏng do bản cũ ghi ra: chỉ có pipeline của mình.
        let broken = pipelines::upsert(&pipelines::parse("").unwrap(), Target::Glass, &PipelineValues::defaults());
        let broken = pipelines::upsert(&broken, Target::Bar, &PipelineValues::defaults());
        s.write(&format!("{BMS}pipelines"), &pipelines::print(&broken)).unwrap();
        write_values(&s, Target::Glass, &PipelineValues::defaults()).unwrap();
        assert!(s.read(&format!("{BMS}pipelines")).unwrap().unwrap().contains("pipeline_default"));
    }

    #[test]
    fn warnings_report_pipelines_missing_the_default() {
        let s = fresh_store();
        let broken = pipelines::upsert(&pipelines::parse("").unwrap(), Target::Glass, &PipelineValues::defaults());
        s.write(&format!("{BMS}pipelines"), &pipelines::print(&broken)).unwrap();
        assert!(warnings(&s).iter().any(|w| w.contains("pipeline_default")));
        write_values(&s, Target::Glass, &PipelineValues::defaults()).unwrap();
        assert!(!warnings(&s).iter().any(|w| w.contains("pipeline_default")));
    }

    #[test]
    fn apply_keeps_apps_the_user_already_whitelisted_for_blur() {
        let (s, (_t, file)) = (ready_store(), state());
        s.write(&format!("{BMS}applications/whitelist"), "['kitty', 'org.gnome.Nautilus']").unwrap();
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(
            s.read(&format!("{BMS}applications/whitelist")).unwrap().as_deref(),
            Some("['kitty', 'org.gnome.Nautilus']")
        );
        let (s, (_t, file)) = (ready_store(), state());
        s.write(&format!("{BMS}applications/whitelist"), "['kitty']").unwrap();
        apply(&s, &file, &Preset::defaults()).unwrap();
        assert_eq!(
            s.read(&format!("{BMS}applications/whitelist")).unwrap().as_deref(),
            Some("['kitty', 'org.gnome.Nautilus']")
        );
    }
}
