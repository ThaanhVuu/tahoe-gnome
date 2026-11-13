# Tahoe Glass 0.1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Gói AUR `tahoe-glass-git`: một lệnh cài, một lệnh `apply` cho giao diện Tahoe với kính liquid glass trên GNOME gốc, kèm app Rust (GUI + CLI) để chỉnh thông số.

**Architecture:** Một crate Rust chia `core` (thuần logic, không GTK, có test) và `ui` (libadwaita). `core` đọc/ghi cấu hình Blur my Shell qua một trait `Store`, nên test dùng bản giả trong bộ nhớ. Một extension GNOME Shell nhỏ chỉ nạp CSS.

**Tech Stack:** Rust (edition 2021), `gtk4`, `libadwaita`, `glib` (GVariant), `serde`/`serde_json`, `clap`; GJS cho extension; PKGBUILD.

**Spec:** `docs/superpowers/specs/2026-11-13-tahoe-glass-design.md`. Đọc kèm `AGENTS.md`.

## Global Constraints

- GNOME Shell 50 và 51; chỉ kiểm thử trên 51.
- Blur my Shell ≥ 78.
- Giấy phép GPL-3.0-or-later; mọi file nguồn có dòng SPDX.
- Không sửa file của gói khác. CSS của mình chỉ nằm trong `extension/`.
- Extension không đụng actor của shell: chỉ nạp CSS và đọc GSettings.
- Mọi thao tác đổi cấu hình người dùng phải lưu trạng thái cũ trước.
- Tên: gói `tahoe-glass`, file chạy `tahoe-glass`, UUID `tahoe-glass@thanhvu.dev`, app id `dev.thanhvu.TahoeGlass`, schema `org.gnome.shell.extensions.tahoe-glass`.
- Pipeline của mình: `pipeline_tahoe_glass`, `pipeline_tahoe_bar`. Không sửa pipeline nào khác.
- Sau mỗi task: cập nhật `docs/STATUS.md` (mục "Đang làm", "Đã xong", "Nhật ký") rồi mới commit.
- `sudo` cần mật khẩu: bước nào cần root thì dừng và nhờ người dùng chạy.

**Lệch so với spec (đã cân nhắc):** spec 5.1 nói nạp schema của Blur my Shell bằng `SettingsSchemaSource`. Kế hoạch này đọc/ghi thẳng đường dẫn dconf bằng lệnh `dconf` (như `lg` cũ) và bật extension bằng lệnh `gnome-extensions`. Lý do: không phụ thuộc vị trí thư mục schema, ít điểm hỏng hơn. Task 1 sửa lại dòng đó trong spec.

## Review Focus

1. **Chưa có Blur my Shell hoặc khoá `pipelines` trống:** `show`/`set` phải báo lỗi rõ ràng, không panic; `apply` vẫn tạo được pipeline từ dict rỗng. → Task 4, Task 6.
2. **`apply` chạy hai lần, hoặc `revert` khi chưa từng `apply`:** bản lưu đầu tiên không bị ghi đè; `revert` báo "chưa có gì để hoàn tác" và thoát mã khác 0. → Task 6.
3. **Giá trị sai:** ngoài khoảng, `NaN`, tên tham số không tồn tại, số dùng dấu phẩy (`0,5`), file preset hỏng hoặc có khoá lạ. Phải trả lỗi có gợi ý, không ghi gì. → Task 2, Task 3, Task 7.
4. **Người dùng có pipeline khác, hoặc đã thêm effect vào pipeline của mình qua GUI Blur my Shell:** `upsert` giữ nguyên pipeline khác, giữ effect lạ và tham số lạ. → Task 4.
5. **`disable-user-extensions = true` (GNOME tự bật sau khi shell crash):** `apply` và `show` phải cảnh báo, vì khi đó mọi chỉnh sửa như không có tác dụng. → Task 6.

---

## File Structure

```
app/
  Cargo.toml
  src/main.rs            chọn GUI hay CLI
  src/cli.rs             các lệnh con
  src/core/mod.rs
  src/core/params.rs     bảng tham số, kiểm tra giá trị
  src/core/values.rs     PipelineValues, Preset (serde)
  src/core/preset.rs     đọc/ghi/liệt kê preset
  src/core/pipelines.rs  GVariant a{sv} <-> PipelineValues
  src/core/store.rs      trait Store, FakeStore, DconfStore
  src/core/apply.rs      apply / revert / cảnh báo
  src/ui/mod.rs          cửa sổ libadwaita
extension/
  metadata.json
  extension.js
  stylesheet.css
data/
  org.gnome.shell.extensions.tahoe-glass.gschema.xml
  dev.thanhvu.TahoeGlass.desktop
  dev.thanhvu.TahoeGlass.svg
  presets/default.json
PKGBUILD
```

---

### Task 1: Kiểm chứng phụ thuộc và dựng khung crate

Trả lời bốn điểm chưa chắc ở spec mục 7 trước khi viết logic.

**Files:**
- Create: `app/Cargo.toml`, `app/src/main.rs`, `app/src/core/mod.rs`
- Modify: `docs/STATUS.md`, `docs/superpowers/specs/2026-11-13-tahoe-glass-design.md` (mục 5.1 và mục 7)

**Interfaces:**
- Produces: crate `tahoe-glass` build được; mục "Kết quả kiểm chứng" trong `docs/STATUS.md` với: tên theme Shell/GTK/icon thật, đường dẫn dconf của Dash to Dock trong Blur my Shell, có/không effect `refraction`.

- [ ] **Step 1: Nhờ người dùng cài phụ thuộc** (cần mật khẩu)

```bash
paru -S --needed rust gnome-shell-extension-blur-my-shell gnome-shell-extension-dash-to-dock mactahoe-gtk-theme mactahoe-icon-theme
```

- [ ] **Step 2: Kiểm tra effect khúc xạ**

Run: `diff -rq /usr/share/gnome-shell/extensions/blur-my-shell@aunetx/effects/refraction reference/blur-my-shell@aunetx/effects/refraction`
Expected: không khác, hoặc chỉ khác nhỏ. Nếu thư mục `refraction` không tồn tại: **dừng, báo người dùng**, không làm tiếp.

- [ ] **Step 3: Ghi tên theme và khoá dconf**

Run: `ls /usr/share/themes | grep -i tahoe; ls /usr/share/icons | grep -i tahoe; grep -n 'path=' /usr/share/gnome-shell/extensions/blur-my-shell@aunetx/schemas/*.xml`
Ghi kết quả vào `docs/STATUS.md`, mục mới "Kết quả kiểm chứng". Các task sau dùng tên ở đó; trong kế hoạch này chúng được viết là `<GTK_DARK>`, `<GTK_LIGHT>`, `<ICON>`, `<SHELL_DARK>`, `<SHELL_LIGHT>`.

- [ ] **Step 4: Dựng crate**

`app/Cargo.toml`: package `tahoe-glass`, edition 2021, license `GPL-3.0-or-later`; deps `glib`, `gtk4` (alias `gtk`), `libadwaita` (alias `adw`), `serde` (derive), `serde_json`, `clap` (derive), `thiserror`; dev-dep `tempfile`. Dùng bản mới nhất build được với gtk4 4.24 và libadwaita 1.10 của hệ thống. `main.rs` in `tahoe-glass 0.1.0`.

Run: `cd app && cargo build && cargo run`
Expected: in `tahoe-glass 0.1.0`.

- [ ] **Step 5: Sửa spec** mục 5.1 (dùng lệnh `dconf`, không dùng `SettingsSchemaSource`) và đánh dấu các điểm mục 7 đã kiểm.

- [ ] **Step 6: Cập nhật `docs/STATUS.md`, commit**

```bash
git add -A && git commit -m "chore: scaffold crate, verify dependencies"
```

---

### Task 2: Bảng tham số

**Files:**
- Create: `app/src/core/params.rs`
- Modify: `app/src/core/mod.rs`

**Interfaces:**
- Produces:
```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Target { Glass, Bar }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Effect { Refraction, Luminosity }
pub struct ParamSpec { pub name: &'static str, pub effect: Effect, pub bms_key: &'static str,
                       pub min: f64, pub max: f64, pub default: f64, pub desc: &'static str }
pub const PARAMS: &[ParamSpec];
pub fn spec(name: &str) -> Result<&'static ParamSpec, ParamError>;   // lỗi kèm tên gần đúng nhất
pub fn check(name: &str, value: f64) -> Result<f64, ParamError>;     // từ chối NaN và ngoài khoảng
pub fn parse_target(s: &str) -> Result<Target, ParamError>;          // "glass" | "bar"
#[derive(thiserror::Error, Debug)] pub enum ParamError { Unknown{name:String, hint:Option<String>}, OutOfRange{name:String,min:f64,max:f64}, NotANumber(String), BadTarget(String) }
```

Bảng `PARAMS` (tên = `bms_key` trừ khi ghi khác). Mô tả tiếng Việt lấy từ `DESC` và `LUM` trong `reference/lg.py`.

| name | effect | bms_key | min | max | default |
|---|---|---|---|---|---|
| blur_radius | Refraction | | 0 | 48 | 3 |
| strength | Refraction | | 0 | 1 | 1 |
| reach | Refraction | | 0 | 500 | 0 |
| falloff | Refraction | | 0.25 | 20 | 1.25 |
| refraction_style | Refraction | | 0 | 1 | 0 |
| rgb_fringing | Refraction | | 0 | 1 | 0.13 |
| backdrop_zoom | Refraction | | 0.1 | 4 | 1 |
| gloss | Refraction | | 0 | 1 | 1 |
| specular_strength | Refraction | | 0 | 1 | 0.1 |
| fresnel_angle | Refraction | | -180 | 180 | 0 |
| fresnel_width | Refraction | | 0.5 | 6 | 1.5 |
| edge_glow | Refraction | | 0 | 1 | 0.5 |
| edge_shadow | Refraction | | 0 | 1 | 0.7 |
| tint | Refraction | | 0 | 1 | 0.1 |
| brightness | Luminosity | brightness_multiplicator | 0 | 2 | 1 |
| contrast | Luminosity | | 0 | 2 | 1 |
| contrast_center | Luminosity | | 0 | 1 | 0.5 |
| brightness_shift | Luminosity | | -1 | 1 | 0 |
| saturation | Luminosity | saturation_multiplicator | 0 | 2 | 1 |

`tint_color` không nằm trong bảng (xử lý riêng ở Task 3).

- [ ] **Step 1: Viết test** trong `params.rs`

```rust
#[test] fn has_19_params_with_unique_names() { /* PARAMS.len()==19, tên không trùng */ }
#[test] fn brightness_maps_to_bms_name() { assert_eq!(spec("brightness").unwrap().bms_key, "brightness_multiplicator"); }
#[test] fn unknown_name_suggests_nearest() {
    match spec("brightnes") { Err(ParamError::Unknown{hint,..}) => assert_eq!(hint.as_deref(), Some("brightness")), _ => panic!() } }
#[test] fn removed_params_are_unknown() { for n in ["edge_size","rim_width","shadow"] { assert!(spec(n).is_err()); } }
#[test] fn check_rejects_out_of_range_and_nan() {
    assert!(check("strength", 1.5).is_err()); assert!(check("strength", f64::NAN).is_err());
    assert_eq!(check("fresnel_angle", -45.0).unwrap(), -45.0); }
#[test] fn parse_target_accepts_only_glass_and_bar() { assert!(parse_target("all").is_err()); }
```

- [ ] **Step 2:** Run `cargo test params` → FAIL (chưa có định nghĩa).
- [ ] **Step 3:** Viết `params.rs` theo Interfaces và bảng trên. Gợi ý tên gần đúng: khoảng cách Levenshtein ≤ 2, tự viết, không thêm crate.
- [ ] **Step 4:** Run `cargo test params` → PASS.
- [ ] **Step 5:** Cập nhật `docs/STATUS.md`; `git commit -m "feat(core): parameter table"`.

---

### Task 3: Giá trị và preset

**Files:**
- Create: `app/src/core/values.rs`, `app/src/core/preset.rs`, `data/presets/default.json`

**Interfaces:**
- Consumes: `params::{PARAMS, check, Target}`.
- Produces:
```rust
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct PipelineValues { pub params: BTreeMap<String, f64>, pub tint_color: [f64; 4] }
impl PipelineValues { pub fn defaults() -> Self; pub fn set(&mut self, name:&str, v:f64) -> Result<(), ParamError>; pub fn get(&self, name:&str) -> f64; }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Preset { pub glass: PipelineValues, pub bar: PipelineValues, pub font_weight: u16 }
impl Preset { pub fn values(&self, t: Target) -> &PipelineValues; pub fn values_mut(&mut self, t: Target) -> &mut PipelineValues; }
pub fn parse_color(s: &str) -> Result<[f64;4], ParamError>;    // "(r, g, b, a)" hoặc "r,g,b,a"; mỗi số 0..=1
// preset.rs
pub struct PresetDirs { pub builtin: PathBuf, pub user: PathBuf }
impl PresetDirs { pub fn system() -> Self; }   // /usr/share/tahoe-glass/presets, $XDG_CONFIG_HOME/tahoe-glass/presets
pub fn load(dirs:&PresetDirs, name:&str) -> Result<Preset, PresetError>;   // user thắng builtin
pub fn save(dirs:&PresetDirs, name:&str, p:&Preset) -> Result<PathBuf, PresetError>;  // tên khớp [A-Za-z0-9._-]+
pub fn list(dirs:&PresetDirs) -> Vec<String>;   // gộp, sắp xếp, không trùng
```
- `load` phải: từ chối JSON hỏng; từ chối khoá tham số lạ và giá trị ngoài khoảng (qua `check`); tham số thiếu thì lấy mặc định.

`data/presets/default.json` (bộ số cuối của phiên trước, `font_weight` 600):

| | glass | bar |
|---|---|---|
| blur_radius | 1 | 2 |
| strength | 1 | 1 |
| reach | 36 | 0 |
| falloff | 2 | 2 |
| refraction_style | 0 | 0 |
| rgb_fringing | 0.2 | 0.1 |
| backdrop_zoom | 1.03 | 1 |
| gloss | 0.6 | 0.4 |
| specular_strength | 0.15 | 0.1 |
| fresnel_angle | -45 | -45 |
| fresnel_width | 1.5 | 1.5 |
| edge_glow | 0.25 | 0.2 |
| edge_shadow | 0.3 | 0.2 |
| tint | 0 | 0 |
| brightness | 0.95 | 0.95 |
| contrast | 1 | 1 |
| contrast_center | 0.35 | 0.35 |
| brightness_shift | 0 | 0 |
| saturation | 1.2 | 1.1 |
| tint_color | [0.12, 0.12, 0.15, 1] | [0.12, 0.12, 0.15, 1] |

- [ ] **Step 1: Viết test**

```rust
#[test] fn default_preset_file_loads_and_matches_table() { /* đọc data/presets/default.json; glass.get("reach")==36.0; bar.get("blur_radius")==2.0; font_weight==600 */ }
#[test] fn roundtrip_save_load() { /* tempdir; save rồi load == bản gốc */ }
#[test] fn user_preset_overrides_builtin() {}
#[test] fn corrupt_json_is_error_not_panic() {}
#[test] fn unknown_key_and_out_of_range_rejected() { /* {"glass":{"params":{"edge_size":10}}} và strength=9 */ }
#[test] fn missing_params_filled_with_defaults() {}
#[test] fn bad_preset_name_rejected() { /* "../x", "a b" */ }
#[test] fn parse_color_forms() { assert_eq!(parse_color("(0.1, 0.2, 0.3, 1)").unwrap(), [0.1,0.2,0.3,1.0]); assert!(parse_color("(2,0,0,1)").is_err()); assert!(parse_color("0,5").is_err()); }
```

- [ ] **Step 2:** Run `cargo test values preset` → FAIL.
- [ ] **Step 3:** Viết `values.rs`, `preset.rs`, `default.json`.
- [ ] **Step 4:** Run `cargo test` → PASS.
- [ ] **Step 5:** Cập nhật `docs/STATUS.md`; `git commit -m "feat(core): values and presets"`.

---

### Task 4: Pipeline GVariant

**Files:**
- Create: `app/src/core/pipelines.rs`
- Test data: `app/tests/data/pipelines-sample.txt` (dòng `pipelines=` trong `reference/blur-my-shell.dconf`, chỉ phần giá trị)

**Interfaces:**
- Consumes: `values::PipelineValues`, `params::{PARAMS, Effect, Target}`.
- Produces:
```rust
pub fn pipeline_id(t: Target) -> &'static str;      // "pipeline_tahoe_glass" | "pipeline_tahoe_bar"
pub fn parse(text: &str) -> Result<glib::Variant, PipelineError>;   // kiểu a{sv}; chuỗi rỗng => dict rỗng
pub fn print(v: &glib::Variant) -> String;                          // dạng mà `dconf write` nhận
pub fn upsert(all: &glib::Variant, t: Target, values: &PipelineValues) -> glib::Variant;
pub fn read(all: &glib::Variant, t: Target) -> Option<PipelineValues>;
```
- Cấu trúc một pipeline (xem mẫu): `{'name': <str>, 'effects': <[<{'type': <str>, 'id': <str>, 'params': <a{sv}>}>, ...]>}`.
- Pipeline của mình: `name` = `Tahoe Glass` / `Tahoe Bar`; hai effect theo thứ tự `luminosity` (id `effect_tahoe_<glass|bar>_luminosity`) rồi `refraction` (id `effect_tahoe_<glass|bar>_refraction`).
- Trong `refraction`, ngoài các tham số của bảng còn ghi cố định: `tint_color` (tuple 4 double), `edge_size` (glass 48, bar 20), `rim_width` (glass 2, bar 1), `shadow` 0.
- `upsert` trên pipeline đã có: chỉ thay giá trị các khoá mình quản lý; giữ nguyên effect khác và khoá khác trong `params`.

- [ ] **Step 1: Viết test**

```rust
#[test] fn upsert_into_empty_creates_both_effects_in_order() {}
#[test] fn upsert_keeps_other_pipelines_byte_identical() { /* parse mẫu; upsert Glass; mọi pipeline khác print() giống hệt trước */ }
#[test] fn read_after_upsert_roundtrips() { /* read(upsert(empty, Bar, v), Bar) == Some(v) */ }
#[test] fn brightness_written_under_bms_name() { /* params của luminosity có 'brightness_multiplicator' */ }
#[test] fn upsert_preserves_foreign_effect_and_foreign_param() { /* thêm effect 'noise' và khoá 'corner_radius' vào pipeline_tahoe_glass rồi upsert: cả hai còn nguyên */ }
#[test] fn fixed_hidden_params_written() { /* glass: edge_size 48, rim_width 2, shadow 0 */ }
#[test] fn parse_empty_string_is_empty_dict() {}
#[test] fn parse_garbage_is_error() {}
#[test] fn read_missing_pipeline_is_none() {}
```

- [ ] **Step 2:** Run `cargo test pipelines` → FAIL.
- [ ] **Step 3:** Viết `pipelines.rs` bằng `glib::Variant`/`VariantDict`, không dùng regex.
- [ ] **Step 4:** Run `cargo test pipelines` → PASS.
- [ ] **Step 5:** Cập nhật `docs/STATUS.md`; `git commit -m "feat(core): pipeline variant read/write"`.

---

### Task 5: Store

**Files:**
- Create: `app/src/core/store.rs`

**Interfaces:**
- Produces:
```rust
pub trait Store {
    fn read(&self, key: &str) -> Result<Option<String>, StoreError>;  // văn bản GVariant; None nếu chưa đặt
    fn write(&self, key: &str, value: &str) -> Result<(), StoreError>;
    fn reset(&self, key: &str) -> Result<(), StoreError>;
    fn dump(&self, dir: &str) -> Result<String, StoreError>;          // dir kết thúc bằng '/'
    fn load(&self, dir: &str, ini: &str) -> Result<(), StoreError>;   // xoá dir rồi nạp ini
    fn enable_extension(&self, uuid: &str) -> Result<(), StoreError>;
    fn disable_extension(&self, uuid: &str) -> Result<(), StoreError>;
    fn extension_installed(&self, uuid: &str) -> bool;
}
pub struct FakeStore { /* BTreeMap key->value, tập extension đã cài/đã bật; mọi field pub để test đọc */ }
pub struct DconfStore;   // gọi `dconf read|write|reset|dump|load` và `gnome-extensions enable|disable|info`
```
- `DconfStore`: lệnh không tìm thấy hoặc thoát mã khác 0 → `StoreError` kèm stderr.

- [ ] **Step 1: Viết test** cho `FakeStore`: `write` rồi `read`; `reset` → `None`; `dump`/`load` khứ hồi một thư mục và không đụng thư mục khác; `enable_extension` với uuid chưa cài → lỗi.
- [ ] **Step 2:** Run `cargo test store` → FAIL.
- [ ] **Step 3:** Viết `store.rs`.
- [ ] **Step 4:** Run `cargo test store` → PASS. Kiểm tay `DconfStore`: `cargo run --example` không cần; dùng test `#[ignore]` đọc `/org/gnome/desktop/interface/color-scheme` và chạy `cargo test -- --ignored dconf_reads_color_scheme` → PASS.
- [ ] **Step 5:** Cập nhật `docs/STATUS.md`; `git commit -m "feat(core): store trait with dconf and fake backends"`.

---

### Task 6: Apply và revert

**Files:**
- Create: `app/src/core/apply.rs`

**Interfaces:**
- Consumes: `Store`, `pipelines::{parse, print, upsert, pipeline_id}`, `values::Preset`, `params::Target`.
- Produces:
```rust
pub const BMS: &str = "/org/gnome/shell/extensions/blur-my-shell/";
pub const EXT_UUIDS: [&str; 4] = ["user-theme@gnome-shell-extensions.gcampax.github.com",
    "blur-my-shell@aunetx", "dash-to-dock@micxgx.gmail.com", "tahoe-glass@thanhvu.dev"];
pub fn warnings(store: &dyn Store) -> Vec<String>;    // extension thiếu; disable-user-extensions = true
pub fn write_values(store: &dyn Store, t: Target, v: &PipelineValues) -> Result<(), ApplyError>;  // chỉ khoá BMS+"pipelines"
pub fn read_values(store: &dyn Store, t: Target) -> Result<PipelineValues, ApplyError>;           // lỗi rõ nếu chưa có pipeline
pub fn apply(store: &dyn Store, state_file: &Path, preset: &Preset) -> Result<(), ApplyError>;
pub fn revert(store: &dyn Store, state_file: &Path) -> Result<(), ApplyError>;   // ApplyError::NothingToRevert nếu thiếu file
pub fn default_state_file() -> PathBuf;   // $XDG_STATE_HOME/tahoe-glass/before.json
```
- `apply` theo đúng thứ tự spec 5.3. Bản lưu gồm: `/org/gnome/shell/enabled-extensions`, `/org/gnome/shell/disable-user-extensions`, `/org/gnome/desktop/interface/{gtk-theme,icon-theme,cursor-theme,font-name}`, `/org/gnome/shell/extensions/user-theme/name`, và `dump` của ba thư mục `blur-my-shell/`, `dash-to-dock/`, `tahoe-glass/` dưới `/org/gnome/shell/extensions/`. Giá trị chưa đặt lưu là `null` và khi hoàn tác thì `reset`.
- `apply` thiếu bất kỳ extension nào trong `EXT_UUIDS` → lỗi liệt kê tên gói cần cài, **không** ghi gì, **không** tạo bản lưu.
- `apply` ghi: bật 4 extension; `gtk-theme` = `<GTK_DARK>` hoặc `<GTK_LIGHT>` theo `color-scheme`; `icon-theme` = `<ICON>`; `user-theme/name` = `<SHELL_DARK>`/`<SHELL_LIGHT>`; `pipelines` qua `upsert` cho cả hai target; `BMS+"popup/pipeline"` = `'pipeline_tahoe_glass'`, `BMS+"panel/pipeline"` và `BMS+"dash-to-dock/pipeline"` = `'pipeline_tahoe_bar'`; `BMS+"popup/blur"`, `"panel/blur"`, `"dash-to-dock/blur"` = `true`; `BMS+"popup/style-popup"` = `0`; `/org/gnome/shell/extensions/tahoe-glass/font-weight` = `preset.font_weight`.
- `revert`: trả mọi khoá và ba thư mục về bản lưu, tắt các extension mà bản lưu không có trong `enabled-extensions`, rồi đổi tên file lưu thành `before.json.reverted`.

- [ ] **Step 1: Viết test** (đều dùng `FakeStore` và `tempfile`)

```rust
#[test] fn apply_saves_state_before_any_write() { /* FakeStore ghi log thao tác: thao tác đầu tiên sau khi kiểm tra là ghi file */ }
#[test] fn apply_then_revert_restores_every_key_and_dir() { /* so sánh toàn bộ map trước và sau */ }
#[test] fn apply_twice_keeps_first_snapshot() { /* nội dung before.json sau lần 2 == sau lần 1 */ }
#[test] fn revert_without_snapshot_is_nothing_to_revert() {}
#[test] fn apply_with_missing_extension_writes_nothing() { /* map không đổi, không có before.json */ }
#[test] fn apply_sets_pipelines_and_component_keys() { /* popup/pipeline == "'pipeline_tahoe_glass'", style-popup == "0" */ }
#[test] fn apply_picks_light_theme_when_color_scheme_is_default() {}
#[test] fn revert_resets_keys_that_were_unset() {}
#[test] fn warnings_report_disabled_user_extensions() { /* disable-user-extensions = true */ }
#[test] fn read_values_without_pipeline_is_clear_error() {}
#[test] fn write_values_only_touches_pipelines_key() {}
```

- [ ] **Step 2:** Run `cargo test apply` → FAIL.
- [ ] **Step 3:** Viết `apply.rs`.
- [ ] **Step 4:** Run `cargo test` → PASS toàn bộ.
- [ ] **Step 5:** Cập nhật `docs/STATUS.md`; `git commit -m "feat(core): apply and revert with state snapshot"`.

---

### Task 7: CLI

**Files:**
- Create: `app/src/cli.rs`
- Modify: `app/src/main.rs`
- Test: `app/tests/cli.rs`

**Interfaces:**
- Consumes: mọi thứ của `core`.
- Produces: `pub fn run(args: Cli, store: &dyn Store, dirs: &PresetDirs, state_file: &Path, out: &mut dyn Write) -> i32` (mã thoát); `main` gọi nó với `DconfStore`. Không có đối số → trả `None` để `main` mở GUI (Task 9; trước đó in hướng dẫn).

Lệnh (thông báo bằng tiếng Việt):

```
tahoe-glass apply [--preset TÊN]      mặc định preset "default"
tahoe-glass revert
tahoe-glass show
tahoe-glass set <glass|bar> <tham_số> <giá_trị>
tahoe-glass set <glass|bar> tint_color "(r, g, b, a)"
tahoe-glass weight <100-900|ultralight|thin|light|regular|medium|semibold|bold|heavy|black>
tahoe-glass preset list | load TÊN | save TÊN
```

- `show`: mỗi target hai nhóm "kính" và "nền sau kính", mỗi dòng `tên  giá_trị  mô tả`; in các cảnh báo của `apply::warnings` lên đầu.
- `preset save` lưu giá trị đang có trong store; `preset load` ghi cả hai target và `font-weight`.
- Mọi lỗi: in một dòng ra stderr, mã thoát 1, không ghi gì.

- [ ] **Step 1: Viết test** trong `app/tests/cli.rs` với `FakeStore`

```rust
#[test] fn set_then_show_reflects_value() { /* sau apply; set glass reach 50; show chứa "reach" và "50" */ }
#[test] fn set_unknown_param_exits_1_with_hint_and_no_write() { /* "brightnes" -> gợi ý "brightness" */ }
#[test] fn set_out_of_range_exits_1() { /* strength 2 */ }
#[test] fn set_decimal_comma_exits_1() { /* "0,5" */ }
#[test] fn set_before_apply_explains_to_run_apply() { /* chưa có pipeline */ }
#[test] fn show_prints_warning_when_user_extensions_disabled() {}
#[test] fn weight_accepts_names_and_numbers() { /* bold -> 700; 650 -> 650; "fat" -> lỗi */ }
#[test] fn preset_save_then_load_restores_values() {}
#[test] fn revert_without_apply_exits_1() {}
```

- [ ] **Step 2:** Run `cargo test --test cli` → FAIL.
- [ ] **Step 3:** Viết `cli.rs` bằng `clap` derive.
- [ ] **Step 4:** Run `cargo test` → PASS.
- [ ] **Step 5:** Cập nhật `docs/STATUS.md`; `git commit -m "feat: command line interface"`.

---

### Task 8: Extension và schema

**Files:**
- Create: `extension/metadata.json`, `extension/extension.js`, `extension/stylesheet.css`, `data/org.gnome.shell.extensions.tahoe-glass.gschema.xml`

**Interfaces:**
- Produces: schema `org.gnome.shell.extensions.tahoe-glass`, path `/org/gnome/shell/extensions/tahoe-glass/`, khoá `font-weight` (kiểu `i`, mặc định 600, khoảng 100–900) và `text-shadow` (kiểu `b`, mặc định `true`).

- `metadata.json`: uuid `tahoe-glass@thanhvu.dev`, `shell-version` `["50","51"]`, `settings-schema` như trên.
- `stylesheet.css`: chép các khối đánh dấu `/* lg: ... */` ở cuối `reference/cachyostahoe/stylesheet.css` (thẻ thanh trượt, không xanh khi bật, vòng tròn icon, bỏ lớp nền nút trong ô có menu, căn icon) và nội dung `reference/theme-control-center-glass.css`. **Bỏ** khối `lg-weight` và khối `text-shadow` (hai thứ này do `extension.js` sinh). Giữ nguyên các selector `StBoxLayout.quick-settings .quick-settings-grid ...`.
- `extension.js`: lớp `Extension` chuẩn. `enable()`: đọc hai khoá, ghi file `$XDG_RUNTIME_DIR/tahoe-glass-dynamic.css`, nạp bằng `St.ThemeContext.get_for_stage(global.stage).get_theme().load_stylesheet(file)`; nghe `changed::font-weight` và `changed::text-shadow` để gỡ, ghi lại, nạp lại. `disable()`: gỡ stylesheet, ngắt tín hiệu, xoá file. CSS sinh ra:

```css
#panel StLabel, .popup-menu StLabel, .quick-settings StLabel, .message StLabel { font-weight: <N> !important; }
.quick-settings StLabel, .quick-toggle StLabel, .quick-slider StLabel { text-shadow: 0 1px 3px rgba(0,0,0,0.35) !important; }
```
(dòng thứ hai chỉ khi `text-shadow` là `true`).

- [ ] **Step 1: Cài thử vào thư mục người dùng**

```bash
mkdir -p ~/.local/share/gnome-shell/extensions/tahoe-glass@thanhvu.dev/schemas
cp extension/* ~/.local/share/gnome-shell/extensions/tahoe-glass@thanhvu.dev/
cp data/*.gschema.xml ~/.local/share/gnome-shell/extensions/tahoe-glass@thanhvu.dev/schemas/
glib-compile-schemas --strict ~/.local/share/gnome-shell/extensions/tahoe-glass@thanhvu.dev/schemas
```
Expected: `glib-compile-schemas` không in gì.

- [ ] **Step 2: Nhờ người dùng đăng xuất rồi đăng nhập lại** (Wayland không nạp extension mới giữa phiên), rồi:

Run: `gnome-extensions enable tahoe-glass@thanhvu.dev && gnome-extensions info tahoe-glass@thanhvu.dev | grep State && journalctl --user -b --no-pager | grep -c "JS ERROR.*tahoe-glass"`
Expected: `State: ACTIVE` và `0`.

- [ ] **Step 3: Kiểm CSS động**

Run: `dconf write /org/gnome/shell/extensions/tahoe-glass/font-weight 800 && cat $XDG_RUNTIME_DIR/tahoe-glass-dynamic.css`
Expected: file chứa `font-weight: 800`. Tắt extension → file biến mất.

- [ ] **Step 4:** Cập nhật `docs/STATUS.md`; `git commit -m "feat(extension): control center stylesheet and dynamic font CSS"`.

---

### Task 9: GUI

**Files:**
- Create: `app/src/ui/mod.rs`
- Modify: `app/src/main.rs`

**Interfaces:**
- Consumes: `params::PARAMS`, `apply::{read_values, write_values, apply, revert, warnings}`, `preset::{list, load, save}`, `DconfStore`.
- Produces: `pub fn run() -> glib::ExitCode`.

Cửa sổ:

```
┌ Tahoe Glass ───────────────  [Preset ▾] [⋮] ┐
│ ⚠ banner cảnh báo (nếu warnings() khác rỗng)│
│ [ Glass ] [ Bar ]                (AdwViewSwitcher)
│ ── Kính ──────────────────────────────────  │
│ Độ mờ nền            ────●───────  1.0      │
│ Độ mạnh bẻ cong      ──────────●─  1.0      │
│ …                                            │
│ Màu phủ              [■]                     │
│ ── Nền sau kính ─────────────────────────── │
│ Độ sáng              ─────────●──  0.95     │
│ …                                            │
│ ── Chữ ───────────────────────────────────  │
│ Độ đậm               [Semibold ▾]            │
│        [ Hoàn tác ]          [ Áp dụng ]     │
└──────────────────────────────────────────────┘
```

- Mỗi tham số trong `PARAMS` là một dòng: nhãn = dòng đầu của `desc`, thanh trượt `min..max`, ô số. Hai nhóm theo `Effect`. Không viết tay từng dòng: sinh từ `PARAMS`.
- Kéo thanh trượt → `write_values` sau 50 ms không đổi (gộp nhịp bằng `glib::timeout_add_local_once`, huỷ hẹn cũ).
- Chưa `apply` (không đọc được pipeline) → các thanh trượt mờ, chỉ nút "Áp dụng" hoạt động.
- Menu `⋮`: "Lưu preset…", "Giới thiệu".
- Lỗi từ `core` hiện bằng `AdwToast`, không panic.

- [ ] **Step 1:** Viết `ui/mod.rs`; `main.rs` mở GUI khi không có đối số.
- [ ] **Step 2: Kiểm tay** (cần đã `apply`, Task 6/7):

Run: `cd app && cargo run`
Expected, theo thứ tự: cửa sổ mở; kéo "Độ mờ nền" của Glass, mở Quick Settings thấy đổi; `tahoe-glass show` in đúng số vừa kéo; chọn preset `default` → mọi thanh trượt nhảy về bảng ở Task 3; `cargo run` trên máy chưa `apply` → thanh trượt mờ.

- [ ] **Step 3:** Run `cargo test && cargo clippy -- -D warnings` → PASS, không cảnh báo.
- [ ] **Step 4:** Cập nhật `docs/STATUS.md`; `git commit -m "feat(ui): libadwaita tuning window"`.

---

### Task 10: Đóng gói và cài thử

**Files:**
- Create: `PKGBUILD`, `data/dev.thanhvu.TahoeGlass.desktop`, `data/dev.thanhvu.TahoeGlass.svg`, `README.md` (tiếng Anh, ngắn: cài, `apply`, `revert`), `LICENSE` (GPL-3.0)

**Interfaces:**
- Produces: gói `tahoe-glass-git`.

- `depends`: `gtk4 libadwaita gnome-shell dconf gnome-shell-extensions gnome-shell-extension-blur-my-shell>=78 gnome-shell-extension-dash-to-dock mactahoe-gtk-theme mactahoe-icon-theme`; `makedepends`: `cargo git`.
- `source`: kho git của dự án (URL do người dùng cung cấp khi đẩy lên; trước đó dùng `git+file://` để thử tại chỗ).
- `package()`: file chạy → `/usr/bin/tahoe-glass`; `extension/*` → `/usr/share/gnome-shell/extensions/tahoe-glass@thanhvu.dev/`; schema → `/usr/share/glib-2.0/schemas/`; preset → `/usr/share/tahoe-glass/presets/`; `.desktop`, icon, `LICENSE`.

- [ ] **Step 1: Gỡ bản cài tay của Task 8**

```bash
rm -rf ~/.local/share/gnome-shell/extensions/tahoe-glass@thanhvu.dev
```

- [ ] **Step 2: Build gói**

Run: `makepkg -f && namcap *.pkg.tar.zst`
Expected: build xong; `namcap` không báo lỗi (cảnh báo thì ghi vào `docs/STATUS.md`).

- [ ] **Step 3: Nhờ người dùng cài** (cần mật khẩu): `sudo pacman -U tahoe-glass-git-*.pkg.tar.zst`, rồi đăng xuất, đăng nhập.

- [ ] **Step 4: Kiểm toàn bộ theo spec mục 6**

Run: `tahoe-glass apply && tahoe-glass show`
Expected: bar, Quick Settings, dock có kính; `journalctl --user -b --no-pager | grep -c "JS ERROR"` là `0`.
Run: `tahoe-glass revert`
Expected: theme về Adwaita, extension tắt, `dconf dump /org/gnome/shell/extensions/blur-my-shell/` giống trước khi `apply`.

- [ ] **Step 5:** Ghi kết quả, ảnh hưởng còn treo (bar không ăn `tint`, crash shell) vào `docs/STATUS.md`; `git commit -m "build: PKGBUILD and desktop entry"`.

- [ ] **Step 6:** Báo người dùng các bước đăng lên AUR (tạo kho `ssh://aur@aur.archlinux.org/tahoe-glass-git.git`, `makepkg --printsrcinfo > .SRCINFO`, đẩy lên). Người dùng tự làm bằng tài khoản của họ.
