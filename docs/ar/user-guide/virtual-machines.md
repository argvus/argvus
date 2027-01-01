---
title: الأجهزة الافتراضية
description: قم بتشغيل ARGVUS باستخدام أجهزة الرسومات الافتراضية.
---

يكتشف ARGVUS الآلة الافتراضية باستخدام `systemd-detect-virt --vm`. عندما لا تقدم هذه الأداة إجابة، يقرأ ARGVUS أسماء البرنامج الثابت (بيانات DMI). ولا يعتمد الاكتشاف على برنامج تشغيل الرسومات.

تستعلم شاشة تسجيل الدخول والجلسة كلتاهما عن `argvus virtualization environment`، لذلك ترسمان بالطريقة نفسها.

## المُصيِّر

لا يفرض ARGVUS عرض البرامج في كل آلة افتراضية. بل يسأل Mesa عن المُصيِّر الفعلي باستخدام `eglinfo`:

- عند تفعيل تسريع 3D في الآلة الافتراضية، مثل `virtio-vga-gl` في QEMU/KVM أو تسريع 3D في VMware أو VirtualBox، تستخدم الجلسة مُصيِّر العتاد.
- بدون تسريع 3D، تستخدم الجلسة عرض البرامج. وتصدّر `LIBGL_ALWAYS_SOFTWARE=1` و`ARGVUS_LOW_POWER=1`، وهما يقللان العمل الذي يقوم به سطح المكتب.

وتصدّر كل جلسة داخل الآلة الافتراضية هذه المتغيرات أيضًا:

| المتغير | القيمة |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | المشرف (hypervisor)، مثل `kvm` أو `oracle`. وتكون `none` على العتاد الفعلي. |
| `ARGVUS_VM_RENDERER` | `hardware` أو `software`. |
| `AQ_NO_MODIFIERS` | `1`. تعلن وحدات GPU الافتراضية عن معدّلات المخازن المؤقتة، ثم يرفضها الإخراج لاحقًا. |

تبقى التأثيرات البصرية مفعّلة في الآلات الافتراضية.

لا يعمل تسجيل الشاشة باستخدام `gpu-screen-recorder` مع عرض البرامج (llvmpipe). وفي هذه الحالة يعرض ARGVUS رسالة واضحة. ويعمل التسجيل عند تفعيل تسريع 3D في الآلة الافتراضية.

## التجاوز

اضبط `ARGVUS_VM_RENDERING` في بيئة النظام، مثل `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

القيم هي `auto` (الافتراضي)، و`software`، و`hardware`. ولأن شاشة تسجيل الدخول تقرأ بيئة النظام أيضًا، أعد تشغيل الجهاز بعد التغيير.

لم يعد ضبط `LIBGL_ALWAYS_SOFTWARE` في `user.lua` هو الإجراء الاحتياطي الموصى به. فهو يؤثر فقط على البرامج التي تُفتح لاحقًا، وليس على المُركِّب (compositor). استخدم `ARGVUS_VM_RENDERING` بدلًا منه.

## التكوينات المختبرة

تم اختبار QEMU/KVM مع تسريع 3D ومن دونه. ولم يتم اختبار VirtualBox وVMware وHyper-V مع هذا الإصدار، لذلك لم يتم التحقق من سلوكها.

## تكامل الضيف

حزم الضيف التالية اختيارية:

- `virtualbox-guest-utils` لـ VirtualBox. وعند تثبيتها، تبدأ الجلسة عميل الضيف الخاص بـ VirtualBox تلقائيًا.
- `qemu-guest-agent` لـ QEMU/KVM.
- `open-vm-tools` لـ VMware.
- `hyperv` لـ Hyper-V.

لا يضمن ARGVUS مشاركة الحافظة في أي آلة افتراضية.

## التشخيص

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

يعرض `systemd-detect-virt --vm` المشرف أو `none`. ويعرض `argvus virtualization environment` متغيرات الجلسة. ويعرض `eglinfo -B` المُصيِّر المستخدم: اسم وحدة GPU يعني التصيير بالعتاد، بينما يعني `llvmpipe` عرض البرامج.

إذا استمرت الآلة الافتراضية في فشل العرض، فراجع [استكشاف أخطاء الرسومات وإصلاحها](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
