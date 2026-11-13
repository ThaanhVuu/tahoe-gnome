# Tiến độ

Cập nhật ngay khi xong mỗi bước. Agent mới: đọc file này trước.

## Đang ở đâu

**Giai đoạn:** đang triển khai kế hoạch 0.1 (thực thi trong một phiên, không dùng agent phụ).
**Kế hoạch:** `docs/superpowers/plans/2026-11-13-tahoe-glass-0.1.md` (10 task, đánh dấu tiến độ bằng ô `- [ ]` trong file đó).
**Đang làm:** Task 8 (extension và schema).
**Việc kế tiếp:** Task 3.
**Sổ tiến độ máy đọc:** `.superpowers/sdd/2026-11-13-tahoe-glass-0.1/progress.md` (không vào git).

## Trạng thái máy

- GNOME gốc: theme Adwaita, không extension người dùng nào. Bộ MacTahoe cũ đã
  gỡ ngày 2026-11-13 bằng `~/Desktop/mactahoe-cachyos-fork/uninstall.sh`.
- Snapshot snapper tạo lúc 10:04 ngày 2026-11-13 cho cả `root` và `home`, mô tả
  "truoc khi go mactahoe".
- Đã cài (2026-11-13): rust 1.99.1, Blur my Shell 78, Dash to Dock 106, mactahoe-gtk-theme, mactahoe-icon-theme. Chưa extension nào được bật.
- Font SF Pro Display đủ độ đậm nằm ở
  `~/Downloads/SF Pro Display/SF Pro Display/SF-Pro-Display/`.

## Kết quả kiểm chứng (Task 1)

- **Effect khúc xạ:** có. `effects/refraction` của gói AUR Blur my Shell 78 giống hệt bản trong `reference/`.
- **Schema Blur my Shell:** nằm ở `/usr/share/glib-2.0/schemas/`, đường dẫn dconf `/org/gnome/shell/extensions/blur-my-shell/{popup,panel,dash-to-dock}/`. Mỗi mục có khoá `blur`, `pipeline`; `popup` có `style-popup`. Bản này còn có `pipeline-auto-mode`, `pipeline-light`, `pipeline-dark` (dùng được cho chế độ Light sau này).
- **Theme:** gói AUR chỉ cài bản *solid*. `<GTK_DARK>` = `<SHELL_DARK>` = `MacTahoe-Dark-solid`; `<GTK_LIGHT>` = `<SHELL_LIGHT>` = `MacTahoe-Light-solid`. `<ICON>` = `MacTahoe` (có thêm `MacTahoe-dark`, `MacTahoe-light`).
- **UUID:** `blur-my-shell@aunetx`, `dash-to-dock@micxgx.gmail.com`, `user-theme@gnome-shell-extensions.gcampax.github.com`.
- **Rủi ro mới 1:** theme *solid* có nền đặc cho panel/popup, có thể che kính. Kiểm ở Task 8/10; nếu che thì extension của mình phải đặt nền trong suốt bằng CSS.
- **Rủi ro mới 2:** Dash to Dock 106 chỉ khai báo hỗ trợ GNOME tới 50, máy là 51. Có thể không bật được. Kiểm ở Task 10.

## Đã xong

- [x] Chọn phạm vi: cả giao diện Tahoe, được phụ thuộc Blur my Shell.
- [x] Chọn cách xây: A (gói ghép).
- [x] Gỡ bộ cũ, lưu tài liệu tham khảo vào `reference/`.
- [x] Viết bản thiết kế, `AGENTS.md`, lộ trình cách C.
- [x] Người dùng duyệt thiết kế.
- [x] Viết kế hoạch triển khai; người dùng duyệt, chọn thực thi trong một phiên.
- [x] Task 1: kiểm chứng phụ thuộc, dựng crate `app/`.
- [x] Task 2: bảng tham số `app/src/core/params.rs` (19 tham số, 8 test).
- [x] Task 3: `values.rs`, `preset.rs`, `data/presets/default.json` (14 test).
- [x] Task 4: `pipelines.rs` đọc/ghi GVariant `a{sa{sv}}` (11 test).
- [x] Task 5: `store.rs` với `Store`, `FakeStore`, `DconfStore` (7 test + 1 test dconf thật).
- [x] Task 6: `apply.rs` với apply/revert/warnings/read_values/write_values (12 test).
- [x] Task 7: dòng lệnh `cli.rs` (apply, revert, show, set, weight, preset; 17 test tích hợp).

## Chưa làm

- [ ] `app/core`: params, pipelines, preset, apply (có test).
- [ ] `extension/`: CSS + extension.js.
- [ ] `app/ui`: cửa sổ libadwaita.
- [ ] `PKGBUILD`, cài thử trên máy.
- [ ] Người dùng đăng lên AUR.

## Quyết định

| Ngày | Quyết định | Lý do |
|---|---|---|
| 2026-11-13 | Cách A cho bản 0.1 | Ra bản dùng được sớm, ít code tự viết |
| 2026-11-13 | App viết bằng Rust | Người dùng yêu cầu; hợp đóng gói AUR |
| 2026-11-13 | Phụ thuộc Blur my Shell ≥ 78 | Người dùng chấp nhận, miễn cài một lệnh kéo theo hết |
| 2026-11-13 | Bỏ `edge_size`, `rim_width`, `shadow` khỏi giao diện chỉnh | Gần như không có tác dụng (xem `AGENTS.md`) |
| 2026-11-13 | App đọc/ghi dconf bằng lệnh `dconf`, không nạp schema của Blur my Shell | Ít điểm hỏng hơn; lệch khỏi spec 5.1, Task 1 sẽ sửa spec |
| 2026-11-13 | Tên `tahoe-glass` (tạm) | Người viết đặt, người dùng chưa xác nhận |

## Vấn đề đang treo

- Bar có lúc không ăn `tint` dù cấu hình đúng. Chưa tìm ra nguyên nhân.
- GNOME Shell crash một lần ngày 2026-11-13 09:11 (SIGSEGV trong
  `clutter_frame_get_cogl_frame_info`). Chưa rõ có liên quan extension hay không.
- Chế độ Light: chữ không đổi sang đen khi kính ở `style-popup = 0`.

## Nhật ký

- 2026-11-13: gỡ bộ cũ, tạo kho, viết thiết kế và tài liệu bàn giao.
- 2026-11-13: thiết kế được duyệt; viết kế hoạch triển khai 10 task.
- 2026-11-13: Task 1 xong. Crate build được (gtk4 0.11, libadwaita 0.9, glib 0.22).
- 2026-11-13: Task 2: bảng tham số `app/src/core/params.rs` (19 tham số, 8 test).
- 2026-11-13: Task 3: `values.rs`, `preset.rs`, `data/presets/default.json` (14 test).
- 2026-11-13: Task 4: `pipelines.rs` đọc/ghi GVariant `a{sa{sv}}` (11 test).
- 2026-11-13: Task 5: `store.rs` với `Store`, `FakeStore`, `DconfStore` (7 test + 1 test dconf thật).
- 2026-11-13: Task 6: `apply.rs` với apply/revert/warnings/read_values/write_values (12 test).
- 2026-11-13: Task 7: dòng lệnh `cli.rs` (apply, revert, show, set, weight, preset; 17 test tích hợp).
