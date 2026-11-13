# Tahoe Glass — hướng dẫn cho agent

Đọc file này và `docs/STATUS.md` là đủ để làm tiếp. Không cần đọc lại lịch sử.

## Dự án là gì

Gói AUR `tahoe-glass`: giao diện kiểu macOS Tahoe với kính "liquid glass" cho
GNOME, gồm một app Rust (GUI + CLI) để chỉnh thông số và một extension GNOME
Shell nhỏ chỉ chứa CSS. Kính do Blur my Shell (≥ 78) vẽ; dự án này cấu hình nó.

- Thiết kế đầy đủ: `docs/superpowers/specs/2026-11-13-tahoe-glass-design.md`
- Tiến độ và việc tiếp theo: `docs/STATUS.md`
- Bản đồ code (sửa gì ở file nào): `docs/CODEMAP.md`
- Kế hoạch triển khai 0.1: `docs/superpowers/plans/2026-11-13-tahoe-glass-0.1.md`
- Kế hoạch dài hạn (bỏ phụ thuộc): `docs/roadmap-c-standalone.md`

## Đọc theo thứ tự này

1. `docs/STATUS.md`: đang ở đâu, việc kế tiếp, vấn đề đang treo.
2. Mục liên quan trong bản thiết kế.
3. Chỉ mở `reference/` khi cần số liệu hay CSS gốc.

## Bố cục kho

| Đường dẫn | Nội dung |
|---|---|
| `app/` | Crate Rust: `core` (không GTK, có test) và `ui` (libadwaita) |
| `extension/` | Extension `tahoe-glass@thanhvu.dev`: `stylesheet.css`, `extension.js`, `metadata.json` |
| `data/` | Schema GSettings, `.desktop`, icon, preset có sẵn |
| `PKGBUILD` | Gói `tahoe-glass-git` |
| `scripts/build-package.sh` | Build gói ra `dist/` (không vào git) |
| `scripts/dev-shot.sh` | Chụp ảnh giao diện trong shell thử chạy ẩn |
| `docs/` | Thiết kế, tiến độ, lộ trình |
| `reference/` | **Không nằm trong git.** Bản chép bộ cũ để tham khảo (xem dưới) |

Khi thêm, đổi tên hoặc chuyển file, cập nhật `docs/CODEMAP.md` trong cùng commit.

## `reference/` có gì

| File | Dùng để |
|---|---|
| `blur-my-shell@aunetx/` | Bản Blur my Shell 78 đã dùng. Shader ở `effects/refraction/`, tham số ở `refraction_config.js` |
| `blur-my-shell.dconf` | Bộ thông số kính cuối cùng (dữ liệu mẫu cho test `pipelines`) |
| `lg.py` | Script cũ: bảng tham số, mô tả tiếng Việt, logic preset và độ đậm chữ |
| `lg-README.md` | Giải thích từng tham số và công thức |
| `cachyostahoe/stylesheet.css` | CSS đã vá; các khối của mình ở cuối file, đánh dấu `/* lg: ... */` |
| `theme-control-center-glass.css` | Khối CSS Control Center lấy từ theme cũ |
| `uninstall-*.log` | Log lần gỡ bộ cũ |

## Quy tắc làm việc

- **Cập nhật `docs/STATUS.md` ngay khi xong mỗi bước**, không để dồn cuối phiên:
  đổi "Đang làm", thêm một dòng vào "Nhật ký", ghi quyết định mới.
- Không sửa file của gói khác (Blur my Shell, theme, Dash to Dock). CSS của mình
  chỉ nằm trong `extension/`.
- Extension không được đụng actor của shell. Chỉ nạp CSS và đọc GSettings.
- Mọi thao tác đổi cấu hình người dùng phải lưu trạng thái cũ trước (mục 5.3
  của thiết kế).
- Viết test trước cho `app/core`. Phần GUI và extension kiểm bằng tay theo danh
  sách trong thiết kế, mục 6.
- Trả lời người dùng bằng tiếng Việt.

## Kiến thức đã trả giá mới có

- **Độ đậm màu phủ = `tint` × alpha của `tint_color`.** Alpha thấp thì tint như
  không có tác dụng.
- **Muốn chữ dễ đọc mà kính vẫn trong:** dùng effect `luminosity`
  (`brightness_multiplicator`, `contrast`) đặt trước `refraction`, đừng tăng `tint`.
- **`edge_size`, `rim_width` bị chặn bởi bo góc** (popup ~33px, bar 20px).
  Núm "liquid" thật là `reach`. `shadow` tối đa chỉ 20%.
- **Viền trắng quanh kính** đến từ `gloss`, `specular_strength` và `edge_glow`.
- **CSS của Blur my Shell** dùng `.bms-popup-background-*` kèm `!important`.
  Muốn thắng phải có selector mạnh hơn, ví dụ thêm tên kiểu widget:
  `StBoxLayout.quick-settings .quick-settings-grid StButton.quick-slider`.
- **`style-popup` của Blur my Shell phải là 0.** Giá trị 3 phủ nền đặc lên popup
  và kính không còn theo thông số.
- **Khoá `pipelines` của Blur my Shell phải luôn có `pipeline_default`.** Thiếu là nó coi cả khoá
  hỏng và lặng lẽ vẽ mọi thứ bằng pipeline mặc định (blur 30, sáng 0.6): mọi thông số của mình
  "không ăn". Dấu hiệu trong log: `invalid pipelines setting ... default pipeline is missing` và
  `pipeline "pipeline_tahoe_glass" not found`. Khi kính trông sai, xem
  `journalctl --user -b | grep "Blur my Shell"` TRƯỚC TIÊN.
- **Blur my Shell mặc định `static-blur = true` cho panel và dash-to-dock:** làm mờ hình nền chứ
  không phải thứ phía sau, nên bar/dock trông đặc. `apply` phải tắt.
- **Gói AUR `mactahoe-gtk-theme` dựng với `-HD -o solid`:** cỡ lớn (đệm x1.5) và nền đặc. Khối
  "Kích thước gọn" trong `extension/stylesheet.css` bù lại phần kích thước.
- **App GTK4/libadwaita chỉ nhận theme qua `~/.config/gtk-4.0`,** và `gtk.css` của theme lấy ảnh
  nút cửa sổ từ `windows-assets/`. Thiếu liên kết đó thì nút vô hình.
- **`dconf read` không thấy giá trị mặc định của bản phân phối** (vd `color-scheme` trên CachyOS).
  Cần giá trị hiệu dụng thì hỏi `gsettings`/`gio::Settings`.
- **App là một tiến trình duy nhất (GApplication).** Cài bản mới mà cửa sổ cũ còn mở thì vẫn là
  bản cũ; phải thoát hẳn.
- **Độ sáng và độ rực màu của Blur my Shell không tuyến tính:** giá trị lưu `x` thành hệ số
  `3*(1/(1-(x/2)^2)-1)`. `core/pipelines.rs` quy đổi (`to_bms`/`from_bms`) để số trong app là hệ số thật.
- **Muốn NHÌN giao diện:** chạy `scripts/dev-shot.sh out.png` rồi đọc file ảnh. Đừng đoán qua
  mô tả; gần như mọi lỗi của phiên đầu đến từ việc sửa mà không nhìn.
- **Fish shell hiểu `( )` là lệnh.** Giá trị màu phải đặt trong nháy.
- **Khi GNOME Shell crash, GNOME tự đặt `disable-user-extensions = true`.**
  Triệu chứng: mọi chỉnh sửa "mất hiệu lực". Kiểm tra khoá này trước tiên.
- **Font SF Pro:** file `SF-Pro-Display-Bold.otf` khai sai độ đậm (180 thay vì
  200), cần một luật fontconfig nếu muốn `bold` chọn đúng file
  (xem `reference/60-sf-pro-weights.conf`).

## Máy phát triển

CachyOS, GNOME Shell 51.1 trên Wayland, btrfs có snapper (`root`, `home`).
`sudo` cần mật khẩu: việc cần root phải nhờ người dùng chạy.
