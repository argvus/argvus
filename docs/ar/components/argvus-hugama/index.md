# ARGVUS Hugama

يوفر ARGVUS Hugama محادثة محلية باستخدام نماذج GGUF وOllama. ثبّت الحزمة الاختيارية `argvus-ai` لإظهاره في المشغّل وقائمة الذكاء الاصطناعي.

```bash
argvus hugama
argvus hugama --workspace /path/to/project
```

```text
/models
```

`Enter` إرسال · `Shift+Enter` سطر جديد · `F2` الأوامر والتنبيهات · `?` الاختصارات · `← / /resume` المحادثات.

تبدأ محادثة جديدة عند كل تشغيل. استخدم `/sessions` لاستئناف محادثة. اضغط Enter لتأكيد تغيير المجلد أو Esc للإلغاء.

- مجلد العمل — `/cd ../` · `!pwd`
- حذف المحادثة — `/sessions` → `Ctrl+D` → `Ctrl+D`
- سجل الإدخال — `↑` / `↓`
- مسح / خروج — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

اكتب `/` لتصفية الأوامر واضغط Tab لإكمالها. تُنفذ أوامر مثل `!pwd` محليًا. يُحفظ الناتج (حتى 32 KiB) في المحادثة ويُرسل إلى النموذج مع الرسالة التالية. اضغط Esc لإيقاف التنفيذ.

يلتف النص تلقائيًا ويتسع حقل الإدخال حتى ستة أسطر مرئية. تظهر Plan mode بجوار التحذيرات أثناء التخطيط. يبدّل Shift+Tab الوضع.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)
