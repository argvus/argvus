# ARGVUS Ferret

يوفر ARGVUS Ferret محادثة محلية باستخدام نماذج GGUF وOllama. ثبّت الحزمة الاختيارية `argvus-ai` لإظهاره في المشغّل وقائمة الذكاء الاصطناعي.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` إرسال · `Shift+Enter` سطر جديد · `F2` تحذيرات · `?` الاختصارات · `← / /resume` المحادثات.

تبدأ محادثة جديدة عند كل تشغيل. استخدم `/sessions` لاستئناف محادثة. اضغط Enter لتأكيد تغيير المجلد أو Esc للإلغاء.

- مجلد العمل — `/cd ../` · `!pwd`
- حذف المحادثة — `/sessions` → `Ctrl+D` → `Ctrl+D`
- سجل الإدخال — `↑` / `↓`
- مسح / خروج — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

اكتب `/` لتصفية الأوامر واضغط Tab لإكمالها. تُنفذ أوامر مثل `!pwd` محليًا. يُحفظ الناتج (حتى 32 KiB) في المحادثة ويُرسل إلى النموذج مع الرسالة التالية. اضغط Esc لإيقاف التنفيذ.

يلتف النص تلقائيًا ويتسع حقل الإدخال حتى ستة أسطر مرئية. تظهر Plan mode بجوار التحذيرات أثناء التخطيط. يبدّل Shift+Tab الوضع.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

تفتح قائمة النماذج أسفل الشاشة. تشير نقطة إلى النموذج الحالي، ويعرض العمود الثاني بيانات GGUF أو تفاصيل Ollama المتاحة.

تظهر مخرجات الأمر مطوية. اضغط Ctrl+T لتوسيعها. تستخدم اقتراحات المهارات ملف AGENTS.md ومجلد المهارات في المشروع.

تعرض المحادثة نص Markdown منسقًا مع تلوين صياغة كتل الشيفرة المعروفة. ينسخ `Ctrl+O` نص Markdown الأصلي مع محددات الكتل وأسماء اللغات.

يتيح Plan قراءة ملفات المشروع. ينفذ F6 الخطة في Build لإنشاء الملفات وتعديلها. يعرض Ctrl+T النتائج.

حذف الملف / استبدال الملف المعدل → `F6` موافقة · `F7` رفض.

`/sessions` · تفاصيل الجلسة · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — التحذيرات. k احتفظ · Esc تجاهل · Ctrl+O نسخ.

`/permissions` — الأذونات

- **اسأل** — تأكيد الشبكة والوصول الخارجي.
- **تلقائي** — السماح باستعلام شبكة محدد مسبقًا.
- **وصول كامل** — تشغيل أدوات Build دون تأكيد.
- **قراءة فقط** — تأكيد تغييرات الملفات.

تظهر تعديلات الملفات باسم العملية والمسار فقط.

## الجلسات والإعدادات

تبدأ الجلسات في Build. يقرأ Plan الملفات ويقدم خطة بصيغة Markdown.

- الجلسات (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- النماذج المُدارة — `$XDG_DATA_HOME/argvus/ferret/models/`.
- إعدادات ARGVUS المشتركة — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
