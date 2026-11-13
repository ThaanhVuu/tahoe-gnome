# Tahoe Glass — bản thiết kế (cách A: gói ghép)

Ngày: 2026-11-13. Trạng thái: **đã duyệt 2026-11-13**.

## 1. Mục đích

Một gói AUR cài bằng một lệnh trên GNOME gốc, cho ra giao diện kiểu macOS Tahoe
với kính "liquid glass", kèm một app để chỉnh mọi thông số bằng thanh trượt.

Vì sao: bộ cũ (`mactahoe-cachyos-fork` + script `lg` + CSS vá tay) chạy được
nhưng dễ vỡ. CSS nằm trong file của extension khác nên mất khi extension đó cập
nhật, thông số phải gõ lệnh, và không chia sẻ được cho máy khác.

## 2. Mục tiêu, ngoài phạm vi, điều phải tránh

**Mục tiêu (bản 0.1)**
- `paru -S tahoe-glass-git` kéo về đủ mọi phụ thuộc.
- Một thao tác "Áp dụng" bật toàn bộ giao diện; một thao tác "Hoàn tác" trả về
  đúng trạng thái trước đó.
- Chỉnh kính trực tiếp, thấy ngay: bar, popup/Control Center, dock.
- Preset: lưu, nạp, và có sẵn vài bộ.
- Không sửa file của gói khác. Mọi CSS của mình nằm trong extension của mình.

**Ngoài phạm vi (0.1)**
- Đổi bố cục Control Center (ô AirDrop, ô nhạc, nhãn trên thanh trượt). Đó là
  cách B, làm sau.
- Tự mang shader/theme/dock (cách C, xem `docs/roadmap-c-standalone.md`).
- Chế độ Light được tinh chỉnh riêng. 0.1 chỉ bảo đảm Dark; Light chạy được
  nhưng chưa đẹp.
- niri và các compositor khác.
- Đóng gói font SF Pro (bản quyền Apple).

**Điều phải tránh**
- Làm crash GNOME Shell. Extension của mình chỉ nạp CSS và đọc GSettings, không
  đụng vào actor của shell.
- Ghi đè cấu hình người dùng mà không có đường quay lại.
- Phụ thuộc ngầm vào thứ không khai báo trong PKGBUILD.

## 3. Ràng buộc

- GNOME Shell 51 (máy phát triển). Khai báo hỗ trợ 50 và 51; chỉ kiểm thử trên 51.
- Blur my Shell ≥ 78, vì effect `refraction` và các tham số `reach`,
  `edge_glow`, `edge_shadow` chỉ có từ bản đó.
- Giấy phép GPL-3.0-or-later (tương thích với Blur my Shell).
- pacman không bật được extension hay đổi theme cho từng người dùng, nên bước
  "Áp dụng" phải do người dùng chạy.

## 4. Các cách đã cân nhắc

| Cách | Nội dung | Đánh đổi |
|---|---|---|
| **A. Gói ghép (đã chọn)** | Phụ thuộc các gói AUR có sẵn; tự viết extension CSS nhỏ và app Rust | Ít code nhất, ra bản dùng được sớm. Bố cục Control Center không đổi được |
| B. A + viết lại bố cục Control Center | Thêm JavaScript sắp lại Control Center | Giống Mac hơn, nhưng phải sửa theo mỗi bản GNOME và có nguy cơ crash shell |
| C. Tự mang hết | Chép shader, theme, dock vào gói | Độc lập tuyệt đối, nhưng phải tự bảo trì theo các dự án gốc |

Người dùng chọn A cho 0.1, muốn có kế hoạch C để làm sau.

## 5. Kiến trúc

```
tahoe-glass (gói AUR)
├── app Rust  `tahoe-glass`        GUI (GTK4/libadwaita) + CLI trong cùng một file chạy
├── extension `tahoe-glass@thanhvu.dev`   CSS Control Center + CSS động (độ đậm chữ)
├── schema    org.gnome.shell.extensions.tahoe-glass
└── preset có sẵn  /usr/share/tahoe-glass/presets/*.json

phụ thuộc (PKGBUILD depends)
├── gnome-shell-extension-blur-my-shell ≥ 78   kính, khúc xạ
├── gnome-shell-extension-dash-to-dock         dock
├── mactahoe-gtk-theme                         theme GTK + Shell
├── mactahoe-icon-theme                        icon
└── gnome-shell-extensions                     extension user-theme
```

### 5.1 App Rust

Một crate, hai lớp:

- **`core`** (không có GTK, kiểm thử được):
  - `params`: bảng tham số. Mỗi tham số có tên, effect (`refraction` hay
    `luminosity`), tên thật trong Blur my Shell, khoảng giá trị, mặc định, mô tả.
    Danh sách lấy từ `reference/lg.py` (đã bỏ `edge_size`, `rim_width`, `shadow`).
  - `pipelines`: đọc/ghi khoá `pipelines` (kiểu `a{sv}`) của Blur my Shell bằng
    `glib::Variant`, không dùng regex như `lg`. Tạo và cập nhật hai pipeline của
    riêng mình: `pipeline_tahoe_glass` (popup) và `pipeline_tahoe_bar` (panel, dock).
    Mỗi pipeline gồm hai effect theo đúng thứ tự: `luminosity` rồi `refraction`.
    Không đụng tới pipeline nào khác của người dùng.
  - `preset`: đọc/ghi JSON. Preset người dùng ở `~/.config/tahoe-glass/presets/`.
    Bản 0.1 có sẵn một preset `default`, lấy đúng bộ số trong
    `reference/blur-my-shell.dconf` (hai pipeline `pipeline_liquid_glass` và
    `pipeline_liquid_bar`). Preset dùng tên tham số của mình, không dùng tên
    của Blur my Shell.
  - `apply`: bước "Áp dụng" và "Hoàn tác" (mục 5.3).
- **`ui`**: cửa sổ libadwaita. Hai trang `Glass` và `Bar`, mỗi tham số một
  `AdwSpinRow`/thanh trượt, chọn màu tint, chọn độ đậm chữ, menu preset, nút
  Áp dụng / Hoàn tác. Kéo thanh trượt thì ghi GSettings ngay (có gộp nhịp ~50 ms).

CLI trong cùng file chạy, dùng cho script và kiểm thử:

```
tahoe-glass                 mở GUI
tahoe-glass apply           áp dụng giao diện
tahoe-glass revert          hoàn tác
tahoe-glass show            in mọi tham số
tahoe-glass set <glass|bar> <tham_số> <giá_trị>
tahoe-glass preset <load|save|list> [tên]
```

App đọc/ghi cấu hình bằng lệnh `dconf` trên đường dẫn dconf (như `lg` cũ) và
bật/tắt extension bằng lệnh `gnome-extensions`, qua trait `Store`. Không nạp
schema của gói khác: ít điểm hỏng hơn và test dùng được bản giả trong bộ nhớ.

### 5.2 Extension `tahoe-glass@thanhvu.dev`

- `stylesheet.css`: toàn bộ CSS đã thử nghiệm trong phiên trước, lấy từ cuối
  `reference/cachyostahoe/stylesheet.css` (các khối đánh dấu `lg:`) và
  `reference/theme-control-center-glass.css`:
  thẻ cho thanh trượt, ô không xanh khi bật, vòng tròn icon trắng, căn icon,
  bỏ lớp nền của nút trong ô có menu, bóng chữ.
- `extension.js`: chỉ làm một việc. Đọc khoá `font-weight` và `text-shadow` trong
  schema của mình, sinh một file CSS nhỏ trong `$XDG_RUNTIME_DIR`, nạp vào theme
  của shell, và nạp lại khi khoá đổi. Không sửa actor nào.
- Selector phải đủ mạnh để thắng CSS của Blur my Shell
  (`.bms-popup-background-*`) mà không cần sửa file của nó. Bài học từ phiên
  trước: dùng dạng `StBoxLayout.quick-settings .quick-settings-grid StButton.quick-slider`.

### 5.3 Áp dụng và hoàn tác

"Áp dụng" làm theo thứ tự, và ghi trạng thái cũ vào
`~/.local/state/tahoe-glass/before.json` **trước** khi đổi bất cứ thứ gì:

1. Lưu: danh sách extension đang bật, theme GTK/icon/con trỏ/Shell, font, và
   toàn bộ cây dconf của Blur my Shell và Dash to Dock.
2. Bật extension qua D-Bus `org.gnome.Shell.Extensions`: user-theme,
   Blur my Shell, Dash to Dock, tahoe-glass.
3. Đặt theme GTK, icon, theme Shell sang MacTahoe (Dark hay Light theo
   `color-scheme` hiện tại).
4. Tạo hai pipeline của mình trong Blur my Shell, gán cho popup, panel và
   Dash to Dock; đặt `style-popup = 0`.
5. Nạp preset mặc định.

"Hoàn tác" đọc `before.json` và trả lại đúng các giá trị đó. Nếu chưa từng áp
dụng thì báo và không làm gì. Chạy "Áp dụng" lần hai không được ghi đè
`before.json` đã có.

### 5.4 Đóng gói

- `PKGBUILD` cho `tahoe-glass-git` (chưa có bản phát hành nên dùng `-git` trước).
- Cài: file chạy vào `/usr/bin`, extension vào
  `/usr/share/gnome-shell/extensions/`, schema vào `/usr/share/glib-2.0/schemas/`,
  `.desktop`, icon, preset.
- Người dùng tự đăng lên AUR bằng tài khoản của họ.

## 6. Kiểm thử

- **Tự động:** `core::pipelines` (ghi rồi đọc lại một `a{sv}` mẫu lấy từ
  `reference/blur-my-shell.dconf`, giữ nguyên các pipeline khác), `core::params`
  (khoảng giá trị, tên), `core::preset` (đọc/ghi), `core::apply` với lớp
  GSettings giả (lưu trước khi đổi, hoàn tác trả đúng giá trị, áp dụng hai lần
  không mất bản lưu).
- **Bằng tay trên GNOME 51:** cài gói trên máy đang ở GNOME gốc, chạy
  `tahoe-glass apply`, kiểm tra bar/popup/dock; kéo thanh trượt; `revert`;
  xem `journalctl` không có `JS ERROR`.

## 7. Điều chưa chắc, người làm phải kiểm tra đầu tiên

> Điểm 1–3 đã kiểm ngày 2026-11-13; kết quả ở `docs/STATUS.md`, mục "Kết quả kiểm chứng".

1. Gói AUR `gnome-shell-extension-blur-my-shell` 78 có effect `refraction`
   giống bản trong `reference/` không. Nếu không, dừng và báo lại.
2. `mactahoe-gtk-theme` cài theme Shell ở đâu và tên theme là gì.
3. Tên các khoá của Dash to Dock để gán pipeline (bản cũ dùng
   `/org/gnome/shell/extensions/blur-my-shell/dash-to-dock/pipeline`).
4. Hai vấn đề còn treo từ phiên trước, cần quan sát lại trên bộ mới:
   bar có lúc không ăn `tint`; GNOME Shell từng crash một lần (SIGSEGV trong
   mutter, chưa rõ nguyên nhân) và sau crash GNOME tự tắt mọi extension.

## 8. Quyết định của người viết (chưa hỏi người dùng, sửa được)

- Tên gói `tahoe-glass`, UUID extension `tahoe-glass@thanhvu.dev`,
  app id `dev.thanhvu.TahoeGlass`.
- Rust với `gtk4-rs` + `libadwaita-rs` (người dùng yêu cầu Rust).
- GUI và CLI chung một file chạy.
- Tài liệu trong kho viết bằng tiếng Việt; README công khai cho AUR sẽ cần bản
  tiếng Anh.
- `reference/` không đưa vào git (chứa bản chép Blur my Shell và cấu hình máy cá nhân).
