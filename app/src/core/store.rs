// SPDX-License-Identifier: GPL-3.0-or-later
//! Nơi lưu cấu hình: dconf thật, hoặc bản giả trong bộ nhớ cho test.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use glib::prelude::*;
use glib::{Variant, VariantTy};

pub const ENABLED_KEY: &str = "/org/gnome/shell/enabled-extensions";
pub const DISABLED_KEY: &str = "/org/gnome/shell/disabled-extensions";

#[derive(thiserror::Error, Debug)]
pub enum StoreError {
    #[error("Không chạy được lệnh '{0}': {1}")]
    Command(String, String),
    #[error("Extension '{0}' chưa được cài")]
    NotInstalled(String),
    #[error("Giá trị dconf không đọc được ở {0}: {1}")]
    BadValue(String, String),
}

/// Đọc một danh sách chuỗi GVariant (`as`), vd `['a', 'b']`.
pub fn parse_string_list(key: &str, text: &str) -> Result<Vec<String>, StoreError> {
    parse_list(key, Some(text.to_string()))
}

pub fn print_string_list(list: &[String]) -> String {
    print_list(list)
}

fn parse_list(key: &str, text: Option<String>) -> Result<Vec<String>, StoreError> {
    let Some(text) = text else { return Ok(Vec::new()) };
    let ty = VariantTy::new("as").expect("valid type");
    Variant::parse(Some(ty), &text)
        .ok()
        .and_then(|v| v.get::<Vec<String>>())
        .ok_or_else(|| StoreError::BadValue(key.to_string(), text))
}

fn print_list(list: &[String]) -> String {
    list.to_variant().print(true).to_string()
}

/// Mọi khoá là đường dẫn dconf; mọi giá trị là văn bản GVariant.
pub trait Store {
    fn read(&self, key: &str) -> Result<Option<String>, StoreError>;
    fn write(&self, key: &str, value: &str) -> Result<(), StoreError>;
    fn reset(&self, key: &str) -> Result<(), StoreError>;
    /// `dir` kết thúc bằng '/'. Kết quả chỉ dùng để đưa lại cho `load`.
    fn dump(&self, dir: &str) -> Result<String, StoreError>;
    /// Xoá `dir` rồi nạp lại từ `dump`.
    fn load(&self, dir: &str, dump: &str) -> Result<(), StoreError>;
    fn extension_installed(&self, uuid: &str) -> bool;
    /// Hệ thống đang ở chế độ tối. Phải tính cả giá trị mặc định của bản phân phối,
    /// nên không đọc thẳng dconf được (dconf chỉ có giá trị người dùng tự đặt).
    fn prefers_dark(&self) -> bool;
    /// Giá trị mặc định của một khoá theo schema đã cài (văn bản GVariant), nếu có schema đó.
    fn schema_default(&self, schema: &str, key: &str) -> Option<String>;

    fn enabled_extensions(&self) -> Result<Vec<String>, StoreError> {
        parse_list(ENABLED_KEY, self.read(ENABLED_KEY)?)
    }

    /// Ghi thẳng danh sách của shell: có tác dụng cả khi shell chưa nạp extension.
    fn enable_extension(&self, uuid: &str) -> Result<(), StoreError> {
        if !self.extension_installed(uuid) {
            return Err(StoreError::NotInstalled(uuid.to_string()));
        }
        let mut enabled = self.enabled_extensions()?;
        if !enabled.iter().any(|u| u == uuid) {
            enabled.push(uuid.to_string());
            self.write(ENABLED_KEY, &print_list(&enabled))?;
        }
        let disabled = parse_list(DISABLED_KEY, self.read(DISABLED_KEY)?)?;
        if disabled.iter().any(|u| u == uuid) {
            let rest: Vec<String> = disabled.into_iter().filter(|u| u != uuid).collect();
            self.write(DISABLED_KEY, &print_list(&rest))?;
        }
        Ok(())
    }

    fn disable_extension(&self, uuid: &str) -> Result<(), StoreError> {
        let enabled = self.enabled_extensions()?;
        if enabled.iter().any(|u| u == uuid) {
            let rest: Vec<String> = enabled.into_iter().filter(|u| u != uuid).collect();
            self.write(ENABLED_KEY, &print_list(&rest))?;
        }
        Ok(())
    }
}

/// Bản giả trong bộ nhớ. Các trường để `pub` cho test đọc và dựng trạng thái.
#[derive(Default)]
pub struct FakeStore {
    pub values: RefCell<BTreeMap<String, String>>,
    pub installed: RefCell<BTreeSet<String>>,
    pub dark: Cell<bool>,
    /// Mặc định của schema, khoá là "<schema> <key>".
    pub defaults: RefCell<BTreeMap<String, String>>,
    /// Mỗi lần ghi/xoá thêm một dòng, để test kiểm thứ tự thao tác.
    pub log: RefCell<Vec<String>>,
}

impl Store for FakeStore {
    fn read(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self.values.borrow().get(key).cloned())
    }

    fn write(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.log.borrow_mut().push(format!("write {key}"));
        self.values.borrow_mut().insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn reset(&self, key: &str) -> Result<(), StoreError> {
        self.log.borrow_mut().push(format!("reset {key}"));
        self.values.borrow_mut().remove(key);
        Ok(())
    }

    fn dump(&self, dir: &str) -> Result<String, StoreError> {
        Ok(self
            .values
            .borrow()
            .iter()
            .filter_map(|(k, v)| k.strip_prefix(dir).map(|rel| format!("{rel}\t{v}\n")))
            .collect())
    }

    fn load(&self, dir: &str, dump: &str) -> Result<(), StoreError> {
        self.log.borrow_mut().push(format!("load {dir}"));
        let mut values = self.values.borrow_mut();
        values.retain(|k, _| !k.starts_with(dir));
        for line in dump.lines() {
            if let Some((rel, value)) = line.split_once('\t') {
                values.insert(format!("{dir}{rel}"), value.to_string());
            }
        }
        Ok(())
    }

    fn extension_installed(&self, uuid: &str) -> bool {
        self.installed.borrow().contains(uuid)
    }

    fn prefers_dark(&self) -> bool {
        self.dark.get()
    }

    fn schema_default(&self, schema: &str, key: &str) -> Option<String> {
        self.defaults.borrow().get(&format!("{schema} {key}")).cloned()
    }
}

/// dconf thật, qua lệnh `dconf`.
pub struct DconfStore;

fn dconf(args: &[&str], stdin: Option<&str>) -> Result<String, StoreError> {
    let shown = format!("dconf {}", args.join(" "));
    let fail = |e: String| StoreError::Command(shown.clone(), e);
    let mut child = Command::new("dconf")
        .args(args)
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| fail(e.to_string()))?;
    if let Some(text) = stdin {
        let mut pipe = child.stdin.take().expect("piped stdin");
        pipe.write_all(text.as_bytes()).map_err(|e| fail(e.to_string()))?;
    }
    let out = child.wait_with_output().map_err(|e| fail(e.to_string()))?;
    if !out.status.success() {
        return Err(fail(String::from_utf8_lossy(&out.stderr).trim().to_string()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

impl Store for DconfStore {
    fn read(&self, key: &str) -> Result<Option<String>, StoreError> {
        let text = dconf(&["read", key], None)?;
        let text = text.trim();
        Ok((!text.is_empty()).then(|| text.to_string()))
    }

    fn write(&self, key: &str, value: &str) -> Result<(), StoreError> {
        dconf(&["write", key, value], None).map(drop)
    }

    fn reset(&self, key: &str) -> Result<(), StoreError> {
        dconf(&["reset", key], None).map(drop)
    }

    fn dump(&self, dir: &str) -> Result<String, StoreError> {
        dconf(&["dump", dir], None)
    }

    fn load(&self, dir: &str, dump: &str) -> Result<(), StoreError> {
        dconf(&["reset", "-f", dir], None)?;
        dconf(&["load", dir], Some(dump)).map(drop)
    }

    fn extension_installed(&self, uuid: &str) -> bool {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        [PathBuf::from("/usr/share/gnome-shell/extensions"), home.join(".local/share/gnome-shell/extensions")]
            .iter()
            .any(|dir| dir.join(uuid).join("metadata.json").is_file())
    }

    fn prefers_dark(&self) -> bool {
        Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
            .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("prefer-dark"))
    }

    fn schema_default(&self, schema: &str, key: &str) -> Option<String> {
        use gtk::gio::prelude::*;
        let found = gtk::gio::SettingsSchemaSource::default()?.lookup(schema, true)?;
        if !found.has_key(key) {
            return None;
        }
        let value = gtk::gio::Settings::new(schema).default_value(key)?;
        Some(value.print(true).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "blur-my-shell@aunetx";

    #[test]
    fn write_then_read() {
        let s = FakeStore::default();
        assert_eq!(s.read("/a/b").unwrap(), None);
        s.write("/a/b", "1").unwrap();
        assert_eq!(s.read("/a/b").unwrap().as_deref(), Some("1"));
    }

    #[test]
    fn reset_unsets() {
        let s = FakeStore::default();
        s.write("/a/b", "1").unwrap();
        s.reset("/a/b").unwrap();
        assert_eq!(s.read("/a/b").unwrap(), None);
    }

    #[test]
    fn dump_load_roundtrips_one_dir_only() {
        let s = FakeStore::default();
        s.write("/x/one", "1").unwrap();
        s.write("/x/sub/two", "'t w o'").unwrap();
        s.write("/y/keep", "9").unwrap();
        let dump = s.dump("/x/").unwrap();

        s.write("/x/one", "changed").unwrap();
        s.write("/x/extra", "5").unwrap();
        s.write("/y/keep", "10").unwrap();
        s.load("/x/", &dump).unwrap();

        assert_eq!(s.read("/x/one").unwrap().as_deref(), Some("1"));
        assert_eq!(s.read("/x/sub/two").unwrap().as_deref(), Some("'t w o'"));
        assert_eq!(s.read("/x/extra").unwrap(), None);
        assert_eq!(s.read("/y/keep").unwrap().as_deref(), Some("10"));
    }

    #[test]
    fn load_empty_dump_clears_dir() {
        let s = FakeStore::default();
        let dump = s.dump("/x/").unwrap();
        s.write("/x/one", "1").unwrap();
        s.load("/x/", &dump).unwrap();
        assert_eq!(s.read("/x/one").unwrap(), None);
    }

    #[test]
    fn enable_unknown_extension_is_error() {
        let s = FakeStore::default();
        assert!(s.enable_extension(UUID).is_err());
        assert_eq!(s.read(ENABLED_KEY).unwrap(), None);
    }

    #[test]
    fn enable_adds_once_and_disable_removes() {
        let s = FakeStore::default();
        s.installed.borrow_mut().insert(UUID.to_string());
        s.write(ENABLED_KEY, "['other@x']").unwrap();
        s.write(DISABLED_KEY, format!("['{UUID}']").as_str()).unwrap();
        s.enable_extension(UUID).unwrap();
        s.enable_extension(UUID).unwrap();
        assert_eq!(s.enabled_extensions().unwrap(), vec!["other@x".to_string(), UUID.to_string()]);
        assert_eq!(s.read(DISABLED_KEY).unwrap().as_deref(), Some("@as []"));
        s.disable_extension(UUID).unwrap();
        assert_eq!(s.enabled_extensions().unwrap(), vec!["other@x".to_string()]);
    }

    #[test]
    fn enabled_extensions_empty_when_unset() {
        assert!(FakeStore::default().enabled_extensions().unwrap().is_empty());
    }

    #[test]
    #[ignore = "cần phiên GNOME thật"]
    fn dconf_reads_color_scheme() {
        let v = DconfStore.read("/org/gnome/desktop/interface/color-scheme").unwrap();
        assert!(v.is_none() || v.unwrap().starts_with('\''));
    }
}
