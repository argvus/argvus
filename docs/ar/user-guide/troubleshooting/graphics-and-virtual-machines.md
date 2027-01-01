---
title: الرسومات والأجهزة الافتراضية
description: تشخيص فشل العرض في جلسات Hyprland.
---

ابدأ بأوامر التشخيص التالية، في طرفية الجلسة التي تفشل:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- يعرض `systemd-detect-virt --vm` المشرف، أو `none` على العتاد الفعلي.
- يعرض `argvus virtualization environment` المتغيرات التي تصدّرها الجلسة: `ARGVUS_VIRTUALIZATION` و`ARGVUS_VM_RENDERER` و`AQ_NO_MODIFIERS`. ومع عرض البرامج يعرض أيضًا `LIBGL_ALWAYS_SOFTWARE` و`ARGVUS_LOW_POWER`.
- يعرض `eglinfo -B` المُصيِّر. اسم وحدة GPU يعني التصيير بالعتاد. ويعني `llvmpipe` عرض البرامج.

## عرض البرامج في الآلة الافتراضية

يعني `ARGVUS_VM_RENDERER=software` أن الآلة الافتراضية لا تملك تسريع 3D قابلًا للاستخدام. فعّل تسريع 3D في إعدادات المشرف، ثم أعد تشغيل الآلة الافتراضية. بعد ذلك، شغّل `eglinfo -B` مرة أخرى.

## تسجيل الشاشة

لا يعمل `gpu-screen-recorder` مع عرض البرامج (llvmpipe). وفي هذه الحالة يعرض ARGVUS رسالة. فعّل تسريع 3D في الآلة الافتراضية لتسجيل الشاشة.

## فرض المُصيِّر

لاختيار المُصيِّر بنفسك، اضبط `ARGVUS_VM_RENDERING` في `/etc/environment` إلى `software` أو `hardware`، ثم أعد التشغيل. استخدم `auto`، وهو الافتراضي، للعودة إلى الاكتشاف التلقائي. لا تضبط `LIBGL_ALWAYS_SOFTWARE` في `user.lua` كإصلاح: فهو يؤثر فقط على البرامج التي تُفتح لاحقًا، وليس على المُركِّب. راجع [الأجهزة الافتراضية](/docs/user-guide/virtual-machines/).

لا تفرض عرض البرامج على العتاد الفعلي دون التأكد من أن حزمة الرسومات تتطلب ذلك.
