---
title: کمانڈ لائن
description: argvus کمانڈ، اس کی ذیلی کمانڈ، کی بائنڈنگ کے لیے رکھے گئے جھنڈے، اور جہاں ہر ایک چلتا ہے۔
---

`/usr/bin/argvus ` ARGVUS کا پبلک انٹری پوائنٹ ہے۔ یہ ایک زنگ پروگرام ہے جو ` argvus-cli` کریٹ سے بنایا گیا ہے۔ ہر ذیلی کمانڈ یا تو اس پروگرام کے اندر چلتا ہے، کمانڈ ڈائرکٹری سے ایک ہیلپر چلاتا ہے، یا پیکیجڈ اسکرپٹ چلاتا ہے۔

اپنے ورژن کے ساتھ انسٹال کردہ فہرست کے لیے `argvus --help ` چلائیں۔ ذیلی کمانڈز معروف `--` کے بغیر لکھے گئے ہیں۔ `--` فارم صرف اسی جگہ رکھے جاتے ہیں جہاں کی بائنڈنگ یا ڈیسک ٹاپ اندراج انہیں استعمال کرتا ہے۔

## جہاں ہر کمانڈ چلتا ہے۔- **عمل میں:** کمانڈ ورک اسپیس کی لائبریری ہے اور اندر چلتی ہے۔`argvus `. کوئی علیحدہ ایگزیکیوٹیبل موجود نہیں ہے۔ یہ ہیں۔` config `, ` theme `, ` i18n `, ` keys `, ` gpg `, ` projects `, `ssh`, ` terminal `, ` system-monitor `, ` network `, ` bluetooth `, ` focus status `, ` widget-telemetry `,` tui-terminal `، ` sensors ` اور ` setup`۔-
-
- **اسکرپٹ:** ایک پیک شدہ شیل اسکرپٹ  greeter-*  taskbar-actions  accounts  firewall  displayctl  notifications  app-profiles-yazi-keymap  git    snippets  launcher  sessionctl  tty  start  session  argvus  `/usr/lib/argvus/commands/`  clock  focus  removable-devices  taskbar-calendar  argvus du  argvus-du  control-center  ` argvus `   ` control-center `  ` argvus-du `  ` argvus du `  ` taskbar-calendar `  ` removable-devices `  ` focus `  ` clock ` `/usr/lib/argvus/commands/`  ` argvus `  ` session `  ` start `  ` tty `  ` sessionctl `  ` launcher `  ` snippets `  ` ssh `  ` git `  ` app-profiles-yazi-keymap `  ` notifications `  ` displayctl `  ` firewall `  ` accounts `  ` taskbar-actions `  ` greeter-*` `/bin/sh` کے ساتھ چلتی ہے۔ یہ ذیل میں درج ہائپرلینڈ اسکرپٹ کمانڈز ہیں۔

`ARGVUS_COMMANDS_DIR ` ٹیسٹ اور ` DESTDIR ` چیکس کے لیے کمانڈ ڈائرکٹری کو تبدیل کرتا ہے۔ ایک پرائیویٹ ایگزیکیوٹیبل جو وہاں نہیں ملا اسے ` PATH` پر دیکھا جاتا ہے۔

## ہر ایپلیکیشن کے لیے ایک ونڈو

زیادہ تر ARGVUS ایپلیکیشنز ایک ہی ونڈو رکھتی ہیں۔ دوبارہ چلانے سے دوسری ونڈو نہیں کھلتی۔ ونڈو پہلے سے کھلی ہو تو Hyprland اس پر فوکس کرتا ہے (اگر وہ کسی اور ورک اسپیس پر ہو تو وہیں چلا جاتا ہے) اور نئی کمانڈ کچھ کھولے بغیر ختم ہو جاتی ہے۔ یہ درج ذیل پر لاگو ہوتا ہے:

- `argvus launcher`، `clipboard`، `snippets`، `calculator`، `wallpapers`, `ai-agents` اور `weather --tui` سے شروع ہونے والے ٹرمینل پکرز؛
- GTK اوورلے `argvus clipboard --gui` اور `argvus weather --gui`۔ ان کا اپنا ورک اسپیس نہیں، اس لیے دوسری کال کچھ نہیں کرتی: نہ نقل کھولتی ہے اور نہ پہلی ونڈو بند کرتی ہے۔ `argvus weather-location` کا اپنا لاک ہے؛
- `argvus control-center` اور `argvus game-snake`؛
- آزاد پیکجز `argvus-connect`، `argvus-todo`، `argvus-backup` اور `argvus-wellness`، جو اپنے ریپوزٹریز میں یہی قاعدہ لاگو کرتے ہیں۔

`argvus viewer` اس فہرست میں شامل نہیں: ہر کال پر ایک نیا پروسیس شروع ہوتا ہے اور ایک نئی ونڈو کھلتی ہے۔ `argvus files` بھی ہر کال پر ایک نئی ونڈو کھولتی ہے۔

Hyprland کے باہر کوئی ونڈو نہیں ملتی، اس لیے `$XDG_RUNTIME_DIR` میں لاک فائل `argvus-<name>.lock` (سیٹ نہ ہو تو `/tmp`) فیصلہ کرتی ہے۔

استثنا: `argvus ferret` کئی ونڈوز کھول سکتا ہے۔ `argvus terminal`، `argvus spf` اور `argvus yazi` ایک ونڈو تک محدود نہیں ہیں۔

## ذیلی کمانڈز

| کمانڈ | رنز | نوٹس |
| --- | --- | --- |
| `argvus config ...` | عمل میں | کنفیگریشن ماڈل اور ٹولز۔ ` theme-switch ` اور ` effects-toggle` کے ذریعے بھی پہنچا۔ |
| `argvus theme ...` | عمل میں | ` apply ID ` تھیم سوئچ ہے (` theme-switch ` کی طرح)۔ تھیم بناتا ہے: ` list ` انسٹال کردہ تھیمز، ` check DIRECTORY ` انسٹال شدہ ٹیمپلیٹس کے خلاف ایک تھیم، ` render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`۔ دیکھیں [ظاہر اور تھیمز](/docs/developer-guide/subsystems/appearance-and-themes/)۔ |
| `argvus i18n ...` | عمل میں | ترجمہ: ` get DOMAIN KEY [name=value...]`, ` locale `, ` list `, ` validate [LOCALE]`۔ || ` argvus keys ...`                                            ۔ﺮﺠﯿﻨﻣ ﯽﮐ ﭻﯾﺍ ﺲﯾﺍ ﺲﯾﺍ | ﻞﻤﻋ ﺮﯾﺯ | ` gpg`GPG ۔ﮯﮨ ﻡﺎﻧ ﯽﻓﺮﻋ ﮏﯾﺍ ﮯﯿﻟ ﮯﮐ ﺯﮉﻧﺎﻤﮐ ﯽﻠﯾﺫ |
| `argvus gpg ...` | In-process | GPG keys: ` list `, ` status `, ` generate `, ` export-public `, ` export-private `, ` import `, ` import-private `, ` delete `, ` edit `, ` keyserver`. |
| `argvus projects ...` | عمل میں | پروجیکٹ چننے والا، ARGVUS Projects کے لیے منتخب انٹرفیس میں (ایک رن کے لیے `--gui` یا `--tui`)۔ |
| `argvus ssh ...` | عمل میں | SSH ہوسٹ چننے والا، ARGVUS SSH کے لیے منتخب انٹرفیس میں: `[--gui\|--tui]`، `open HOST`، `list`۔ `list` کے علاوہ اسے SSH سروس (`sshd.service` یا `sshd.socket`) کا چلنا ضروری ہے۔ |
| `argvus terminal ...` | عمل میں | ARGVUS ٹرمینل پروفائل۔ |
| `argvus system-monitor ...` | عمل میں | btop سسٹم مانیٹر؛ `--gpu ` صرف GPU باکسز کو منتخب کرتا ہے، اور `--panel [--cpu|--mem|--gpu]` اسے ARGVUS TUI شیل میں سرایت کرتا ہے۔ |
| `argvus du ` | مددگار (ٹرمینل ایپلی کیشن) | ایک وقف کٹی ونڈو میں ARGVUS ڈسک کے استعمال کے تجزیہ کار کو کھولتا ہے اور ncdu چلاتا ہے۔ || ` argvus network ...` | عمل میں | نیٹ ورک مینیجر کی حیثیت اور کنٹرولز (` networkctl ` کو بطور عرف رکھا جاتا ہے)۔ || ` argvus bluetooth ...` | عمل میں | بلوٹوتھ کی حیثیت اور کنٹرولز (` bluetoothctl ` کو بطور عرف رکھا جاتا ہے)۔ || ` argvus widget-telemetry block ...` | عمل میں | وے بار ٹیلی میٹری بلاک۔ یہ بار کا گرم راستہ ہے۔ || ` argvus widget-telemetry toggle ...` | عمل میں | ٹیلی میٹری بلاکس کو آن اور آف کرتا ہے، اور ان کا آرڈر۔ |
| `argvus game-snake ` | پرائیویٹ ایگزیکیوٹیبل | ٹرمینل سانپ گیم، آزاد ` argvus-game-snake` پروجیکٹ سے، ایک اختیاری پیکیج۔ ٹرمینل کے باہر یہ ایک کھولتا ہے۔ |
| `argvus connect` | پرائیویٹ ایگزیکیوٹیبل | ARGVUS Connect، پڑھنے اور لکھنے کی اجازت والے فولڈر کے طور پر Google Drive، آزاد `argvus-connect` پیکیج سے، ایک اختیاری پیکیج۔ انسٹال نہ ہونے پر کمانڈ رک جاتی ہے اور انسٹال کرنے کا طریقہ دکھاتی ہے (`sudo pacman -S argvus-connect`)۔ شکلیں: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`۔ |
| `argvus todo` | پرائیویٹ ایگزیکیوٹیبل | ARGVUS TODO، مقامی طور پر چلنے والا ٹاسک مینیجر (پروجیکٹس، سیکشنز اور ٹاسکس) جس میں GTK ونڈو اور TUI ہے، آزاد `argvus-todo` پیکیج سے، ایک اختیاری پیکیج۔ انسٹال نہ ہونے پر کمانڈ رک جاتی ہے اور انسٹال کرنے کا طریقہ دکھاتی ہے (`sudo pacman -S argvus-todo`)۔ شکلیں: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`۔ تمام آرگومنٹس بغیر تبدیلی کے آگے بھیجے جاتے ہیں۔ |
| `argvus backup` | پرائیویٹ ایگزیکیوٹیبل | ARGVUS Backup، restic پر مبنی بیک اپ ٹول جس میں GTK ونڈو اور TUI ہے، آزاد `argvus-backup` پیکیج سے، ایک اختیاری پیکیج۔ انسٹال نہ ہونے پر کمانڈ رک جاتی ہے اور انسٹال کرنے کا طریقہ دکھاتی ہے (`sudo pacman -S argvus-backup`)۔ شکلیں: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`۔ تمام آرگومنٹس بغیر تبدیلی کے آگے بھیجے جاتے ہیں۔ |
| `argvus wellness` | پرائیویٹ ایگزیکیوٹیبل | ARGVUS Wellness، آنکھوں کے وقفے، پانی اور حرکت کی یاددہانیاں، جس میں GTK ونڈو اور TUI ہے، آزاد `argvus-wellness` پیکیج سے، ایک اختیاری پیکیج۔ انسٹال نہ ہونے پر کمانڈ رک جاتی ہے اور انسٹال کرنے کا طریقہ دکھاتی ہے (`sudo pacman -S argvus-wellness`)۔ شکلیں: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`۔ تمام آرگومنٹس بغیر تبدیلی کے آگے بھیجے جاتے ہیں۔ |
| `argvus viewer` | پرائیویٹ ایگزیکیوٹیبل | ARGVUS Viewer، GTK ونڈو کے ساتھ امیج اور PDF ویور، آزاد پیکج `argvus-viewer` سے، جسے `argvus` بطور انحصار انسٹال کرتا ہے۔ نصب نہ ہو تو کمانڈ رک جاتی ہے اور انسٹال کا طریقہ دکھاتی ہے (`sudo pacman -S argvus-viewer`)۔ شکلیں: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`۔ تمام آرگیومنٹس بغیر تبدیلی کے آگے بھیجے جاتے ہیں۔ |
| `argvus files` | پرائیویٹ ایگزیکیوٹیبل | ARGVUS Files، GTK 4 ونڈو کے ساتھ فائل مینیجر، آزاد پیکج `argvus-files` سے، جسے `argvus` بطور انحصار انسٹال کرتا ہے۔ انسٹال نہ ہو تو کمانڈ رک جاتی ہے اور انسٹال کرنے کا طریقہ دکھاتی ہے (`sudo pacman -S argvus-files`)۔ شکلیں: `argvus files [--select] [--split] [PATH...]`۔ تمام آرگیومنٹس بغیر تبدیلی کے آگے بھیجے جاتے ہیں۔ |
| `argvus wallpapers [--gui\|--tui]` | ڈسپیچر → GTK ونڈو یا ٹرمینل گیلری | ARGVUS Wallpapers، وال پیپر گیلری۔ فلیگ کے بغیر یہ ایپلی کیشن انٹرفیس میں ARGVUS Wallpapers کے لیے چُنا گیا انٹرفیس کھولتا ہے (ڈیفالٹ طور پر ٹرمینل گیلری)؛ `--tui` ٹرمینل گیلری اور `--gui` GTK ونڈو صرف ایک بار کے لیے کھولتا ہے۔ |
| `argvus firewall` | پرائیویٹ ایگزیکیوٹیبل | ARGVUS Firewall، اس کمپیوٹر کا فائر وال، GTK ونڈو اور TUI کے ساتھ، `argvus-firewall` پیکج سے۔ کمانڈ کے بغیر یہ ARGVUS Firewall کے لیے منتخب انٹرفیس کھولتا ہے۔ شکلیں: `argvus firewall [--gui\|--tui]`، `on [--yes]`، `off`، `status [--json]`، `rules`، `apply FILE [--yes]`، `export`۔ |
| `argvus control-center [page]` | مددگار (ٹرمینل ایپلی کیشن) | کنٹرول سینٹر کھولتا ہے، یا پہلے سے کھلی ہوئی ونڈو کو فوکس کرتا ہے۔ |
| `argvus welcome [--if-needed]` | ڈسپیچر → کنٹرول سینٹر | کنٹرول سینٹر میں انٹیگریٹڈ ویلکم پیج کھولتا ہے۔ `--if-needed` ایک بار کھلتا ہے جب تک کہ فی صارف پیش رفت ریکارڈ نہ کرے کہ ویلکم پہلے سے ظاہر، مکمل یا برخاست کر دیا گیا ہے۔ |
| `argvus taskbar-calendar [args]` | GTK 4 ایپلیکیشن | ` toggle` پر ڈیفالٹس۔ |
| `argvus removable-devices [args]` | GTK 4 ایپلیکیشن | ` menu` پر ڈیفالٹس۔ |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 ایپلیکیشن | ARGVUS فوکس پاپ اپ۔ فی سیشن ایک مثال۔ |
| `argvus focus status --taskbar [--follow]` | عمل میں | فوکس ٹاسک بار کے اشارے کو Taskbar JSON کے طور پر خارج کرتا ہے۔ `--follow` GTK لوڈ کیے بغیر تبدیلیاں کرتا ہے۔ |
| `argvus capture ...` | نجی ایگزیکیوٹیبلز | اسکرین شاٹس، اسکرین ریکارڈنگ، متن پڑھنا اور کیپچر کی سرگزشت۔ دیکھیں [ARGVUS Capture](#argvus-capture)۔ |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 ایپلیکیشن | ARGVUS کلاک پاپ اپ۔ فی سیشن ایک مثال؛ `--background` بغیر کسی پاپ اپ کے الارم کو متحرک رکھتا ہے۔ |
| `argvus loading-theme ...` | پیک شدہ ` splash ` `/usr/lib/argvus/loading-theme/splash` پر | براہ راست سیشن دوبارہ لوڈ ہونے کا اوورلے؛ ایک تھیم سوئچ اسے استعمال نہیں کرتا ہے۔ |
| `argvus session `, ` start `, ` tty `, ` sessionctl` | پرائیویٹ ایگزیکیوٹیبلز | سیشن انٹری پوائنٹس اور سیشن کنٹرولر۔ |
| `argvus greeter `, ` greeter-session `, ` greeter-tui `, ` greeter-setup` | پرائیویٹ ایگزیکیوٹیبلز | گریٹر انٹری پوائنٹس۔ |
| `argvus accounts` | پرائیویٹ ایگزیکیوٹیبلز | اکاؤنٹس کے ٹولز۔ |
| `argvus launcher `, ` snippets `, ` git` | پرائیویٹ ایگزیکیوٹیبلز | لانچر اور چننے والے ٹولز۔ |
| `argvus tui-terminal` | عمل میں | TUI ایپلی کیشنز کے لیے ٹرمینل ریپر۔ |
| `argvus sensors ` | عمل میں | ` sensors -j` سے براہ راست درجہ حرارت کا جائزہ۔ |
| `argvus virtualization [environment]` | عمل میں | اس مشین کا ہائپروائزر دکھاتا ہے، فزیکل ہارڈویئر پر `none`۔ `environment` ورچوئل مشینوں کے سیشن متغیرات دکھاتا ہے (`ARGVUS_VIRTUALIZATION`، `ARGVUS_VM_RENDERER`، `AQ_NO_MODIFIERS`، اور سافٹ ویئر رینڈرنگ کے ساتھ `LIBGL_ALWAYS_SOFTWARE` اور `ARGVUS_LOW_POWER`)۔ دیکھیں [ورچوئل مشینیں](/docs/user-guide/virtual-machines/)۔ |
| `app-profiles-yazi-keymap` | پرائیویٹ ایگزیکیوٹیبل | کلیدی نقشہ مددگار۔ |
| `argvus notifications `, ` displayctl `, ` taskbar-actions` | پرائیویٹ ایگزیکیوٹیبلز | اطلاعات، ڈسپلے اور ٹاسک بار کے اعمال۔ |
| `argvus setup [options]` | عمل میں | پیکیج شدہ ڈیفالٹس کو صارف کی ترتیب میں کاپی کرتا ہے۔ نیچے دیکھیں۔ |

اطلاعات کا اشارہ `argvus notifications taskbar --follow` کے ذریعے Dunst کے «پریشان نہ کریں» موڈ پر نظر رکھتا ہے۔ ایونٹس کی نگرانی دستیاب نہ ہو تو ٹاسک بار ہر دو سیکنڈ بعد موجودہ اسٹیٹس کمانڈ چلاتا ہے۔

ریکارڈنگ کا اشاریہ `argvus capture video status --taskbar --follow` سے حالت وصول کرتا ہے، ہر تبدیلی کے لیے ایک JSON سطر۔ جب واقعات کی نگرانی دستیاب نہ ہو، ٹاسک بار ہر سیکنڈ `argvus capture video status` چلاتا ہے۔

آرگیومینٹس بغیر تبدیلی کے آگے بھیجے جاتے ہیں، بشمول خالی جگہیں اور خالی اقدار۔ معیاری ان پٹ، آؤٹ پٹ، ایرر، سگنلز اور ایگزٹ اسٹیٹس کا تعلق اس کمانڈ سے ہے جو چلتی ہے۔ ایک نامعلوم نام `argvus --help` چلانے کے اشارے کے ساتھ ناکام ہو جاتا ہے۔ ایک کمانڈ جو عمل میں چلتی ہے اس دلیل سے انکار کرتی ہے جو درست نہیں ہے UTF-8 (ایگزٹ اسٹیٹس 2) بدلی ہوئی قدر کو منتقل کرنے کے بجائے؛ کمانڈز جو ایک الگ پروگرام چلاتے ہیں بائٹس کو بغیر کسی تبدیلی کے وصول کرتے ہیں۔

## جھنڈے اور عرفی نام

یہ نام موجود ہیں تاکہ کی بائنڈنگز، ڈیسک ٹاپ اندراجات اور پرانے اسکرپٹ کام کرتے رہیں۔ نئے کوڈ میں سب کمانڈ فارم کو ترجیح دیں۔

| جھنڈا یا عرف | مساوی |
| --- | --- |
| `--control-center `, `--about `, `--default-apps ` | ` control-center ` (` about ` اور ` apps` صفحات کے ساتھ) |
| `--printers`, `argvus printers` | `control-center printers` |
| `--displays `, `--monitors ` صفحہ | ` control-center displays` |
| `--network-interfaces ` | ` control-center network interfaces` |
| `--system-monitor `, `--terminal `, `--game-snake ` | ` system-monitor `, ` terminal `, ` game-snake` |
| `--calendar `, `--removable-devices `, `--storage ` | ` taskbar-calendar `, ` removable-devices` |
| `--focus `, `--clock ` | ` focus `, ` clock` |
| `--spf `, `--superfile ` | فائل مینیجر (` spf`) |
| `--yazi `, `--yazy ` | فائل براؤزر (` yazi`) |
| `--setup ` | ` setup` |
| `--start-desktop ` | ` tty` شروع ہوتا ہے (کوئی دلائل آگے نہیں بھیجے جاتے ہیں) |
| `--version `, `-V `, ` version ` | پرنٹس ` ARGVUS <version>` |
| `help `, `--help `, `-h ` | استعمال پرنٹ کرتا ہے || ` networkctl `, ` bluetoothctl ` | ` network `, ` bluetooth` |
| `widget-telemetry-toggle `, ` widget-telemetry-block ` | ` widget-telemetry toggle `, ` widget-telemetry block` |
| `theme-switch ` | ` config theme-apply` |
| `effects-toggle ` | ` config effects` |

:ﮟﯿﻟﺎﺜﻣ ۔ﮯﮨ ﺎﺗﮌﻮﺟ ﮯﺳ ﮞﻮﻣﺎﻧ ﺞﯿﭘ ﮟﯿﮩﻧﺍ ﺭﻭﺍ ﮯﮨ ﺎﺗﺮﮐ ﻝﻮﺒﻗ ﻮﮐ ﺰﮕﯿﻠﻓ ﺞﯿﭘ ﯽﻧﺍﺮﭘ ﺮﭘ ﺭﻮ `--apps` becomes ` apps `, `--keyboard-layout ` becomes ` locale `, and `--hostname ` becomes ` system`.

## ﺯﮉﻧﺎﻤﮐ ﭧﭘﺮﮑﺳﺍ

یہ پیکڈ اسکرپٹس چلاتے ہیں اور ہائپرلینڈ کنفیگریشن کے ذریعہ استعمال ہوتے ہیں: system  --hostname  locale  --keyboard-layout  apps  --apps  apps  --keyboard-layout  locale  --hostname  system `ARGVUS Keybindings-hypr `, ` ARGVUS Keybindings-launcher `, ` scratchpad `, ` spaces-switch `, ` toggle-sidebar `, ` brightness-switch `, ` toggle-mode `, ` keep-awake `, ` hypr-power-menu`.

`argvus hypr-screenshot` پرانا نام ہے `argvus capture` کا، اور اس کے آپشنز `argvus capture` میں ترجمہ ہو جاتے ہیں۔ آپ کی یوزر کاپی `hypr-screenshot.sh` صرف اسی راستے کی جگہ لیتی ہے۔ دیکھیں [ARGVUS Capture](#argvus-capture)۔

صارف کی ترتیب میں ایک اسکرپٹ پیک شدہ کو اوور رائیڈ کرتا ہے۔ تلاش کی ترتیب: صارف کی کنفیگریشن کاپی، پھر ARGVUS ڈیٹا کاپی، پھر اسٹیٹ کاپی، پھر جنریٹڈ کاپی، اور صرف اس کے بعد `/usr/share/argvus` کے تحت پیک کردہ فائل۔## مثالیں۔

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

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / نام یا کلیدی لفظ سے تلاش کریں   Enter داخل کریں   Ctrl+C نقل کریں   Ctrl+D پسندیدہ   Esc.

منتخب کنندہ تمام کے ٹیب پر کھلتا ہے۔ بائیں اور دائیں تیر والے بٹنوں سے زمرہ بدلیں۔ ٹرمینل ورژن (`--tui`) میں Tab فوکس کو فہرست، داخل کریں، نقل کریں اور پسندیدہ کے درمیان گھماتا ہے؛ Shift+Tab الٹی سمت میں جاتا ہے۔ Enter فوکس والا بٹن چلاتا ہے؛ فہرست سے ایموجی داخل کرتا ہے۔ جب کوئی بٹن فوکس میں ہو تو بائیں اور دائیں تیر والے بٹن جلد کا رنگ منتخب کرتے ہیں۔ اوپر اور نیچے والے تیر والے بٹنوں سے ایموجی کی فہرست میں منتقل ہوں۔

## سیٹ اپ `argvus setup` پیکڈ ڈیفالٹس کو `/usr/share/argvus/<app>` سے `~/.config/argvus/data/<app>` میں کاپی کرتا ہے، تاکہ آپ انہیں اپنی مرضی کے مطابق بنا سکیں۔ یہ کبھی بھی پیک شدہ فائلوں میں ترمیم نہیں کرتا ہے۔

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

ایک منزل جو پہلے سے موجود ہے اس کی اطلاع دی جاتی ہے اور اسے تنہا چھوڑ دیا جاتا ہے، جب تک کہ `--force ` نہ دیا جائے۔ `--force ` کے ساتھ، موجودہ ڈائریکٹری کا نام کاپی سے پہلے `<name>.bak-<timestamp>` رکھ دیا گیا ہے۔

`argvus ` ایپ خاص ہے: یہ اپنی پیکڈ ڈائرکٹری کے مواد کو کنفیگریشن روٹ میں کاپی کرتی ہے۔ چونکہ سیٹ اپ کے چلنے پر کنفیگریشن روٹ پہلے سے موجود ہے، `--copy argvus ` کو موجودہ کوڈ میں `--force` کی ضرورت ہے۔

سیٹ اپ کسی بھی چیز کو تبدیل کرنے سے پہلے ہر آپشن کی توثیق کرتا ہے۔ غلط ایپ کے نام (خالی، `.` سے شروع ہونے والے، یا `/` پر مشتمل) کو مسترد کر دیا گیا ہے۔

## سیشن اور دوبارہ لوڈ کریں۔

`SUPER + SHIFT + R ` ` argvus sessionctl reload ` چلاتا ہے۔ سیشن کنٹرولر تیار کردہ کنفیگریشن کو لاگو کرتا ہے اور صرف ان اجزاء کو دوبارہ شروع کرتا ہے جو اس کی ملکیت ہیں۔ یہ `/usr/share/argvus` کو ہوم ڈائرکٹری میں کاپی نہیں کرتا ہے، اور یہ ایک خراب JSON فائل کو تبدیل نہیں کرتا ہے۔

## نائٹ لائٹ

**ڈیسک ٹاپ اور ان پٹ> ڈسپلے> نائٹ لائٹ** کھولیں یا `argvus control-center displays night-light ` چلائیں۔ ` argvus config display night-light` کے ذریعے درجہ حرارت، دستی ایکٹیویشن اور فکسڈ لوکل شیڈول کو ترتیب دیں۔ کمانڈز، حالت اور رن ٹائم کے تقاضوں کے لیے [نائٹ لائٹ](/docs/user-guide/night-light/) دیکھیں۔

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` مشترکہ ARGVUS ٹرمینل فریم کے اندر ایک انٹرایکٹو کمانڈ چلاتا ہے۔ Ctrl+E فریم کو بند کرتا ہے۔ اس کا کالر مقامی فوٹر فراہم کرتا ہے۔ اسے ٹرمینل کے اندر استعمال کریں، یا ` argvus tui-terminal --term kitty -- ...` کو بھیجی گئی کمانڈ کے طور پر۔ فریم ماؤس کو ہمیشہ پکڑتا ہے اور 10,000 سطروں کی تاریخ رکھتا ہے۔ جب کمانڈ ماؤس رپورٹنگ کی درخواست کرے تو فریم کلکس، ڈریگ اور وہیل ایونٹس اسے بھیجتا ہے۔ ورنہ مرکزی اسکرین کی کمانڈ کے لیے وہیل فریم کی تاریخ کو اسکرول کرتا ہے (ہیڈر میں “↑ N” دکھائی دیتا ہے، یعنی کتنی سطریں پیچھے گئیں)، اور فل اسکرین کمانڈ کو تیر کی کلیدیں بھیجتا ہے۔ بائیں بٹن کا ڈریگ مواد کے علاقے میں متن منتخب کرتا ہے اور بٹن چھوڑنے پر کلپ بورڈ میں کاپی کرتا ہے۔ کلید ٹائپ کرنے یا پیسٹ کرنے سے لائیو اسکرین پر واپسی ہوتی ہے۔` argvus tui-terminal --term kitty --profile ai-agents ` پوشیدہ ٹیبز اور صرف کلپ بورڈ شارٹ کٹس کے ساتھ ایک سرشار کٹی کنفیگریشن کا استعمال کرتا ہے۔ کال کرنے والا کمانڈ اور ٹائٹل فراہم کرتا ہے۔ ونڈو پلیسمنٹ کلاس ` argvus-ai` کے لیے Hyprland اصول کے ذریعے سنبھالی جاتی ہے۔

## لانچر اور تلاش

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

تلاش ترتیب دیں: پسندیدہ, حالیہ فائلیں دکھائیں, فائل ناموں کی اشاریہ سازی, اشاریہ شدہ فولڈر, خارج شدہ فولڈر, اشاریہ سازی روکیں, پوشیدہ فائلیں شامل کریں, حرکت پذیری کم کریں.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

ایپلیکیشن لانچر سے کھولیں: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). لے آؤٹ موڈ، ونڈوز کی ترتیب اور ٹاسک بار کی جگہ منتخب کریں۔ **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: منتخب کریں. **Enter**: لاگو کریں. **Esc**: بند کریں. لے آؤٹ لاگو کرنے پر موجودہ وال پیپر برقرار رہتا ہے۔

تھیم اور موڈ منتخب کرنے والی ونڈوز سیشن اسپلش کے بغیر پیش رفت دکھاتی ہیں۔ دوبارہ لوڈ کرنے سے پہلے ٹاسک بار کی حتمی جگہ تیار ہوتی ہے اور ضروری ری اسٹارٹ ایک systemd ٹرانزیکشن میں جمع کیے جاتے ہیں۔

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle ونڈو کے کناروں کے مؤثر رداس اور Hyprland کی عمومی دھندلاہٹ کی ترتیبات پر عمل کرتا ہے۔ اینیمیشن فعال ہونے پر ہمیشہ فیڈ استعمال ہوتا ہے۔

Lifecycle کھلا ہو تو تمام مانیٹروں پر ڈیسک ٹاپ کے کلک اور اسکرول رک جاتے ہیں اور Hyprland کے عام شارٹ کٹ معطل رہتے ہیں۔

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` نیویگیٹ کریں · `Tab` پینل بدلیں · `/` تلاش · `Esc` بند کریں

پینل کے کونے کنٹرول سینٹر یا موڈ سلیکٹر میں مقرر کردہ گولائی کے مطابق ہوتے ہیں۔

**ARGVUS کلپ بورڈ** · `argvus clipboard` · `Super + H` · `↑` `↓` (نیویگیٹ کریں) · `/` (تلاش کریں) · `Enter` (کاپی کریں) · `Delete` (تاریخ صاف کریں) · `Esc` (بند کریں)

**ARGVUS کلپ بورڈ (TUI)** · `argvus clipboard --tui` · `↑` `↓` (نیویگیٹ کریں) · لکھیں (تلاش کریں) · `Enter` (کاپی کریں) · `Ctrl+D` (تاریخ صاف کریں) · `Esc` (بند کریں)

**ARGVUS لاک کی مہلت** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (نیویگیٹ کریں) · `Enter` (منتخب کریں) · `Esc` (بند کریں)

**ARGVUS موسم** · `argvus weather` · `Super + Shift + W` · ابھی · اگلے 24 گھنٹے · 7 دن

- `argvus weather --gui` · فی گھنٹہ / روزانہ · Tab ٹیب · ←/→ نیویگیٹ کریں · R خوشی · L جگہ · U درجہ حرارت کی اکائی · Esc بند کریں
- `argvus weather --tui` · ابھی / اگلے 24 گھنٹے / 7 دن · `Tab` / `← →` ٹیب · `↑ ↓` اسکرول · `R` تازہ کریں · `L` مقام · `Esc` بند کریں

جگہ · `argvus weather-location`

**کارروائیاں** → **درجہ حرارت کی اکائی** · `Enter` · °C ↔ °F

`argvus keep-awake [status|status-json|on|off|toggle]`

## ARGVUS پاس ورڈ جنریٹر

**ARGVUS پاس ورڈ جنریٹر** · `argvus password-generator` · `Super + Shift + P` · لانچ → **ARGVUS Password Generator**

Control Center → غیر متصل → جگہ → ایپلی کیشن انٹرفیس → ARGVUS Password Generator · TUI (طے شدہ) / GTK

- **بے ترتیب** · 8–100 حروف · اعداد · علامتیں
- **الفاظ** · 3–20 حصے · بڑے حرف سے شروع کریں · مکمل الفاظ استعمال کریں
- **پن** · 3–12

`↑` `↓` / `Tab` نیویگیٹ کریں · `←` `→` پاس ورڈ کی قسم منتخب کریں / حروف / حصے · `Enter` / `Space` رنگ

`C` **پاس ورڈ کاپی کریں** · `R` **نیا پاس ورڈ بنائیں** · `Esc` بند کریں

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

Enter ایجنٹ کو الگ ونڈو میں کھولتا ہے اور انتخاب کنندہ بند کر دیتا ہے۔

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · تاریخ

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

تیر والے بٹن انتخاب منتقل کرتے ہیں؛ `/` یا ٹائپ کرنے سے تلاش ہوتی ہے؛ `Enter` منتخب کرتا ہے؛ `Tab` تلاش اور گرِڈ کے درمیان جاتا ہے؛ `Esc` تلاش صاف کرتا ہے، پھر واپس جاتا ہے، پھر بند کرتا ہے۔

### ARGVUS TUI

ARGVUS TUI ایپس مرکز میں تیرتی ہوئی، بغیر ٹیب والی ونڈوز میں کھلتی ہیں۔ جب شفافیت اور دھندلاہٹ فعال ہوں تو لانچر کا پس منظر دھندلا ہوتا ہے۔

**ARGVUS Emoji (TUI)** · 110 × 28 خانے

`Enter` داخل کریں · `Ctrl+C` نقل کریں

زمرے، ایموجی، اس کے ستارے یا کسی بٹن پر کلک کریں؛ ماؤس کا وہیل فہرست کو سکرول کرتا ہے۔

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` اوورلے کھولتا ہے۔ `region` اوورلے کو متعلقہ موڈ میں کھولتا ہے۔ `window`، `monitor` اور `all` فوراً عمل کرتے ہیں: `image` تصویر لیتا ہے، `video toggle` ریکارڈنگ شروع یا وقفے پر کرتا ہے، اور `text` متن پڑھتا ہے۔ `video stop` ریکارڈنگ محفوظ کرتا ہے۔ `video status` ایک حالت کی سطر پرنٹ کرتا ہے، اور `video status --taskbar --follow` ٹاسک بار کی حالت سٹریم کرتا ہے۔ `history` کیپچر کی سرگزشت ظاہری شکل میں منتخب انٹرفیس میں کھولتا ہے، جب تک `--gui` یا `--tui` نہ دیا جائے۔

`--delay` قیمتیں `0`، `3`، `5` یا `10` سیکنڈ قبول کرتا ہے۔ `argvus capture --help` استعمال کا طریقہ پرنٹ کرتا ہے۔ کیز، ترجیحات اور فائلیں [ARGVUS Capture](/docs/components/argvus-capture/) میں بیان ہیں۔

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

ایک کیپچر کے لیے `--lang` کے ساتھ ماڈل کا کوڈ دیں۔ محفوظ ترجیح برقرار رہتی ہے۔

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` بغیر `--active-window` یا `--region` کے ARGVUS Capture سے علاقہ مانگتا ہے۔ علاقہ ARGVUS Capture میں متن کے موڈ میں منتخب ہوتا ہے۔ `slurp` استعمال نہیں ہوتا۔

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

## املا · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**تقریر کی شناخت** · GTK / TUI. نقل شدہ متن کا انٹرفیس ایپلیکیشن انٹرفیسز میں منتخب کریں۔ ریکارڈنگ اشارہ GTK استعمال کرتا ہے۔

- GTK · `Enter` روکیں · `Esc` منسوخ
- GTK / TUI · `Enter` کاپی کریں · `Esc` بند کریں
  > آپ نے نقل شدہ متن کاپی نہیں کیا۔ کیا آپ واقعی ونڈو بند کرنا چاہتے ہیں؟

مائیکروفون خاموش ہے۔ املا استعمال کرنے کے لیے اسے دوبارہ فعال کریں۔

### معاون ٹولز · `argvus-assistive-tools`

- اسکرین ریڈر (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- گفتار کی شناخت (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

اگر Orca چل رہا ہو تو ARGVUS انٹرفیس کی زبان بدلنے پر یہ خودکار طور پر دوبارہ شروع ہوتا ہے۔
