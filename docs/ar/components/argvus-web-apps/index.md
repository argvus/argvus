# ARGVUS Web Apps

افتح مدير تطبيقات الويب من المشغّل أو استخدم أحد الأمرين أدناه. أدخل اسماً وعنوان HTTP أو HTTPS، ثم احفظ التطبيق. يمكنك البحث عن التطبيقات وتشغيلها وتعديلها وإزالتها.

اختر واجهة GTK أو TUI لتطبيق Web Apps في مركز التحكم باستخدام الأمر أدناه.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

يختار الوضع التلقائي متصفح النظام المتوافق أولاً، ثم متصفحاً آخر مثبتاً. يمكن جلب الأيقونة من الموقع أو اختيار ملف أو عنوان صورة أو أيقونة من السمة. يستخدم الملف المشترك جلسة المتصفح العادية، ويفصل الملف المعزول ملفات تعريف الارتباط والإعدادات. يحفظ الحذف بيانات المتصفح افتراضياً، ويتطلب محو البيانات المعزولة تأكيداً مستقلاً.

[English reference](../../../en/components/argvus-web-apps/index.md)
