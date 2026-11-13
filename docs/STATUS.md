# Tiến độ

Cập nhật ngay khi xong mỗi bước. Agent mới: đọc file này trước.

## Đang ở đâu

**Giai đoạn:** đang triển khai kế hoạch 0.1 (thực thi trong một phiên, không dùng agent phụ).
**Kế hoạch:** `docs/superpowers/plans/2026-11-13-tahoe-glass-0.1.md` (10 task, đánh dấu tiến độ bằng ô `- [ ]` trong file đó).
**Đang làm:** chờ người dùng cài gói mới, chạy `tahoe-glass apply` và xem preset `default` mới + sidebar Files.
**Việc kế tiếp:** (1) chỉnh theo phản hồi về bản r22; (2) kiểm `revert` trên máy thật; (3) nâng yêu cầu Dash to Dock trong `PKGBUILD` lên >= 110; (4) rà soát toàn nhánh.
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
- [x] Task 8: extension + schema đã viết, schema biên dịch được. **Chưa kiểm khi chạy thật.**
- [x] Task 9: cửa sổ libadwaita build được, mở 5 giây không lỗi. **Chưa kiểm kéo thanh trượt trên máy đã apply.**
- [x] Task 10 bước 1-2: `PKGBUILD` build ra gói, `check()` chạy 69 test qua.

## Chưa làm

- [ ] `PKGBUILD`: yêu cầu Dash to Dock >= 110 (bản 106 của kho CachyOS lỗi trên GNOME 51).

- [ ] Người dùng cài gói, đăng nhập lại (cần mật khẩu sudo).
- [ ] Kiểm khi chạy thật: Task 8 bước 2-3, Task 9 bước 2, Task 10 bước 4.
- [ ] Xem hai rủi ro ở "Kết quả kiểm chứng": theme *solid* có che kính không; Dash to Dock 106 có bật được trên GNOME 51 không.
- [ ] Rà soát toàn nhánh.
- [ ] Người dùng tạo kho công khai, sửa `url` trong `PKGBUILD` (đang là `CHANGE-ME`), đăng lên AUR.

## Quyết định

| Ngày | Quyết định | Lý do |
|---|---|---|
| 2026-11-13 | Cách A cho bản 0.1 | Ra bản dùng được sớm, ít code tự viết |
| 2026-11-13 | App viết bằng Rust | Người dùng yêu cầu; hợp đóng gói AUR |
| 2026-11-13 | Phụ thuộc Blur my Shell ≥ 78 | Người dùng chấp nhận, miễn cài một lệnh kéo theo hết |
| 2026-11-13 | Bỏ `edge_size`, `rim_width`, `shadow` khỏi giao diện chỉnh | Gần như không có tác dụng (xem `AGENTS.md`) |
| 2026-11-13 | App đọc/ghi dconf bằng lệnh `dconf`, không nạp schema của Blur my Shell | Ít điểm hỏng hơn; lệch khỏi spec 5.1, Task 1 sẽ sửa spec |
| 2026-11-13 | Bật/tắt extension bằng cách sửa khoá `enabled-extensions`, không gọi `gnome-extensions` | Lệnh đó từ chối extension mà shell chưa nạp (vừa cài trên Wayland) |
| 2026-11-13 | `apply` đặt `disable-user-extensions = false` | Sau khi shell crash, GNOME tắt mọi extension; không bật lại thì apply như không có tác dụng |
| 2026-11-13 | Crate tách thành lib + bin | Để `tests/cli.rs` gọi được |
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
- 2026-11-13: Task 8-10 (phần không cần đăng nhập lại) xong. Sửa lỗi `.gitignore` che `app/src` (các commit Task 2-7 thiếu mã nguồn; HEAD đầy đủ). Gói build được. Build thử: `TAHOE_GLASS_SRC="file://$PWD" makepkg -f` trong một thư mục chứa bản chép `PKGBUILD`.
- 2026-11-13: người dùng đã cài gói r11 và `apply`. Kiểm thật: extension `tahoe-glass` ACTIVE, 0 JS ERROR, CSS động có mặt (Task 8 bước 2-3 đạt). Blur my Shell ACTIVE. Dash to Dock ERROR.
- 2026-11-13: theo yêu cầu người dùng: thêm ô nhập số cạnh thanh trượt (chung `gtk::Adjustment`); thêm CSS bỏ nền pill của `#panel .panel-button` do theme *solid* vẽ. Gói r13 đã build, chờ cài.
- 2026-11-13: Dash to Dock lỗi vì kho CachyOS chỉ có bản 106 (thiếu `pointerWatcher.js` trên GNOME 51). Bản AUR 110 và nhánh master đã khai báo hỗ trợ 51. Người dùng chọn thử `gnome-shell-extension-dash-to-dock-git` (có `provides` đúng tên nên thoả phụ thuộc của gói mình). Gói r13 đã được cài.
- 2026-11-13: sửa GUI theo phản hồi: nút "Áp dụng" cũ nạp lại preset default và đè số đang chỉnh, gây cảm giác không ổn định. Nay nút chỉ còn là "Bật giao diện" và chỉ hiện khi chưa bật; khi đã bật thì hiện dòng "Thay đổi có hiệu lực ngay". Menu preset dựng lại sau khi lưu; nạp preset khi đang bật chỉ đổi bộ số (`apply::write_preset`, 2 test mới).
- 2026-11-13: thêm `scripts/build-package.sh` (gói ra `dist/tahoe-glass-<bản>.r<số commit>.pkg.tar.zst`, tên gọn theo yêu cầu người dùng) và `docs/CODEMAP.md`.
- 2026-11-13: Control Center và bar to quá mức vì gói AUR `mactahoe-gtk-theme` dựng theme ở cỡ rộng (đệm x1.5, bar 46px). Thêm khối "Kích thước gọn" (35 luật, sinh bằng cách so với bản theme cũ) vào `extension/stylesheet.css`; `apply` đặt thêm `popup/quick-settings-corner-radius = 33` cho khớp.
- 2026-11-13: theo yêu cầu người dùng, cửa sổ không còn ghi ngay khi kéo. Thay đổi chỉ giữ trên màn hình; nút "Áp dụng" (chỉ bấm được khi có thay đổi) mới ghi hai pipeline và độ đậm chữ bằng `apply::write_preset`. Nạp preset từ menu vẫn ghi ngay.
- 2026-11-13: thêm xoá preset: `preset::delete`/`list_user` (chỉ preset người dùng, preset có sẵn báo lỗi), lệnh `tahoe-glass preset delete`, menu con "Xoá preset đã lưu" có hộp xác nhận. Làm lại `data/presets/default.json` theo yêu cầu "kính thật trong, viền mạnh hơn Tahoe": glass blur 0.5, reach 44, rgb_fringing 0.45, gloss 0.75, edge_glow 0.45; bar blur 1.5. 74 test qua.
- 2026-11-13: người dùng cài r22 và `gnome-shell-extension-dash-to-dock-git` 110. Sau khi tắt/bật lại extension: tahoe-glass, Blur my Shell, Dash to Dock đều ACTIVE, 0 JS ERROR. Đặt tay `popup/quick-settings-corner-radius = 33` (apply mới sẽ tự đặt).
- 2026-11-13: sửa loạt lỗi người dùng báo qua ảnh. (1) `apply` chọn nhầm theme Light trên máy Dark vì đọc `color-scheme` bằng dconf, bỏ sót mặc định của CachyOS; nay hỏi `gsettings` qua `Store::prefers_dark`. (2) `apply` đặt nút cửa sổ `close,minimize,maximize:` và cho Dash to Dock bỏ nền (`transparency-mode FIXED`, `background-opacity 0`). (3) module mới `core/gtk4.rs` liên kết `~/.config/gtk-4.0` tới theme, không đụng file sẵn có, `revert` gỡ. (4) CLI `set all`. (5) GUI: tab "Tất cả", icon cho tab, dấu chưa lưu là icon cố định chỗ. (6) CSS menu con trong mờ. 85 test qua.
- 2026-11-13: người dùng cài r25; extension nạp lại, cả ba ACTIVE, 0 JS ERROR, theme Shell `MacTahoe-Dark-solid`. Đã sửa tay trên máy: theme Dark, button-layout, dock bỏ nền, liên kết gtk-4.0; thêm `button-layout: null` vào `before.json` cũ để `revert` trả đúng. Còn chờ ảnh: pill cụm trạng thái trên bar, chữ bị cắt trong ô, kính của dock.
- 2026-11-13: dock/bar "đặc" vì Blur my Shell mặc định `static-blur = true` cho panel và dash-to-dock (làm mờ hình nền, không phải thứ phía sau). `apply` nay đặt `static-blur false` cho cả hai cùng `panel/override-background`, `force-light-text`, `style-panel 0`, `style-dash-to-dock 0` (theo bộ đã chạy tốt trong `reference/blur-my-shell.dconf`). Nút cửa sổ chuyển sang bên phải theo yêu cầu. CSS: thêm `!important` cho luật căn icon ô đơn (bị khối "Kích thước gọn" đè, lệch 8px). Lưu ý: GApplication là một tiến trình duy nhất, cài bản mới phải thoát hẳn app cũ mới thấy giao diện mới.
- 2026-11-13: người dùng cài r27; extension nạp lại. Người dùng xác nhận: pill ở cụm trạng thái trên bar chỉ là trạng thái "đang mở"; chữ trong ô đã hiện đủ. Thêm `dist/tahoe-glass-latest.pkg.tar.zst` làm tên cố định.
- 2026-11-13: nút cửa sổ biến mất ở app GTK4 vì `gtk.css` của theme lấy ảnh nút từ `windows-assets/` mà `gtk4::link` chỉ nối `assets`. Thêm `windows-assets` vào `LINKED`, bỏ qua mục theme không có. Đã nối tay trên máy. Sidebar kính của Files: chưa có, theme *solid* tô `#333333` đặc; cần CSS GTK trong mờ + blur ứng dụng của Blur my Shell (việc mới, chưa làm).
- 2026-11-13: **LỖI GỐC**: từ lần `apply` đầu, Blur my Shell bỏ qua toàn bộ pipeline của mình vì khoá `pipelines` do `apply` ghi thiếu `pipeline_default` (máy mới, khoá chưa đặt, code bắt đầu từ dict rỗng). Hậu quả: popup/bar/dock luôn vẽ bằng pipeline mặc định, mọi thông số "không ăn". Sửa: `Store::schema_default` (gio::Settings), `pipelines::with_defaults`, `apply::all_pipelines` luôn gộp mặc định; `warnings` báo khi thiếu. Đã sửa dữ liệu trên máy và nạp preset `default`. Thêm preset có sẵn `classic` (bộ khúc xạ gốc người dùng thích). 91 test.
- 2026-11-13: thêm `scripts/dev-shot.sh` + `scripts/devshell/eyes@tahoe.dev`: chụp được giao diện trong một GNOME Shell ẩn, hồ sơ dconf tách riêng. Nhờ đó thấy độ sáng/độ rực của Blur my Shell phi tuyến (1.25 lưu = x1.9 thật): `pipelines.rs` nay quy đổi, số trong app là hệ số thật. Đã chụp và xem preset `default` và `classic`: màu đúng, icon thẳng hàng, bar/dock là kính. Đã nạp lại `default` trên máy thật.
- 2026-11-13: sidebar kính cho Files. `gtk4.rs` nay SINH `gtk.css`/`gtk-dark.css` (dòng đánh dấu + `@import` theme + `data/gtk4-overrides.css`) thay cho liên kết tượng trưng; dọn liên kết của bản cũ. `apply` bật blur "Applications" của Blur my Shell cho `org.gnome.Nautilus` (opacity 255, giữ whitelist sẵn có). Đã chụp trong shell thử: sidebar trong mờ, nút cửa sổ đủ màu đèn giao thông. Còn một dải tối hẹp giữa sidebar và nội dung. Đã chạy `apply` bản mới trên máy thật. 94 test.
- 2026-11-14: sidebar Files lỗi trên máy thật (chữ cửa sổ phía sau đọc được xuyên qua, vệt cầu vồng ở mép trái) vì blur "Applications" dùng `pipeline_tahoe_glass` (khúc xạ, gần như không mờ). Thêm pipeline cố định `pipeline_tahoe_window` (`pipelines::upsert_window`: chỉ `dual_kawase_blur` 60, sáng 0.8, không khúc xạ) và `apply` gán nó cho Applications. Người dùng xác nhận: sidebar chỉ cần kính mờ, không phản xạ ở mép.
- 2026-11-14: preset `default` mới theo ảnh mẫu người dùng gửi (tấm kính trong, vành sáng): blur 0, tint 0, reach 36, vành dày hơn (`rim_width` ẩn 4/2), chữ đọc được nhờ luminosity (sáng 0.75, contrast 0.7, tâm 0.25). Đã xem trên nền trắng có chữ (`dist/shots/default-busy.png`).
- 2026-11-14: `dev-shot.sh` trước đây nạp preset từ `/usr/share` (bản ĐÃ CÀI), nên chỉnh `data/presets/` không hiện trong ảnh; nay chép preset của kho vào hồ sơ thử. JS tự viết phải gọi `Main.overview.hide()`, không thì chụp trúng overview (lớp mờ trông lệch). Thêm `scripts/devshell/files-over-text.sh`: Files đè lên terminal đầy chữ. 95 test.
