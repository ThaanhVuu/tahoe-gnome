# Lộ trình cách C: bỏ dần phụ thuộc

Trạng thái: **kế hoạch, chưa làm.** Làm sau khi bản 0.1 (cách A) đã lên AUR.
Đây là việc lớn; mỗi giai đoạn dưới đây là một dự án riêng, cần bản thiết kế
riêng trước khi bắt đầu.

## Đích đến

`tahoe-glass` chỉ phụ thuộc `gnome-shell`, `gtk4`, `libadwaita`. Không cần
Blur my Shell, Dash to Dock hay gói theme nào.

## Vì sao chưa làm ngay

Mỗi mảnh tự mang là một mảnh phải tự bảo trì theo từng bản GNOME. Bản 0.1 cần
ra sớm để biết giao diện và app có đúng thứ người dùng muốn không, trước khi
đầu tư vào phần nền.

## Thứ tự đề xuất

Xếp theo giá trị trên công sức. Mỗi giai đoạn xong là gỡ được một phụ thuộc và
gói vẫn dùng được.

### C1. Tự mang theme Shell và GTK

- **Gỡ được:** `mactahoe-gtk-theme`, `mactahoe-icon-theme` (icon có thể giữ làm
  phụ thuộc tuỳ chọn).
- **Việc:** viết CSS cho Shell trong extension của mình (panel, popup, thông
  báo, lịch), không còn cần extension user-theme. Phần GTK: dùng libadwaita mặc
  định kèm một file `gtk.css` nhỏ, không chép cả theme 300 KB.
- **Rủi ro:** thấp. Chỉ là CSS.
- **Ước lượng:** vừa.

### C2. Tự viết dock

- **Gỡ được:** `gnome-shell-extension-dash-to-dock`.
- **Việc:** đưa dash của GNOME ra ngoài overview, tự ẩn, phóng to icon khi rê
  chuột. Tham khảo cách Dash to Dock làm, nhưng chỉ giữ tính năng cần.
- **Rủi ro:** vừa. Đụng vào actor của shell, phải sửa theo từng bản GNOME.
- **Ước lượng:** lớn.

### C3. Bố cục Control Center kiểu Tahoe (chính là cách B)

- **Gỡ được:** không gỡ gì; đây là tính năng.
- **Việc:** sắp lại Quick Settings: ô vuông nhỏ, ô nhạc, nhãn trên thanh trượt.
- **Rủi ro:** cao. Quick Settings đổi cấu trúc gần như mỗi bản GNOME.
- **Ước lượng:** lớn.

### C4. Tự mang shader kính

- **Gỡ được:** `gnome-shell-extension-blur-my-shell`. Đây là phụ thuộc cuối và
  nặng nhất.
- **Việc:**
  - Chép effect `refraction` và `luminosity` (GPLv3, ghi nguồn; shader gốc là
    bản port "liquidass" của winaviation, đã được cấp phép lại GPLv3 cho
    Blur my Shell).
  - Tự viết phần Blur my Shell đang làm hộ: chụp nền phía sau actor, blur
    Kawase, gắn effect vào panel/popup/dock, theo dõi khi các actor này được
    tạo và huỷ, bo góc.
  - Chuyển cấu hình từ khoá `pipelines` của Blur my Shell sang schema của mình;
    viết bước di chuyển cấu hình cho người đang dùng bản A.
- **Rủi ro:** cao nhất. Phần "gắn effect vào actor" là nơi Blur my Shell có
  nhiều mã xử lý ngoại lệ nhất, và là nơi dễ gây crash shell nhất.
- **Ước lượng:** rất lớn. Nên làm cuối, khi đã quen mã của shell qua C2, C3.

## Điều kiện trước khi bắt đầu bất kỳ giai đoạn nào

- Bản A đã ổn định và có người dùng thật.
- Lớp `core` của app không gọi thẳng Blur my Shell ở nhiều chỗ: mọi thứ đi qua
  một module `pipelines`. Giữ đúng điều này trong bản A thì C4 chỉ phải thay
  một module.
- Có cách kiểm thử extension không cần đăng xuất (phiên GNOME lồng:
  `dbus-run-session gnome-shell --devkit` hoặc tương đương trên bản GNOME đang dùng).

## Việc cần giữ đúng ngay từ bản A để C không phải viết lại

- App chỉ nói chuyện với Blur my Shell qua `core::pipelines`.
- Tên tham số trong app và preset là tên của mình (`brightness`, `reach`, …),
  không phải tên trong Blur my Shell. Bảng ánh xạ nằm ở `core::params`.
- Preset lưu theo tên của mình, nên đổi nền bên dưới không làm hỏng preset cũ.
