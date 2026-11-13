# Tiến độ

Cập nhật ngay khi xong mỗi bước. Agent mới: đọc file này trước.

## Đang ở đâu

**Giai đoạn:** thiết kế đã duyệt (2026-11-13); kế hoạch triển khai đã viết, chờ người dùng duyệt.
**Kế hoạch:** `docs/superpowers/plans/2026-11-13-tahoe-glass-0.1.md` (10 task, đánh dấu tiến độ bằng ô `- [ ]` trong file đó).
**Đang làm:** chưa bắt đầu task nào.
**Việc kế tiếp:** Task 1. Bước đầu cần người dùng chạy `paru` để cài Rust và các phụ thuộc.

## Trạng thái máy

- GNOME gốc: theme Adwaita, không extension người dùng nào. Bộ MacTahoe cũ đã
  gỡ ngày 2026-11-13 bằng `~/Desktop/mactahoe-cachyos-fork/uninstall.sh`.
- Snapshot snapper tạo lúc 10:04 ngày 2026-11-13 cho cả `root` và `home`, mô tả
  "truoc khi go mactahoe".
- Chưa cài: Rust/cargo, Blur my Shell, Dash to Dock, theme MacTahoe.
- Font SF Pro Display đủ độ đậm nằm ở
  `~/Downloads/SF Pro Display/SF Pro Display/SF-Pro-Display/`.

## Đã xong

- [x] Chọn phạm vi: cả giao diện Tahoe, được phụ thuộc Blur my Shell.
- [x] Chọn cách xây: A (gói ghép).
- [x] Gỡ bộ cũ, lưu tài liệu tham khảo vào `reference/`.
- [x] Viết bản thiết kế, `AGENTS.md`, lộ trình cách C.
- [x] Người dùng duyệt thiết kế.
- [x] Viết kế hoạch triển khai.

## Chưa làm

- [ ] Người dùng duyệt kế hoạch triển khai.
- [ ] Task 1: kiểm tra bốn điểm chưa chắc (thiết kế, mục 7), dựng crate.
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
