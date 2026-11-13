// SPDX-License-Identifier: GPL-3.0-or-later
use clap::Parser;
use tahoe_glass::cli::{run, Cli};
use tahoe_glass::core::apply::{EXT_UUIDS, FONT_WEIGHT_KEY, USER_EXT_OFF_KEY};
use tahoe_glass::core::gtk4::Gtk4Paths;
use tahoe_glass::core::preset::PresetDirs;
use tahoe_glass::core::store::{FakeStore, Store};

struct Env {
    store: FakeStore,
    dirs: PresetDirs,
    state: std::path::PathBuf,
    gtk4: Gtk4Paths,
    _tmp: tempfile::TempDir,
}

fn env() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let store = FakeStore::default();
    for uuid in EXT_UUIDS {
        store.installed.borrow_mut().insert(uuid.to_string());
    }
    let builtin = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/presets");
    let dirs = PresetDirs { builtin, user: tmp.path().join("presets") };
    store.dark.set(true);
    let themes = tmp.path().join("themes");
    for theme in ["MacTahoe-Dark-solid", "MacTahoe-Light-solid"] {
        let d = themes.join(theme).join("gtk-4.0");
        std::fs::create_dir_all(d.join("assets")).unwrap();
        std::fs::write(d.join("gtk.css"), theme).unwrap();
        std::fs::write(d.join("gtk-dark.css"), theme).unwrap();
    }
    let gtk4 = Gtk4Paths { themes_root: themes, config: tmp.path().join("gtk-4.0") };
    Env { store, dirs, state: tmp.path().join("before.json"), gtk4, _tmp: tmp }
}

/// Chạy một lệnh, trả (mã thoát, stdout, stderr).
fn tg(e: &Env, args: &[&str]) -> (i32, String, String) {
    let mut argv = vec!["tahoe-glass"];
    argv.extend_from_slice(args);
    let cli = Cli::try_parse_from(argv).expect("arguments parse");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(cli.command.expect("a subcommand"), &e.store, &e.dirs, &e.state, &e.gtk4, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn applied() -> Env {
    let e = env();
    assert_eq!(tg(&e, &["apply"]).0, 0);
    e.store.log.borrow_mut().clear();
    e
}

fn line_for<'a>(text: &'a str, section: &str, name: &str) -> &'a str {
    let start = text.find(section).unwrap_or_else(|| panic!("no section {section} in:\n{text}"));
    text[start..]
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("{name} ")))
        .unwrap_or_else(|| panic!("no line for {name}"))
}

#[test]
fn apply_uses_default_preset() {
    let e = applied();
    let (code, out, _) = tg(&e, &["show"]);
    assert_eq!(code, 0);
    assert!(line_for(&out, "[glass]", "reach").contains("36"));
    assert!(line_for(&out, "[bar]", "blur_radius").contains("0.5"));
    assert_eq!(e.store.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("600"));
}

#[test]
fn set_then_show_reflects_value() {
    let e = applied();
    assert_eq!(tg(&e, &["set", "glass", "reach", "50"]).0, 0);
    let (_, out, _) = tg(&e, &["show"]);
    assert!(line_for(&out, "[glass]", "reach").contains("50"));
    assert!(line_for(&out, "[bar]", "reach").contains('0'));
}

#[test]
fn set_negative_value_and_color() {
    let e = applied();
    assert_eq!(tg(&e, &["set", "bar", "fresnel_angle", "-90"]).0, 0);
    assert_eq!(tg(&e, &["set", "bar", "tint_color", "(0.5, 0.5, 0.5, 1)"]).0, 0);
    let (_, out, _) = tg(&e, &["show"]);
    assert!(line_for(&out, "[bar]", "fresnel_angle").contains("-90"));
    assert!(line_for(&out, "[bar]", "tint_color").contains("0.5"));
    assert_eq!(tg(&e, &["set", "bar", "tint_color", "(9, 0, 0, 1)"]).0, 1);
}

#[test]
fn set_unknown_param_exits_1_with_hint_and_no_write() {
    let e = applied();
    let (code, _, err) = tg(&e, &["set", "glass", "brightnes", "1"]);
    assert_eq!(code, 1);
    assert!(err.contains("brightness"), "{err}");
    assert!(e.store.log.borrow().is_empty());
}

#[test]
fn set_out_of_range_exits_1() {
    let e = applied();
    let (code, _, err) = tg(&e, &["set", "glass", "strength", "2"]);
    assert_eq!(code, 1);
    assert!(err.contains("0") && err.contains('1'), "{err}");
    assert!(e.store.log.borrow().is_empty());
}

#[test]
fn set_decimal_comma_exits_1() {
    let e = applied();
    let (code, _, err) = tg(&e, &["set", "glass", "strength", "0,5"]);
    assert_eq!(code, 1);
    assert!(err.contains("0,5"), "{err}");
    assert!(e.store.log.borrow().is_empty());
}

#[test]
fn set_bad_target_exits_1() {
    let e = applied();
    assert_eq!(tg(&e, &["set", "dock", "strength", "1"]).0, 1);
}

#[test]
fn set_before_apply_explains_to_run_apply() {
    let e = env();
    let (code, _, err) = tg(&e, &["set", "glass", "reach", "5"]);
    assert_eq!(code, 1);
    assert!(err.contains("tahoe-glass apply"), "{err}");
    assert!(e.store.log.borrow().is_empty());
}

#[test]
fn show_before_apply_exits_1() {
    let e = env();
    let (code, _, err) = tg(&e, &["show"]);
    assert_eq!(code, 1);
    assert!(err.contains("tahoe-glass apply"));
}

#[test]
fn show_prints_warning_when_user_extensions_disabled() {
    let e = applied();
    e.store.write(USER_EXT_OFF_KEY, "true").unwrap();
    let (code, out, _) = tg(&e, &["show"]);
    assert_eq!(code, 0);
    assert!(out.contains("disable-user-extensions"), "{out}");
}

#[test]
fn apply_with_missing_package_exits_1_and_names_it() {
    let e = env();
    e.store.installed.borrow_mut().remove("dash-to-dock@micxgx.gmail.com");
    let (code, _, err) = tg(&e, &["apply"]);
    assert_eq!(code, 1);
    assert!(err.contains("gnome-shell-extension-dash-to-dock"), "{err}");
}

#[test]
fn apply_with_unknown_preset_exits_1_and_writes_nothing() {
    let e = env();
    let (code, _, _) = tg(&e, &["apply", "--preset", "nope"]);
    assert_eq!(code, 1);
    assert!(e.store.log.borrow().is_empty());
    assert!(!e.state.exists());
}

#[test]
fn weight_accepts_names_and_numbers() {
    let e = env();
    assert_eq!(tg(&e, &["weight", "bold"]).0, 0);
    assert_eq!(e.store.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("700"));
    assert_eq!(tg(&e, &["weight", "Heavy"]).0, 0);
    assert_eq!(e.store.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("800"));
    assert_eq!(tg(&e, &["weight", "650"]).0, 0);
    assert_eq!(e.store.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("650"));
    for bad in ["fat", "50", "1000"] {
        assert_eq!(tg(&e, &["weight", bad]).0, 1, "{bad}");
    }
    assert_eq!(e.store.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("650"));
}

#[test]
fn preset_save_then_load_restores_values() {
    let e = applied();
    tg(&e, &["set", "glass", "reach", "77"]);
    tg(&e, &["weight", "black"]);
    assert_eq!(tg(&e, &["preset", "save", "mine"]).0, 0);
    tg(&e, &["set", "glass", "reach", "1"]);
    tg(&e, &["weight", "thin"]);
    assert_eq!(tg(&e, &["preset", "load", "mine"]).0, 0);
    let (_, out, _) = tg(&e, &["show"]);
    assert!(line_for(&out, "[glass]", "reach").contains("77"));
    assert_eq!(e.store.read(FONT_WEIGHT_KEY).unwrap().as_deref(), Some("900"));
    let (_, list, _) = tg(&e, &["preset", "list"]);
    assert_eq!(list.lines().collect::<Vec<_>>(), ["classic", "default", "mine"]);
}

#[test]
fn preset_delete_removes_saved_and_refuses_builtin() {
    let e = applied();
    assert_eq!(tg(&e, &["preset", "save", "mine"]).0, 0);
    assert_eq!(tg(&e, &["preset", "delete", "mine"]).0, 0);
    let (_, list, _) = tg(&e, &["preset", "list"]);
    assert_eq!(list.lines().collect::<Vec<_>>(), ["classic", "default"]);
    let (code, _, err) = tg(&e, &["preset", "delete", "default"]);
    assert_eq!(code, 1);
    assert!(!err.is_empty());
    assert_eq!(tg(&e, &["preset", "delete", "nope"]).0, 1);
}

#[test]
fn preset_load_missing_exits_1() {
    let e = applied();
    assert_eq!(tg(&e, &["preset", "load", "nope"]).0, 1);
    assert!(e.store.log.borrow().is_empty());
}

#[test]
fn revert_without_apply_exits_1() {
    let e = env();
    let (code, _, err) = tg(&e, &["revert"]);
    assert_eq!(code, 1);
    assert!(!err.is_empty());
}

#[test]
fn revert_after_apply_exits_0_and_show_fails_again() {
    let e = applied();
    assert_eq!(tg(&e, &["revert"]).0, 0);
    assert_eq!(tg(&e, &["show"]).0, 1);
}

#[test]
fn set_all_writes_both_targets() {
    let e = applied();
    assert_eq!(tg(&e, &["set", "all", "gloss", "0.33"]).0, 0);
    let (_, out, _) = tg(&e, &["show"]);
    assert!(line_for(&out, "[glass]", "gloss").contains("0.33"));
    assert!(line_for(&out, "[bar]", "gloss").contains("0.33"));
    assert_eq!(tg(&e, &["set", "all", "tint_color", "(0.2, 0.2, 0.2, 1)"]).0, 0);
    let (_, out, _) = tg(&e, &["show"]);
    assert!(line_for(&out, "[bar]", "tint_color").contains("0.2"));
    assert_eq!(tg(&e, &["set", "all", "strength", "5"]).0, 1);
}

#[test]
fn apply_links_gtk4_theme_and_revert_unlinks() {
    let e = applied();
    assert!(std::fs::read_to_string(e.gtk4.config.join("gtk.css")).unwrap().contains("MacTahoe-Dark-solid/gtk-4.0/gtk.css"));
    assert_eq!(tg(&e, &["revert"]).0, 0);
    assert!(!e.gtk4.config.join("gtk.css").exists());
}

#[test]
fn apply_reports_skipped_gtk4_files_but_succeeds() {
    let e = env();
    std::fs::create_dir_all(&e.gtk4.config).unwrap();
    std::fs::write(e.gtk4.config.join("gtk.css"), "mine").unwrap();
    let (code, out, _) = tg(&e, &["apply"]);
    assert_eq!(code, 0);
    assert!(out.contains("gtk.css"), "{out}");
    assert_eq!(std::fs::read_to_string(e.gtk4.config.join("gtk.css")).unwrap(), "mine");
}
