---
title: Đồ họa và máy ảo
description: Chẩn đoán lỗi kết xuất trong phiên Hyprland.
---

Trước tiên, hãy chạy các lệnh chẩn đoán sau trong một terminal của phiên bị lỗi:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` hiển thị hypervisor, hoặc `none` trên phần cứng vật lý.
- `argvus virtualization environment` hiển thị các biến mà phiên làm việc xuất ra: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` và `AQ_NO_MODIFIERS`. Khi dùng kết xuất phần mềm, lệnh cũng hiển thị `LIBGL_ALWAYS_SOFTWARE` và `ARGVUS_LOW_POWER`.
- `eglinfo -B` hiển thị bộ kết xuất. Tên GPU nghĩa là kết xuất phần cứng. `llvmpipe` nghĩa là kết xuất phần mềm.

## Kết xuất phần mềm trong máy ảo

`ARGVUS_VM_RENDERER=software` nghĩa là máy ảo không có tăng tốc 3D dùng được. Hãy bật tăng tốc 3D trong cài đặt của hypervisor, rồi khởi động lại máy ảo. Sau đó, chạy lại `eglinfo -B`.

## Ghi màn hình

`gpu-screen-recorder` không hoạt động với kết xuất phần mềm (llvmpipe). Khi đó, ARGVUS hiển thị thông báo. Hãy bật tăng tốc 3D trong máy ảo để ghi màn hình.

## Buộc chọn bộ kết xuất

Để tự chọn bộ kết xuất, hãy đặt `ARGVUS_VM_RENDERING` trong `/etc/environment` thành `software` hoặc `hardware`, rồi khởi động lại. Dùng `auto`, mặc định, để quay lại chế độ tự phát hiện. Không đặt `LIBGL_ALWAYS_SOFTWARE` trong `user.lua` như một cách sửa lỗi: nó chỉ ảnh hưởng đến các chương trình mở sau đó, không ảnh hưởng đến trình tổng hợp. Xem [Máy ảo](/docs/user-guide/virtual-machines/).

Không ép buộc kết xuất phần mềm trên phần cứng vật lý nếu chưa xác nhận ngăn xếp đồ họa yêu cầu điều đó.
