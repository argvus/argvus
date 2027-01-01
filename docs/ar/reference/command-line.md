---
title: سطر الأوامر
description: أمر argvus وأوامره الفرعية والأعلام المحفوظة لربطات المفاتيح ومكان تشغيل كل منها.
---

`/usr/bin/argvus` هي نقطة الدخول العامة لـ ARGVUS. إنه أحد برامج Rust التي تم إنشاؤها من صندوق `argvus-cli`. يتم تشغيل كل أمر فرعي داخل هذا البرنامج، أو تشغيل مساعد قابل للتنفيذ من دليل الأوامر، أو تشغيل برنامج نصي معبأ.

قم بتشغيل `argvus --help` للقائمة المثبتة مع الإصدار الخاص بك. تتم كتابة الأوامر الفرعية بدون `--` البادئة. يتم الاحتفاظ بنماذج `--` فقط عندما يستخدمها رابط المفاتيح أو إدخال سطح المكتب.

## مكان تشغيل كل أمر

- **قيد التشغيل:** الأمر عبارة عن مكتبة لمساحة العمل ويتم تشغيله داخل `argvus`. لا يوجد ملف قابل للتنفيذ منفصل. هذه هي `config`، `theme`، `i18n`، `keys`، `gpg`، `projects`، `ssh`، `terminal`، `system-monitor`، `network`، `bluetooth`، `focus status`، `widget-telemetry`، `tui-terminal`، `sensors` و `setup`.
- **المساعد:** ملف قابل للتنفيذ منفصل في `/usr/lib/argvus/commands/`، تم تثبيته بواسطة الحزمة `argvus`. هذه هي `control-center` (تطبيق طرفي)، `argvus-du` (تم إطلاقه مع `argvus du`) وتطبيقات GTK 4 `taskbar-calendar`، `removable-devices`، `focus` و `clock`.
- **خاص قابل للتنفيذ:** ملف قابل للتنفيذ تقوم بتثبيته حزمة أخرى في `/usr/lib/argvus/commands/`. `argvus` يبدأ تشغيله فقط. وتشمل هذه `session`، `start`، `tty`، `sessionctl`، `launcher`، `snippets`، `git`، `app-profiles-yazi-keymap`، `notifications`، `displayctl`، `firewall`، `accounts`، `taskbar-actions` و نقاط الدخول `greeter-*`.
- **البرنامج النصي:** برنامج نصي مُعبأ يعمل باستخدام `/bin/sh`. هذه هي أوامر البرنامج النصي Hyprland المدرجة أدناه.

يقوم `ARGVUS_COMMANDS_DIR` بتغيير دليل الأوامر للاختبارات وعمليات التحقق من `DESTDIR`. يتم البحث عن الملف القابل للتنفيذ الخاص الذي لم يتم العثور عليه هناك على `PATH`.

## نافذة واحدة لكل تطبيق

تحتفظ معظم تطبيقات ARGVUS بنافذة واحدة. عند تشغيل تطبيق مفتوح بالفعل، لا تُفتح نافذة ثانية: يركز Hyprland النافذة الموجودة (ويبدّل إلى مساحة عملها إذا كانت في مساحة أخرى) وينتهي الأمر الجديد دون فتح أي شيء. ينطبق ذلك على:

- أدوات الاختيار النصية التي تبدأ بـ `argvus launcher` و`clipboard` و`snippets` و`calculator` و`wallpapers`, `ai-agents` و`weather --tui`؛
- طبقات GTK `argvus clipboard --gui` و`argvus weather --gui`. هذه طبقات layer-shell بلا مساحة عمل خاصة، لذا لا يفعل الاستدعاء الثاني شيئاً: لا يفتح نسخة ولا يغلق الأولى. يملك `argvus weather-location` قفله الخاص؛
- `argvus control-center` و`argvus game-snake`؛
- الحزم المستقلة `argvus-connect` و`argvus-todo` و`argvus-backup` و`argvus-wellness`، التي تطبق القاعدة نفسها في مستودعاتها.

`argvus viewer` ليس في هذه القائمة: كل استدعاء يبدأ عملية جديدة ويفتح نافذة جديدة. `argvus files` يفتح هو أيضاً نافذة جديدة في كل مرة يبدأ فيها.

خارج Hyprland لا يمكن العثور على نافذة، لذلك يحسم ملف القفل `argvus-<name>.lock` في `$XDG_RUNTIME_DIR` (أو `/tmp` إذا لم يكن مضبوطاً) الأمر.

الاستثناءات: قد يفتح `argvus ferret` عدة نوافذ. ولا يقتصر `argvus terminal` و`argvus spf` و`argvus yazi` على نافذة واحدة.

## الأوامر الفرعية

| الأمر | يدير | ملاحظات |
| --- | --- | --- |
| `argvus config ...` | قيد المعالجة | نموذج التكوين وأدواته. تم الوصول إليه أيضًا بواسطة `theme-switch` و`effects-toggle`. |
| `argvus theme ...` | قيد المعالجة | `apply ID` هو مفتاح السمة (مثل `theme-switch`). إنشاءات السمات: `list` السمات المثبتة، `check DIRECTORY` سمة مقابل القوالب المثبتة، `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. راجع [المظهر والسمات](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | قيد المعالجة | الترجمات: `get DOMAIN KEY [name=value...]`، `locale`، `list`، `validate [LOCALE]`. |
| `argvus keys ...` | قيد المعالجة | مدير مفاتيح SSH. `gpg` هو اسم مستعار لأوامر GPG الفرعية. |
| `argvus gpg ...` | قيد المعالجة | مفاتيح GPG: `list`، `status`، `generate`، `export-public`، `export-private`، `import`، `import-private`، `delete`، `edit`، `keyserver`. |
| `argvus projects ...` | قيد المعالجة | منتقي المشروع، في الواجهة المختارة لـ ARGVUS Projects (`--gui` أو `--tui` لتشغيل واحد). |
| `argvus ssh ...` | قيد المعالجة | منتقي مضيف SSH، في الواجهة المختارة لـ ARGVUS SSH: `[--gui\|--tui]`، `open HOST`، `list`. باستثناء `list`، يحتاج إلى تشغيل خدمة SSH (`sshd.service` أو `sshd.socket`). |
| `argvus terminal ...` | قيد المعالجة | ملف تعريف محطة ARGVUS. |
| `argvus system-monitor ...` | قيد المعالجة | مراقب نظام btop؛ يحدد `--gpu` صناديق GPU فقط، ويقوم `--panel [--cpu|--mem|--gpu]` بتضمينها في غلاف ARGVUS TUI. |
| `argvus du` | مساعد (تطبيق المحطة) | يفتح ARGVUS Disk Use Analyzer في نافذة Kitty مخصصة ويقوم بتشغيل ncdu. |
| `argvus network ...` | قيد المعالجة | حالة NetworkManager وعناصر التحكم (يتم الاحتفاظ بـ `networkctl` كاسم مستعار). |
| `argvus bluetooth ...` | قيد المعالجة | حالة Bluetooth وعناصر التحكم (يتم الاحتفاظ بـ `bluetoothctl` كاسم مستعار). |
| `argvus widget-telemetry block ...` | قيد المعالجة | كتلة القياس عن بعد Taskbar. هذا هو المسار الساخن للشريط. || `argvus widget-telemetry toggle ...` | قيد المعالجة | يقوم بتشغيل وإيقاف كتل القياس عن بعد، وترتيبها. |
| `argvus game-snake` | خاص قابل للتنفيذ | لعبة Snake الطرفية، من مشروع `argvus-game-snake` المستقل، حزمة اختيارية. خارج المحطة يتم فتح واحدة. |
| `argvus connect` | خاص قابل للتنفيذ | ARGVUS Connect، وهو Google Drive كمجلد بصلاحية القراءة والكتابة، من الحزمة المستقلة `argvus-connect`، وهي حزمة اختيارية. إذا لم تكن مثبتة، يتوقف الأمر ويعرض طريقة تثبيتها (`sudo pacman -S argvus-connect`). الصيغ: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | خاص قابل للتنفيذ | ARGVUS TODO، مدير مهام محلي (مشاريع وأقسام ومهام) مع نافذة GTK وواجهة TUI، من الحزمة المستقلة `argvus-todo`، وهي حزمة اختيارية. إذا لم تكن مثبتة، يتوقف الأمر ويعرض طريقة تثبيتها (`sudo pacman -S argvus-todo`). الصيغ: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. تُمرَّر جميع الوسائط دون تغيير. |
| `argvus backup` | خاص قابل للتنفيذ | ARGVUS Backup، أداة نسخ احتياطي مبنية على restic مع نافذة GTK وواجهة TUI، من الحزمة المستقلة `argvus-backup`، وهي حزمة اختيارية. إذا لم تكن مثبتة، يتوقف الأمر ويعرض طريقة تثبيتها (`sudo pacman -S argvus-backup`). الصيغ: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. تُمرَّر جميع الوسائط دون تغيير. |
| `argvus wellness` | خاص قابل للتنفيذ | ARGVUS Wellness، تذكيرات بأخذ استراحة للعين وشرب الماء والحركة، مع نافذة GTK وواجهة TUI، من الحزمة المستقلة `argvus-wellness`، وهي حزمة اختيارية. إذا لم تكن مثبتة، يتوقف الأمر ويعرض طريقة تثبيتها (`sudo pacman -S argvus-wellness`). الصيغ: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. تُمرَّر جميع الوسائط دون تغيير. |
| `argvus viewer` | خاص قابل للتنفيذ | ARGVUS Viewer، عارض للصور وملفات PDF بنافذة GTK، من الحزمة المستقلة `argvus-viewer` التي يثبتها `argvus` بوصفها اعتمادية. عند عدم تثبيتها يتوقف الأمر ويعرض طريقة التثبيت (`sudo pacman -S argvus-viewer`). الصيغ: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. تُمرَّر جميع الوسائط دون تغيير. |
| `argvus files` | خاص قابل للتنفيذ | ARGVUS Files، مدير ملفات بنافذة GTK 4، من الحزمة المستقلة `argvus-files` التي يثبتها `argvus` بوصفها اعتمادية. عند عدم تثبيتها يتوقف الأمر ويعرض طريقة التثبيت (`sudo pacman -S argvus-files`). الصيغة: `argvus files [--select] [--split] [PATH...]`. تُمرَّر جميع الوسائط دون تغيير. |
| `argvus wallpapers [--gui\|--tui]` | موزِّع → نافذة GTK أو معرض الطرفية | ARGVUS Wallpapers، معرض الخلفيات. بدون علامة يفتح الواجهة المختارة لـ ARGVUS Wallpapers في واجهات التطبيقات (معرض الطرفية افتراضيًا)؛ يفتح `--tui` معرض الطرفية و`--gui` نافذة GTK، لتشغيل واحد فقط. |
| `argvus firewall` | خاص قابل للتنفيذ | ARGVUS Firewall، جدار الحماية لهذا الجهاز، بنافذة GTK وواجهة TUI، من حزمة `argvus-firewall`. بدون أمر يفتح الواجهة المختارة لـ ARGVUS Firewall. الصيغ: `argvus firewall [--gui\|--tui]`، و`on [--yes]`، و`off`، و`status [--json]`، و`rules`، و`apply FILE [--yes]`، و`export`. |
| `argvus control-center [page]` | مساعد (تطبيق المحطة) | يفتح مركز التحكم، أو يركز على النافذة المفتوحة بالفعل. |
| `argvus welcome [--if-needed]` | المرسل → مركز التحكم | يفتح صفحة الترحيب المدمجة في مركز التحكم. يتم فتح `--if-needed` مرة واحدة ما لم يتم تسجيل التقدم لكل مستخدم والذي تم بالفعل عرض الترحيب أو إكماله أو رفضه. |
| `argvus taskbar-calendar [args]` | تطبيق GTK 4 | الإعدادات الافتراضية هي `toggle`. |
| `argvus removable-devices [args]` | تطبيق GTK 4 | الإعدادات الافتراضية هي `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | تطبيق GTK 4 | ARGVUS التركيز المنبثق. مثيل واحد لكل جلسة. |
| `argvus focus status --taskbar [--follow]` | قيد المعالجة | يُصدر مؤشر شريط المهام Focus كـ Taskbar JSON؛ يتغير تدفق `--follow` بدون تحميل GTK. |
| `argvus capture ...` | الملفات التنفيذية الخاصة | لقطات الشاشة وتسجيل الشاشة وقراءة النص وسجل الالتقاط. انظر [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | تطبيق GTK 4 | ARGVUS الساعة المنبثقة. مثيل واحد لكل جلسة؛ `--background` يبقي التنبيهات نشطة بدون نافذة منبثقة. |
| `argvus loading-theme ...` | معبأة `splash` في `/usr/lib/argvus/loading-theme/splash` | تراكب عمليات إعادة التحميل المباشرة للجلسة؛ لا يستخدمه مفتاح السمة. |
| `argvus session`، `start`، `tty`، `sessionctl` | الملفات التنفيذية الخاصة | نقاط دخول الجلسة ووحدة التحكم بالجلسة. |
| `argvus greeter`، `greeter-session`، `greeter-tui`، `greeter-setup` | الملفات التنفيذية الخاصة | نقاط الدخول تحية. |
| `argvus accounts` | الملفات التنفيذية الخاصة | أدوات الحسابات. |
| `argvus launcher`، `snippets`، `git` | الملفات التنفيذية الخاصة | أدوات الإطلاق والمنتقي. |
| `argvus tui-terminal` | قيد المعالجة | المجمع الطرفي لتطبيقات TUI. |
| `argvus sensors` | قيد المعالجة | نظرة عامة على درجة الحرارة الحية من `sensors -j`. |
| `argvus virtualization [environment]` | قيد المعالجة | يعرض المشرف (hypervisor) لهذا الجهاز، أو `none` على العتاد الفعلي. يعرض `environment` متغيرات الجلسة للأجهزة الافتراضية (`ARGVUS_VIRTUALIZATION` و`ARGVUS_VM_RENDERER` و`AQ_NO_MODIFIERS`، ومع عرض البرامج `LIBGL_ALWAYS_SOFTWARE` و`ARGVUS_LOW_POWER`). راجع [الأجهزة الافتراضية](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | خاص قابل للتنفيذ | مساعد خريطة المفاتيح. |
| `argvus notifications`، `displayctl`، `taskbar-actions` | الملفات التنفيذية الخاصة | الإخطارات والعرض وإجراءات شريط المهام. |
| `argvus setup [options]` | قيد المعالجة | نسخ الإعدادات الافتراضية المعبأة في تكوين المستخدم. انظر أدناه. |

يتابع مؤشر الإشعارات وضع «عدم الإزعاج» في Dunst عبر `argvus notifications taskbar --follow`. عند تعذّر المراقبة عبر الأحداث، يشغّل شريط المهام أمر الحالة الحالي كل ثانيتين.

يستقبل مؤشر التسجيل الحالة من الأمر `argvus capture video status --taskbar --follow`، سطر JSON واحد لكل تغيير. عند تعذّر المراقبة بالأحداث، يشغّل شريط المهام الأمر `argvus capture video status` كل ثانية.

تتم إعادة توجيه الوسائط دون تغيير، بما في ذلك المسافات والقيم الفارغة. ينتمي الإدخال القياسي والإخراج والخطأ والإشارات وحالة الخروج إلى الأمر الذي يتم تشغيله. فشل اسم غير معروف مع تلميح لتشغيل `argvus --help`. الأمر الذي يتم تشغيله أثناء العملية يرفض وسيطة غير صالحة UTF-8 (حالة الخروج 2) بدلاً من تمرير قيمة تم تغييرها؛ الأوامر التي تقوم بتشغيل برنامج منفصل تتلقى البايتات دون تغيير.

## الأعلام والأسماء المستعارة

توجد هذه الأسماء بحيث تستمر روابط المفاتيح وإدخالات سطح المكتب والبرامج النصية القديمة في العمل. تفضل نموذج الأمر الفرعي في الكود الجديد.

| العلم أو الاسم المستعار | يعادل |
| --- | --- |
| `--control-center`، `--about`، `--default-apps` | `control-center` (مع صفحات `about` و`apps`) |
| `--printers`، `argvus printers` | `control-center printers` |
| صفحة `--displays`، `--monitors` | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`، `--terminal`، `--game-snake` | `system-monitor`، `terminal`، `game-snake` |
| `--calendar`، `--removable-devices`، `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | مدير الملفات (`spf`) |
| `--yazi`, `--yazy` | متصفح الملفات (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | يبدأ `tty` (لا تتم إعادة توجيه أي وسائط) |
| `--version`، `-V`، `version` | يطبع `ARGVUS <version>` |
| `help`، `--help`، `-h` | يطبع الاستخدام || `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`، `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

يقبل مركز التحكم علامات الصفحات القديمة كوسيطة أولى ويقوم بتعيينها لأسماء الصفحات. أمثلة: `--apps` يصبح `apps`، `--keyboard-layout` يصبح `locale`، و`--hostname` يصبح `system`.

## أوامر البرنامج النصي Hyprland

تعمل هذه البرامج النصية المجمعة ويتم استخدامها بواسطة تكوين Hyprland:

`ARGVUS Keybindings-hypr`، `ARGVUS Keybindings-launcher`، `scratchpad`، `spaces-switch`، `emoji-picker`، `toggle-sidebar`، `brightness-switch`، `toggle-mode`، `keep-awake [status|status-json|on|off|toggle]`، `hypr-power-menu`.

`argvus hypr-screenshot` هو الاسم السابق لـ `argvus capture`، وتُترجم خياراته إلى `argvus capture`. نسخة المستخدم من `hypr-screenshot.sh` تستبدل هذا المسار فقط. انظر [ARGVUS Capture](#argvus-capture).

يتجاوز البرنامج النصي الموجود في تكوين المستخدم البرنامج النصي المعبأ. ترتيب البحث: نسخة تكوين المستخدم، ثم نسخة بيانات ARGVUS، ثم نسخة الحالة، ثم النسخة التي تم إنشاؤها، وبعد ذلك فقط الملف المعبأ تحت `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / ابحث بالاسم أو بالكلمة المفتاحية   Enter إدراج   Ctrl+C نسخ   Ctrl+D المفضلة   Esc.

يبدأ على «الكل». تغيّر أسهم اليسار واليمين الفئة. في النسخة الطرفية (`--tui`) ينتقل Tab التركيز بين القائمة و«إدراج» و«نسخ» و«المفضلة»، ويعود Shift+Tab إلى الخلف؛ يشغّل Enter الزر المحدد، ومن القائمة يُدرج الرمز؛ وعند تحديد زر تختار أسهم اليسار واليمين لون البشرة. تتنقل أسهم الأعلى والأسفل في قائمة الرموز.

## أمثلة

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```

## الإعداد

يقوم `argvus setup` بنسخ الإعدادات الافتراضية المجمعة من `/usr/share/argvus/<app>` إلى `~/.config/argvus/data/<app>`، بحيث يمكنك تخصيصها. لا يقوم أبدًا بتحرير الملفات المجمعة.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

يتم الإبلاغ عن الوجهة الموجودة بالفعل وتركها بمفردها، ما لم يتم تحديد `--force`. باستخدام `--force`، تتم إعادة تسمية الدليل الحالي إلى `<name>.bak-<timestamp>` قبل النسخة.

يعد تطبيق `argvus` خاصًا: فهو ينسخ محتويات الدليل المعبأ الخاص به إلى جذر التكوين. نظرًا لوجود جذر التكوين بالفعل عند تشغيل الإعداد، يحتاج `--copy argvus` إلى `--force` في التعليمات البرمجية الحالية.

يقوم الإعداد بالتحقق من صحة كل خيار قبل أن يغير أي شيء. تم رفض أسماء التطبيقات غير الصالحة (فارغة، تبدأ بـ `.`، أو تحتوي على `/`).

## الجلسة وإعادة التحميل

يقوم `SUPER + SHIFT + R` بتشغيل `argvus sessionctl reload`. تطبق وحدة التحكم بالجلسة التكوين الذي تم إنشاؤه وتعيد تشغيل المكونات التي تمتلكها فقط. ولا ينسخ `/usr/share/argvus` إلى الدليل الرئيسي، ولا يستبدل ملف JSON المشوه.

## ضوء الليل

             ﻞﻴﻐﺸﺘﺑ ﻢﻗ ﻭﺃ **ﻲﻠﻴﻠﻟﺍ ءﻮﻀﻟﺍ < ﺕﺎﺷﺎﺸﻟﺍ < ﻝﺎﺧﺩﻹ﻿ﺍﻭ ﺐﺘﻜﻤﻟﺍ ﺢﻄﺳ** ﺢﺘﻓﺍ`argvus control-center displays night-light`      ﻝﻼ﻿ﺧ ﻦﻣ ﺔﺘﺑﺎﺜﻟﺍ ﺔﻴﻠﺤﻤﻟﺍ ﻝﻭﺍﺪﺠﻟﺍﻭ ﻱﻭﺪﻴﻟﺍ ﻂﻴﺸﻨﺘﻟﺍ ،ﺓﺭﺍﺮﺤﻟﺍ ﺔﺟﺭﺩ ﻦﻳﻮﻜﺘﺑ ﻢﻗ .`argvus config display night-light`                                                                        ﺮﻈﻧﺍ .[                                                                     ﻞﻴﻠﻟﺍ ءﻮﺿ](/docs/user-guide/night-light/)                                        .ﻞﻴﻐﺸﺘﻟﺍ ﺖﻗﻭ ﺕﺎﺒﻠﻄﺘﻣﻭ ،ﺔﻟﺎﺤﻟﺍﻭ ،ﺮﻣﺍﻭﻸ﻿ﻟ

يقوم `argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` بتشغيل أمر تفاعلي داخل إطار محطة ARGVUS المشترك. Ctrl+E يغلق الإطار؛ المتصل به يوفر التذييل المترجم. استخدم هذا داخل المحطة، أو عند تمرير الأمر إلى `argvus tui-terminal --term kitty -- ...`. يلتقط الإطار الفأرة دائمًا ويحتفظ بعشرة آلاف سطر من السجل. وعندما يطلب الأمر أحداث الفأرة، يمرّر الإطار النقرات والسحب وأحداث العجلة إليه. وفي الحالات الأخرى تمرّر عجلة الفأرة سجل الإطار لأمر على الشاشة الرئيسية (يعرض الرأس ↑ N، عدد الأسطر المرجوعة)، وترسل مفاتيح الأسهم إلى أمر بملء الشاشة. يحدد السحب بالزر الأيسر النص في منطقة المحتوى وينسخه إلى الحافظة عند ترك الزر. والكتابة أو اللصق تعيد العرض إلى الشاشة الحية.

يستخدم `argvus tui-terminal --term kitty --profile ai-agents` تكوين Kitty مخصصًا مع علامات تبويب مخفية واختصارات الحافظة فقط. يقوم المتصل بتوفير الأمر والعنوان؛ تتم معالجة وضع النافذة بواسطة قاعدة Hyprland للفئة `argvus-ai`.

## المشغّل والبحث

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

إعداد البحث: المفضلة, إظهار الملفات الحديثة, فهرسة أسماء الملفات, مجلد مفهرس, مجلد مستبعد, إيقاف الفهرسة مؤقتًا, تضمين الملفات المخفية, تقليل الرسوم المتحركة.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

افتح من مشغّل التطبيقات: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). اختر وضع التخطيط وترتيب النوافذ وموضع شريط المهام. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: اختيار. **Enter**: تطبيق. **Esc**: إغلاق. يحافظ تطبيق تخطيط جديد على خلفية الشاشة الحالية.

تعرض محددات السمات والأوضاع التقدم داخل نافذتها دون شاشة تحميل الجلسة. تُجهز مواضع شريط المهام النهائية قبل إعادة التحميل، وتُجمع عمليات إعادة التشغيل اللازمة في معاملة systemd واحدة.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

يتبع ARGVUS Lifecycle نصف قطر زوايا النوافذ الفعلي وإعدادات التمويه العامة في Hyprland. ويستخدم التلاشي عند تفعيل الحركات.

أثناء فتح Lifecycle، يمنع النقر والتمرير على سطح المكتب في جميع الشاشات ويعلّق اختصارات Hyprland العادية.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` تنقّل · `Tab` بدّل اللوحة · `/` البحث · `Esc` إغلاق

تتبع زوايا اللوحة إعداد تدوير الحواف المحدد في مركز التحكم أو محدد الوضع.

**ARGVUS الحافظة** · `argvus clipboard` · `Super + H` · `↑` `↓` (التنقل) · `/` (بحث) · `Enter` (نسخ) · `Delete` (مسح السجل) · `Esc` (إغلاق)

**ARGVUS الحافظة (TUI)** · `argvus clipboard --tui` · `↑` `↓` (التنقل) · الكتابة (بحث) · `Enter` (نسخ) · `Ctrl+D` (مسح السجل) · `Esc` (إغلاق)

**ARGVUS مهلة القفل** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (التنقل) · `Enter` (اختيار) · `Esc` (إغلاق)

**ARGVUS الطقس** · `argvus weather` · `Super + Shift + W` · الآن · الساعات الـ24 القادمة · 7 أيام

- `argvus weather --gui` · بالساعة / يوميًا · Tab علامات التبويب · ←/→ التنقل · R التجديد · L الموقع · U وحدة درجة الحرارة · Esc إغلاق
- `argvus weather --tui` · الآن / الساعات الـ24 القادمة / 7 أيام · `Tab` / `← →` علامات التبويب · `↑ ↓` تمرير · `R` تحديث · `L` الموقع · `Esc` إغلاق

الموقع · `argvus weather-location`

**الإجراءات** → **وحدة درجة الحرارة** · `Enter` · °C ↔ °F

## ARGVUS مولّد كلمات المرور

**ARGVUS مولّد كلمات المرور** · `argvus password-generator` · `Super + Shift + P` · قاذفة → **ARGVUS Password Generator**

Control Center → الإفادات → نموذج التطبيق → واجهات التطبيقات → ARGVUS Password Generator · TUI (التقصير) / GTK

- **عشوائي** · 8–100 المحارف · الأرقام · الرموز
- **كلمات** · 3–20 المقاطع · البدء بحرف كبير · استخدام كلمات كاملة
- **رمز PIN** · 3–12

`↑` `↓` / `Tab` التنقل · `←` `→` اختر نوع كلمة المرور / المحارف / المقاطع · `Enter` / `Space` الضحك

`C` **نسخ كلمة المرور** · `R` **توليد كلمة مرور جديدة** · `Esc` إغلاق

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

يفتح Enter الوكيل في نافذة منفصلة ويغلق المحدد.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · السجل

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

تحرّك الأسهم التحديد؛ و`/` أو الكتابة تبدأ البحث؛ و`Enter` يختار؛ و`Tab` يتنقل بين البحث والشبكة؛ و`Esc` يمسح البحث، ثم يعود، ثم يغلق.

### ARGVUS TUI

تفتح تطبيقات ARGVUS الطرفية في نوافذ عائمة في الوسط من دون علامات تبويب. يطمس المشغّل خلفيته عندما تكون الشفافية والتمويه مفعّلين.

**ARGVUS Emoji (TUI)** · 110 × 28 خلية

`Enter` إدراج · `Ctrl+C` نسخ

يمكنك النقر على فئة أو رمز تعبيري أو نجمته أو زر؛ وتمرّر عجلة الفأرة القائمة.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

يفتح `argvus capture` الطبقة. يفتح `region` الطبقة في الوضع المطابق. أما `window` و`monitor` و`all` فتنفذ فورًا: يلتقط `image` الصورة، ويبدأ `video toggle` التسجيل أو يوقفه مؤقتًا، ويقرأ `text` النص. يحفظ `video stop` التسجيل. يطبع `video status` سطر حالة واحدًا، ويبث `video status --taskbar --follow` حالة شريط المهام. يفتح `history` السجل بالواجهة المختارة في المظهر، ما لم تُمرَّر `--gui` أو `--tui`.

يقبل `--delay` القيم `0` أو `3` أو `5` أو `10` ثوانٍ. يطبع `argvus capture --help` طريقة الاستخدام. المفاتيح والتفضيلات والملفات موصوفة في [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

مرّر رمز النموذج مع `--lang` لعملية التقاط واحدة. يبقى التفضيل المحفوظ كما هو.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

يطلب `argvus ocr` بدون `--active-window` أو `--region` المنطقة من ARGVUS Capture. تُحدَّد المنطقة في ARGVUS Capture في وضع النص. لا يُستخدم `slurp`.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## الإملاء · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**التعرّف على الكلام** · GTK / TUI. اختر واجهة عرض النص من إعدادات واجهات التطبيقات. تبقى نافذة التسجيل في GTK.

- GTK · `Enter` إيقاف · `Esc` إلغاء
- GTK / TUI · `Enter` نسخ · `Esc` إغلاق
  > لم تنسخ النص المنسوخ. هل تريد الإغلاق؟

الميكروفون مكتوم. ألغِ كتمه لاستخدام الإملاء.

### أدوات مساعدة · `argvus-assistive-tools`

- قارئ الشاشة (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- التعرف على الكلام (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

يُعاد تشغيل Orca تلقائيًا عند تغيير لغة واجهة ARGVUS إذا كان يعمل.
