# Bản đồ code

Muốn sửa gì thì mở file nào. Số dòng là xấp xỉ, tính đến 2026-11-13.

## Sơ đồ

```
người dùng
   │ chỉnh rồi bấm "Áp dụng" / gõ lệnh
   ▼
app/src/ui/mod.rs  (cửa sổ)      app/src/cli.rs  (dòng lệnh)
   └──────────────┬───────────────────┘
                  ▼
        app/src/core/apply.rs      bật, hoàn tác, đọc/ghi giá trị
           │              │
           ▼              ▼
   core/pipelines.rs   core/store.rs ──► lệnh `dconf` ──► Blur my Shell vẽ kính
   (dịch sang dữ liệu                └─► khoá font-weight ─► extension/extension.js
    của Blur my Shell)                                        sinh CSS độ đậm chữ
           ▲
   core/params.rs  (bảng tham số)    core/values.rs + core/preset.rs  (bộ số, preset)

extension/stylesheet.css ──► hình dáng Control Center và bar (CSS tĩnh)
```

## Muốn sửa … thì mở …

| Muốn | File | Chỗ cần tìm |
|---|---|---|
| Đổi tên, mô tả, khoảng giá trị, mặc định của một tham số | `app/src/core/params.rs` | hằng `PARAMS` |
| Thêm một tham số mới của Blur my Shell | `app/src/core/params.rs` | thêm một dòng vào `PARAMS`; app, dòng lệnh và preset tự nhận |
| Đổi bộ số mặc định khi bật giao diện | `data/presets/default.json` | |
| Đổi theme, icon được đặt khi bật | `app/src/core/apply.rs` | `THEME_DARK`, `THEME_LIGHT`, `ICON_THEME` |
| Đổi danh sách extension được bật | `app/src/core/apply.rs` | `EXT_UUIDS`, `EXT_PACKAGES` |
| Đổi những gì "Bật giao diện" ghi | `app/src/core/apply.rs` | hàm `apply` |
| Đổi những gì được lưu để hoàn tác | `app/src/core/apply.rs` | `saved_keys`, `SAVED_DIRS` |
| Đổi tham số ẩn (`edge_size`, `rim_width`, `shadow`) | `app/src/core/pipelines.rs` | hàm `hidden` |
| Đổi tên pipeline tạo trong Blur my Shell | `app/src/core/pipelines.rs` | `pipeline_id`, `display_name` |
| Đổi chữ, bố cục, nút, menu của cửa sổ | `app/src/ui/mod.rs` | hàm `build`, `page`, `param_row` |
| Đổi việc xảy ra khi bấm "Áp dụng" | `app/src/ui/mod.rs` | hàm `commit` (gọi `apply::write_preset`) |
| Thêm, đổi lệnh dòng lệnh hoặc câu thông báo | `app/src/cli.rs` | enum `Command`, hàm `execute` |
| Đổi bố cục nút cửa sổ (đèn giao thông) | `app/src/core/apply.rs` | `BUTTON_LAYOUT_KEY` trong hàm `apply` |
| Đổi cách dock bỏ nền đặc | `app/src/core/apply.rs` | các khoá `DOCK` trong hàm `apply` |
| Đổi cách nhận biết chế độ sáng/tối | `app/src/core/store.rs` | `prefers_dark` |
| Thêm/bớt tab, đổi icon tab | `app/src/ui/mod.rs` | các dòng `add_titled_with_icon` trong `build` |
| Đổi kiểu sidebar kính, thêm app có sidebar kính | `data/gtk4-overrides.css` và `FILES_APP_ID` trong `app/src/core/apply.rs` | mỗi app phải kể tên riêng (GTK4 không có `:has()`) |
| Đổi độ mờ, độ sáng của sidebar kính | `app/src/core/pipelines.rs` | `WINDOW_PIPELINE` (cố định, không chỉnh được trong app) |
| Đổi hộp xác nhận xoá preset | `app/src/ui/mod.rs` | hàm `confirm_delete` |
| Đổi tên các mức độ đậm chữ | `app/src/cli.rs` | `WEIGHT_NAMES` |
| Đổi hình dáng ô, thanh trượt trong Control Center | `extension/stylesheet.css` | |
| Đổi kiểu các mục trên bar (nền, lúc rê chuột) | `extension/stylesheet.css` | khối `#panel .panel-button` ở cuối file |
| Đổi vùng chữ chịu ảnh hưởng của độ đậm, bóng chữ | `extension/extension.js` | `WEIGHT_SELECTORS`, `SHADOW_SELECTORS` |
| Thêm một thiết lập mới cho extension | `data/org.gnome.shell.extensions.tahoe-glass.gschema.xml` rồi `extension/extension.js` | |
| Đổi phụ thuộc, nơi cài file | `PKGBUILD` | `depends`, `package()` |
| Đổi tên app trong lưới ứng dụng, icon | `data/dev.thanhvu.TahoeGlass.desktop`, `.svg` | |

## Từng file

### `app/` (Rust)

| File | Dòng | Việc |
|---|---|---|
| `src/main.rs` | 20 | Có đối số thì chạy dòng lệnh, không thì mở cửa sổ |
| `src/cli.rs` | 200 | Các lệnh `apply`, `revert`, `show`, `set`, `weight`, `preset` |
| `src/ui/mod.rs` | 400 | Cửa sổ libadwaita. Không có logic riêng, chỉ gọi `core` |
| `src/core/params.rs` | 200 | Bảng 19 tham số: tên của mình, tên bên Blur my Shell, khoảng, mặc định, mô tả |
| `src/core/values.rs` | 190 | `PipelineValues` (bộ số của một vùng) và `Preset` (hai vùng + độ đậm chữ) |
| `src/core/preset.rs` | 210 | Đọc, ghi, liệt kê preset JSON. Preset người dùng: `~/.config/tahoe-glass/presets/` |
| `src/core/pipelines.rs` | 350 | Nơi duy nhất biết cấu trúc dữ liệu của Blur my Shell |
| `src/core/store.rs` | 270 | `Store`: đọc/ghi dconf. `DconfStore` là thật, `FakeStore` cho test |
| `src/core/gtk4.rs` | 190 | Sinh `~/.config/gtk-4.0/gtk.css` (`@import` theme + luật của mình) để app GTK4/libadwaita có theme, nút đèn giao thông và sidebar kính |
| `src/core/apply.rs` | 430 | `apply`, `revert`, `write_values`, `read_values`, `write_preset`, `warnings` |
| `tests/cli.rs` | 200 | Test dòng lệnh từ đầu đến cuối, dùng `FakeStore` |

Mỗi file trong `core/` có test ở cuối file, trong `mod tests`.

### `extension/` (GNOME Shell)

| File | Việc |
|---|---|
| `metadata.json` | UUID, các bản GNOME hỗ trợ |
| `extension.js` | Đọc `font-weight`, `text-shadow`, sinh CSS vào `$XDG_RUNTIME_DIR/tahoe-glass-dynamic.css` |
| `stylesheet.css` | CSS tĩnh: Control Center và bar |

### `data/`, gốc kho

| File | Việc |
|---|---|
| `data/presets/default.json` | Bộ số ban đầu |
| `data/presets/classic.json` | Bộ khúc xạ kiểu cũ (thấu kính Snell, tán sắc mạnh) |
| `data/gtk4-overrides.css` | CSS thêm cho app GTK4: sidebar kính của Files. Được nhúng vào file chạy lúc build |
| `data/*.gschema.xml` | Hai khoá của extension |
| `PKGBUILD` | Công thức đóng gói |
| `scripts/dev-shot.sh` | Chụp ảnh giao diện trong một GNOME Shell thử chạy ẩn (xem mục "Nhìn kết quả") |
| `scripts/devshell/eyes@tahoe.dev/` | Extension chỉ dùng cho shell thử; không đóng gói |
| `scripts/devshell/files-over-text.sh` | Chụp Files đè lên một terminal đầy chữ, để kiểm sidebar kính trên nền rối |
| `scripts/build-package.sh` | Build ra `dist/tahoe-glass-<phiên bản>.pkg.tar.zst` |

## Hai vùng: `glass` và `bar`

- `glass`: popup, Quick Settings, thông báo. Pipeline `pipeline_tahoe_glass`.
- `bar`: thanh trên cùng và dock. Pipeline `pipeline_tahoe_bar`.

Mỗi pipeline có hai effect theo thứ tự: `luminosity` (chỉnh nền sau kính) rồi
`refraction` (kính).

## Sửa xong thì làm gì

```bash
cd app && cargo test          # test tự động
cd app && cargo run           # mở cửa sổ từ mã nguồn, không cần cài
cd app && cargo run -- show   # chạy dòng lệnh từ mã nguồn
```

Sửa trong `app/` thì `cargo run` là thấy ngay. Sửa trong `extension/` hoặc
`data/` thì phải cài lại gói rồi đăng nhập lại:

```bash
git commit -am "..."              # script chỉ đóng gói những gì đã commit
./scripts/build-package.sh        # in ra lệnh cài ở cuối
```

## Nhìn kết quả mà không cần cài hay đăng nhập lại

```bash
scripts/dev-shot.sh dist/shots/a.png                                  # Control Center đang mở
PRE='tahoe-glass preset load classic' scripts/dev-shot.sh dist/shots/b.png
APP=nautilus JS= scripts/dev-shot.sh dist/shots/c.png                 # một app, không mở Control Center
```

Script chạy một GNOME Shell thứ hai, ẩn, với bản sao cấu hình trong thư mục tạm. Nó dùng
`extension/` và `app/target/debug/tahoe-glass` của kho (không phải bản đã cài), nên sửa CSS hay
code xong là chụp được ngay; preset trong `data/presets/` cũng đè lên preset của bản đã cài. Phiên thật
không bị đụng tới. Nếu tự đặt `JS`, nhớ gọi `Main.overview.hide()` trước, không thì ảnh là overview.

## Phiên bản

- Số phiên bản của app: `version` trong `app/Cargo.toml`, và chuỗi `0.1.0`
  trong `pkgver()` của `PKGBUILD`. Đổi phải đổi cả hai.
- Tên file gói: `tahoe-glass-0.1.0.r18.pkg.tar.zst` nghĩa là phiên bản 0.1.0,
  commit thứ 18.
- Xem bản đang cài: `pacman -Q tahoe-glass-git` hoặc `tahoe-glass --version`.
