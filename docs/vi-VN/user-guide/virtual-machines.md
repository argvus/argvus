---
title: Máy ảo
description: Chạy ARGVUS với phần cứng đồ họa ảo.
---

ARGVUS phát hiện máy ảo bằng `systemd-detect-virt --vm`. Khi công cụ này không trả lời được, ARGVUS đọc tên phần sụn (dữ liệu DMI). Việc phát hiện không phụ thuộc vào trình điều khiển đồ họa.

Màn hình đăng nhập và phiên làm việc đều hỏi `argvus virtualization environment`, nên cả hai vẽ giống nhau.

## Bộ kết xuất

ARGVUS không ép buộc kết xuất phần mềm trong mọi máy ảo. Nó hỏi Mesa bộ kết xuất thực tế bằng `eglinfo`:

- Khi máy ảo bật tăng tốc 3D, ví dụ `virtio-vga-gl` trong QEMU/KVM hoặc tăng tốc 3D trong VMware hoặc VirtualBox, phiên làm việc dùng bộ kết xuất phần cứng.
- Không có tăng tốc 3D, phiên làm việc dùng kết xuất phần mềm. Nó xuất `LIBGL_ALWAYS_SOFTWARE=1` và `ARGVUS_LOW_POWER=1`, giúp giảm khối lượng công việc của màn hình nền.

Mỗi phiên làm việc trong máy ảo cũng xuất các biến sau:

| Biến | Giá trị |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | Hypervisor, ví dụ `kvm` hoặc `oracle`. `none` trên phần cứng vật lý. |
| `ARGVUS_VM_RENDERER` | `hardware` hoặc `software`. |
| `AQ_NO_MODIFIERS` | `1`. GPU ảo quảng bá các bộ sửa đổi bộ đệm, nhưng scanout sau đó từ chối chúng. |

Hiệu ứng trực quan vẫn được bật trong máy ảo.

Ghi màn hình bằng `gpu-screen-recorder` không hoạt động với kết xuất phần mềm (llvmpipe). Trong trường hợp này, ARGVUS hiển thị thông báo rõ ràng. Ghi hình hoạt động khi máy ảo bật tăng tốc 3D.

## Ghi đè

Đặt `ARGVUS_VM_RENDERING` trong môi trường hệ thống, ví dụ trong `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

Các giá trị là `auto` (mặc định), `software` và `hardware`. Vì màn hình đăng nhập cũng đọc môi trường hệ thống, hãy khởi động lại máy sau khi thay đổi.

Đặt `LIBGL_ALWAYS_SOFTWARE` trong `user.lua` không còn là phương án dự phòng được khuyến nghị. Nó chỉ ảnh hưởng đến các chương trình mở sau đó, không ảnh hưởng đến trình tổng hợp (compositor). Hãy dùng `ARGVUS_VM_RENDERING`.

## Cấu hình đã kiểm thử

QEMU/KVM đã được kiểm thử có và không có tăng tốc 3D. VirtualBox, VMware và Hyper-V chưa được kiểm thử với phiên bản này, nên hành vi của chúng chưa được xác minh.

## Tích hợp khách

Các gói khách sau là tùy chọn:

- `virtualbox-guest-utils` cho VirtualBox. Khi đã cài đặt, phiên làm việc tự động khởi chạy ứng dụng khách VirtualBox.
- `qemu-guest-agent` cho QEMU/KVM.
- `open-vm-tools` cho VMware.
- `hyperv` cho Hyper-V.

ARGVUS không đảm bảo chia sẻ bộ nhớ đệm (clipboard) trong bất kỳ máy ảo nào.

## Chẩn đoán

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` hiển thị hypervisor hoặc `none`. `argvus virtualization environment` hiển thị các biến của phiên làm việc. `eglinfo -B` hiển thị bộ kết xuất đang dùng: tên GPU nghĩa là kết xuất phần cứng, còn `llvmpipe` nghĩa là kết xuất phần mềm.

Nếu máy ảo vẫn không kết xuất được, hãy xem [khắc phục sự cố đồ họa](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
