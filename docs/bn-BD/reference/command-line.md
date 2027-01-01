---
title: কমান্ড লাইন
description: আরগভাস কমান্ড, এর সাবকমান্ড, কী-বাইন্ডিংয়ের জন্য রাখা পতাকা এবং প্রতিটি কোথায় চলে।
---

`/usr/bin/argvus ` হল ARGVUS-এর সর্বজনীন প্রবেশ বিন্দু। এটি ` argvus-cli` ক্রেট থেকে নির্মিত একটি মরিচা প্রোগ্রাম। প্রতিটি সাবকমান্ড হয় সেই প্রোগ্রামের ভিতরে চলে, কমান্ড ডিরেক্টরি থেকে এক্সিকিউটেবল একটি হেল্পার চালায় বা প্যাকেজড স্ক্রিপ্ট চালায়।

আপনার সংস্করণের সাথে ইনস্টল করা তালিকার জন্য `argvus --help ` চালান। সাবকমান্ডগুলি অগ্রণী `--` ছাড়াই লেখা হয়। `--` ফর্মগুলি শুধুমাত্র সেখানে রাখা হয় যেখানে একটি কীবাইন্ডিং বা একটি ডেস্কটপ এন্ট্রি তাদের ব্যবহার করে।

## যেখানে প্রতিটি কমান্ড চলে- **In-process:** the command is a library of the workspace and runs inside `argvus `. No separate executable exists. These are ` config `, ` theme `, ` i18n `, ` keys `, ` gpg `, ` projects `, `ssh`, ` terminal `, ` system-monitor `, ` network `, ` bluetooth `, ` focus status `, ` widget-telemetry `,` tui-terminal `, ` sensors ` এবং ` setup `।- **সাহায্যকারী:** `/usr/lib/argvus/commands/`-তে একটি পৃথক এক্সিকিউটেবল, যা ` argvus ` প্যাকেজ দ্বারা ইনস্টল করা হয়। এগুলি হল ` control-center ` (টার্মিনাল অ্যাপ্লিকেশন), ` argvus-du ` (` argvus du ` দিয়ে চালু করা হয়) এবং GTK 4 অ্যাপ্লিকেশনগুলি ` taskbar-calendar `, ` removable-devices `, ` focus ` এবং ` clock`।
- **ব্যক্তিগত কার্যকরযোগ্য ফাইল:** একটি কার্যকরযোগ্য ফাইল যা অন্য একটি প্যাকেজ `/usr/lib/argvus/commands/` তে ইনস্টল করে। ` argvus ` সেটি শুধুমাত্র চালু করে। এর মধ্যে রয়েছে ` session `, ` start `, ` tty `, ` sessionctl `, ` launcher `, ` snippets `, ` git `, ` app-profiles-yazi-keymap `, ` notifications `, ` displayctl `, ` firewall `, ` accounts `, ` taskbar-actions ` এবং ` greeter-*` এন্ট্রি পয়েন্ট।
- **স্ক্রিপ্ট:** একটি প্যাকেজড শেল স্ক্রিপ্ট `/bin/sh` দিয়ে চালিত হয়। এইগুলি নীচে তালিকাভুক্ত হাইপ্রল্যান্ড স্ক্রিপ্ট কমান্ড।

`ARGVUS_COMMANDS_DIR ` পরীক্ষা এবং ` DESTDIR ` চেকের জন্য কমান্ড ডিরেক্টরি পরিবর্তন করে। ` PATH`-এ খুঁজে পাওয়া যায় না এমন একটি ব্যক্তিগত এক্সিকিউটেবল।

## প্রতি অ্যাপ্লিকেশনের জন্য একটি উইন্ডো

বেশিরভাগ ARGVUS অ্যাপ্লিকেশন একটিমাত্র উইন্ডো রাখে। আবার চালালে দ্বিতীয় উইন্ডো খোলে না। উইন্ডো আগে থেকেই খোলা থাকলে Hyprland সেটিকে ফোকাসে আনে (অন্য ওয়ার্কস্পেসে থাকলে সেখানে যায়) এবং নতুন কমান্ড কিছু না খুলেই শেষ হয়। এটি প্রযোজ্য:

- `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` এবং `weather --tui` দিয়ে শুরু হওয়া টার্মিনাল পিকার;
- GTK ওভারলে `argvus clipboard --gui` ও `argvus weather --gui`। এগুলোর নিজস্ব ওয়ার্কস্পেস নেই, তাই দ্বিতীয় কল কিছুই করে না: কপি খোলে না, প্রথমটিও বন্ধ করে না। `argvus weather-location`-এর নিজস্ব লক আছে;
- `argvus control-center` ও `argvus game-snake`;
- স্বতন্ত্র `argvus-connect`, `argvus-todo`, `argvus-backup` ও `argvus-wellness` প্যাকেজ, যারা নিজ নিজ রেপোজিটরিতে একই নিয়ম ব্যবহার করে।

`argvus viewer` এই তালিকায় নেই: প্রতিবার ডাকলে একটি নতুন প্রক্রিয়া শুরু হয় এবং একটি নতুন উইন্ডো খোলে। `argvus files`-ও প্রতিবার শুরুর সময় একটি নতুন উইন্ডো খোলে।

Hyprland-এর বাইরে কোনো উইন্ডো খুঁজে পাওয়া যায় না, তাই `$XDG_RUNTIME_DIR`-এর লক ফাইল `argvus-<name>.lock` (সেট না থাকলে `/tmp`) সিদ্ধান্ত নেয়।

ব্যতিক্রম: `argvus ferret` একাধিক উইন্ডো খুলতে পারে। `argvus terminal`, `argvus spf` ও `argvus yazi` এক উইন্ডোতে সীমাবদ্ধ নয়।

## সাবকমান্ড

| আদেশ | রান | নোট |
| --- | --- | --- |
| `argvus config ...` | প্রক্রিয়াধীন | কনফিগারেশন মডেল এবং সরঞ্জাম। এছাড়াও ` theme-switch ` এবং ` effects-toggle` দ্বারা পৌঁছেছে। |
| `argvus theme ...` | প্রক্রিয়াধীন | ` apply ID ` হল থিম সুইচ (` theme-switch ` এর মতোই)। থিম তৈরি করে: ` list ` ইনস্টল করা থিম, ` check DIRECTORY ` ইনস্টল করা টেমপ্লেটগুলির বিরুদ্ধে একটি থিম, ` render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`। দেখুন [আবির্ভাব এবং থিম](/docs/developer-guide/subsystems/appearance-and-themes/)। |
| `argvus i18n ...` | প্রক্রিয়াধীন | অনুবাদ: ` get DOMAIN KEY [name=value...]`, ` locale `, ` list `, ` validate [LOCALE]`। || ` argvus keys ...` | প্রক্রিয়াধীন | SSH কী ম্যানেজার। ` gpg`GPG উপ-কমান্ডগুলির জন্য একটি ডাকনাম। |
| `argvus gpg ...` | In-process | GPG keys: ` list `, ` status `, ` generate `, ` export-public `, ` export-private `, ` import `, ` import-private `, ` delete `, ` edit `, ` keyserver`. |
| `argvus projects ...` | প্রক্রিয়াধীন | প্রজেক্ট পিকার, ARGVUS Projects-এর জন্য নির্বাচিত ইন্টারফেসে (একবারের জন্য `--gui` বা `--tui`)। |
| `argvus ssh ...` | প্রক্রিয়াধীন | SSH হোস্ট পিকার, ARGVUS SSH-এর জন্য নির্বাচিত ইন্টারফেসে: `[--gui\|--tui]`, `open HOST`, `list`। `list` ছাড়া SSH সার্ভিস (`sshd.service` বা `sshd.socket`) চালু থাকতে হবে। |
| `argvus terminal ...` | প্রক্রিয়াধীন | ARGVUS টার্মিনাল প্রোফাইল। |
| `argvus system-monitor ...` | প্রক্রিয়াধীন | btop সিস্টেম মনিটর; `--gpu ` শুধুমাত্র GPU-র বাক্সগুলি নির্বাচন করে, এবং `--panel [--cpu|--mem|--gpu]` এটিকে ARGVUS TUI শেলে এম্বেড করে৷ |
| `argvus du ` | হেল্পার (টার্মিনাল অ্যাপ্লিকেশন) | একটি ডেডিকেটেড কিটি উইন্ডোতে ARGVUS ডিস্ক ব্যবহার বিশ্লেষক খোলে এবং ncdu চালায়। || ` argvus network ...` | প্রক্রিয়াধীন | নেটওয়ার্ক ম্যানেজার স্থিতি এবং নিয়ন্ত্রণ (` networkctl ` একটি উপনাম হিসাবে রাখা হয়)। || ` argvus bluetooth ...` | প্রক্রিয়াধীন | ব্লুটুথ স্থিতি এবং নিয়ন্ত্রণ (` bluetoothctl ` একটি উপনাম হিসাবে রাখা হয়)। || ` argvus widget-telemetry block ...` | প্রক্রিয়াধীন | ওয়েবার টেলিমেট্রি ব্লক। এই বারের উত্তপ্ত পথ। || ` argvus widget-telemetry toggle ...` | প্রক্রিয়াধীন | টেলিমেট্রি ব্লকগুলি চালু এবং বন্ধ করে, এবং তাদের ক্রম। |
| `argvus game-snake ` | প্রাইভেট এক্সিকিউটেবল | টার্মিনাল স্নেক গেম, স্বাধীন ` argvus-game-snake` প্রকল্প থেকে, একটি ঐচ্ছিক প্যাকেজ। একটি টার্মিনালের বাইরে এটি একটি খোলে। |
| `argvus connect` | প্রাইভেট এক্সিকিউটেবল | ARGVUS Connect, Google Drive পড়া ও লেখার ফোল্ডার হিসেবে, স্বাধীন `argvus-connect` প্যাকেজ থেকে, একটি ঐচ্ছিক প্যাকেজ। এটি ইনস্টল না থাকলে কমান্ডটি থেমে যায় এবং কীভাবে ইনস্টল করতে হয় তা দেখায় (`sudo pacman -S argvus-connect`)। রূপ: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`। |
| `argvus todo` | প্রাইভেট এক্সিকিউটেবল | ARGVUS TODO, একটি স্থানীয়-প্রথম টাস্ক ম্যানেজার (প্রজেক্ট, সেকশন ও টাস্ক) যার GTK উইন্ডো ও TUI রয়েছে, স্বাধীন `argvus-todo` প্যাকেজ থেকে, একটি ঐচ্ছিক প্যাকেজ। এটি ইনস্টল না থাকলে কমান্ডটি থেমে যায় এবং কীভাবে ইনস্টল করতে হয় তা দেখায় (`sudo pacman -S argvus-todo`)। রূপ: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`। সব আর্গুমেন্ট অপরিবর্তিতভাবে পাঠানো হয়। |
| `argvus backup` | প্রাইভেট এক্সিকিউটেবল | ARGVUS Backup, restic-ভিত্তিক একটি ব্যাকআপ টুল যার GTK উইন্ডো ও TUI রয়েছে, স্বাধীন `argvus-backup` প্যাকেজ থেকে, একটি ঐচ্ছিক প্যাকেজ। এটি ইনস্টল না থাকলে কমান্ডটি থেমে যায় এবং কীভাবে ইনস্টল করতে হয় তা দেখায় (`sudo pacman -S argvus-backup`)। রূপ: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`। সব আর্গুমেন্ট অপরিবর্তিতভাবে পাঠানো হয়। |
| `argvus wellness` | প্রাইভেট এক্সিকিউটেবল | ARGVUS Wellness, চোখের বিশ্রাম, পানি পান ও নড়াচড়ার জন্য অনুস্মারক, GTK উইন্ডো ও TUI সহ, স্বাধীন `argvus-wellness` প্যাকেজ থেকে, একটি ঐচ্ছিক প্যাকেজ। এটি ইনস্টল না থাকলে কমান্ডটি থেমে যায় এবং কীভাবে ইনস্টল করতে হয় তা দেখায় (`sudo pacman -S argvus-wellness`)। রূপ: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`। সব আর্গুমেন্ট অপরিবর্তিতভাবে পাঠানো হয়। |
| `argvus viewer` | প্রাইভেট এক্সিকিউটেবল | ARGVUS Viewer, GTK উইন্ডোসহ ছবি ও PDF ভিউয়ার, স্বাধীন `argvus-viewer` প্যাকেজ থেকে, যা `argvus` নির্ভরতা হিসেবে ইনস্টল করে। ইনস্টল না থাকলে কমান্ডটি থেমে যায় এবং কীভাবে ইনস্টল করতে হবে তা দেখায় (`sudo pacman -S argvus-viewer`)। রূপ: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`। সব আর্গুমেন্ট অপরিবর্তিতভাবে পাঠানো হয়। |
| `argvus files` | প্রাইভেট এক্সিকিউটেবল | ARGVUS Files, GTK 4 উইন্ডোসহ একটি ফাইল ম্যানেজার, স্বাধীন `argvus-files` প্যাকেজ থেকে, যা `argvus` নির্ভরতা হিসেবে ইনস্টল করে। ইনস্টল না থাকলে কমান্ডটি থামে এবং ইনস্টলের উপায় দেখায় (`sudo pacman -S argvus-files`)। রূপ: `argvus files [--select] [--split] [PATH...]`। সব আর্গুমেন্ট অপরিবর্তিতভাবে পাঠানো হয়। |
| `argvus wallpapers [--gui\|--tui]` | ডিসপ্যাচার → GTK উইন্ডো বা টার্মিনাল গ্যালারি | ARGVUS Wallpapers, ওয়ালপেপার গ্যালারি। ফ্ল্যাগ ছাড়া এটি ইন্টারফেস সেটিংসে ARGVUS Wallpapers-এর জন্য নির্বাচিত ইন্টারফেস খোলে (ডিফল্ট টার্মিনাল গ্যালারি); `--tui` টার্মিনাল গ্যালারি এবং `--gui` GTK উইন্ডো খোলে, শুধু একবারের জন্য। |
| `argvus firewall` | প্রাইভেট এক্সিকিউটেবল | ARGVUS Firewall, এই কম্পিউটারের ফায়ারওয়াল; GTK উইন্ডো ও TUI রয়েছে, `argvus-firewall` প্যাকেজ থেকে। কোনো কমান্ড ছাড়া এটি Application Interfaces-এ নির্বাচিত ইন্টারফেস খোলে। ফর্ম: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`। |
| `argvus control-center [page]` | হেল্পার (টার্মিনাল অ্যাপ্লিকেশন) | কন্ট্রোল সেন্টার খোলে বা ইতিমধ্যে খোলা উইন্ডোটিকে ফোকাস করে। |
| `argvus welcome [--if-needed]` | প্রেরণকারী → নিয়ন্ত্রণ কেন্দ্র | কন্ট্রোল সেন্টারে ইন্টিগ্রেটেড ওয়েলকাম পেজ খোলে। `--if-needed` একবার খোলে যদি না প্রতি-ব্যবহারকারী অগ্রগতি রেকর্ড করে যে স্বাগতম ইতিমধ্যেই প্রদর্শিত, সম্পূর্ণ বা খারিজ করা হয়েছে। |
| `argvus taskbar-calendar [args]` | GTK 4 আবেদন | ` toggle` এ ডিফল্ট। |
| `argvus removable-devices [args]` | GTK 4 আবেদন | ` menu` এ ডিফল্ট। |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 আবেদন | ARGVUS ফোকাস পপআপ। প্রতি সেশনে একটি উদাহরণ। |
| `argvus focus status --taskbar [--follow]` | প্রক্রিয়াধীন | ওয়েবার JSON হিসাবে ফোকাস টাস্কবার সূচক নির্গত করে; `--follow` GTK লোড না করেই স্ট্রিম পরিবর্তন করে। |
| `argvus capture ...` | ব্যক্তিগত এক্সিকিউটেবল | স্ক্রিনশট, স্ক্রিন রেকর্ডিং, টেক্সট পড়া এবং ক্যাপচারের ইতিহাস। দেখুন [ARGVUS Capture](#argvus-capture)। |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 আবেদন | ARGVUS ঘড়ি পপআপ। প্রতি সেশনে একটি উদাহরণ; `--background` পপআপ ছাড়াই অ্যালার্ম সক্রিয় রাখে। |
| `argvus loading-theme ...` | /usr/lib/argvus/loading-theme/splash এ প্যাকেজ করা ` splash` | সরাসরি সেশন রিলোডের ওভারলে; একটি থিম সুইচ এটি ব্যবহার করে না। |
|  `/usr/lib/argvus/loading-theme/splash ` ` argvus session `, ` start `, ` tty `, ` sessionctl` | প্রাইভেট এক্সিকিউটেবল | সেশন এন্ট্রি পয়েন্ট এবং সেশন কন্ট্রোলার। |
| `argvus greeter `, ` greeter-session `, ` greeter-tui `, ` greeter-setup` | প্রাইভেট এক্সিকিউটেবল | গ্রিটার এন্ট্রি পয়েন্ট. |
| `argvus accounts` | প্রাইভেট এক্সিকিউটেবল | অ্যাকাউন্ট সরঞ্জাম। |
| `argvus launcher `, ` snippets `, ` git` | প্রাইভেট এক্সিকিউটেবল | লঞ্চার এবং পিকার টুল। |
| `argvus tui-terminal` | প্রক্রিয়াধীন | TUI অ্যাপ্লিকেশনের জন্য টার্মিনাল মোড়ক। |
| `argvus sensors ` | প্রক্রিয়াধীন | ` sensors -j` থেকে লাইভ তাপমাত্রা ওভারভিউ। |
| `argvus virtualization [environment]` | প্রক্রিয়াধীন | এই মেশিনের হাইপারভাইজার দেখায়, ভৌত হার্ডওয়্যারে `none`। `environment` ভার্চুয়াল মেশিনের সেশন ভেরিয়েবল দেখায় (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS`, এবং সফ্টওয়্যার রেন্ডারিংয়ে `LIBGL_ALWAYS_SOFTWARE`, `ARGVUS_LOW_POWER`)। দেখুন [ভার্চুয়াল মেশিন](/docs/user-guide/virtual-machines/)। |
| `app-profiles-yazi-keymap` | প্রাইভেট এক্সিকিউটেবল | কীম্যাপ সাহায্যকারী। |
| `argvus notifications `, ` displayctl `, ` taskbar-actions` | প্রাইভেট এক্সিকিউটেবল | বিজ্ঞপ্তি, প্রদর্শন এবং টাস্কবার অ্যাকশন। |
| `argvus setup [options]` | প্রক্রিয়াধীন | ব্যবহারকারী কনফিগারেশনে প্যাকেজ করা ডিফল্ট কপি করে। নিচে দেখুন. |

বিজ্ঞপ্তির সূচকটি `argvus notifications taskbar --follow` দিয়ে Dunst-এর বিরক্ত করবেন না মোড অনুসরণ করে। ইভেন্ট পর্যবেক্ষণ সম্ভব না হলে টাস্কবার প্রতি দুই সেকেন্ডে বিদ্যমান স্থিতি কমান্ড চালায়।

রেকর্ডিং সূচক `argvus capture video status --taskbar --follow` থেকে অবস্থা পায়, প্রতিটি পরিবর্তনে একটি JSON লাইন। ইভেন্ট পর্যবেক্ষণ সম্ভব না হলে টাস্কবার প্রতি সেকেন্ডে `argvus capture video status` চালায়।

স্পেস এবং খালি মান সহ আর্গুমেন্ট অপরিবর্তিত ফরোয়ার্ড করা হয়। স্ট্যান্ডার্ড ইনপুট, আউটপুট, ত্রুটি, সংকেত এবং প্রস্থান অবস্থা যে কমান্ডটি চালায় তার অন্তর্গত। একটি অজানা নাম `argvus --help` চালানোর ইঙ্গিত সহ ব্যর্থ হয়৷ একটি কমান্ড যা প্রক্রিয়া চলাকালীন একটি যুক্তি প্রত্যাখ্যান করে যেটি একটি পরিবর্তিত মান পাস করার পরিবর্তে বৈধ UTF-8 (প্রস্থান অবস্থা 2) নয়; যে কমান্ডগুলি একটি পৃথক প্রোগ্রাম চালায় সেগুলি অপরিবর্তিত বাইটগুলি গ্রহণ করে।

## পতাকা এবং উপনাম

এই নামগুলি বিদ্যমান যাতে কী-বাইন্ডিং, ডেস্কটপ এন্ট্রি এবং পুরানো স্ক্রিপ্টগুলি কাজ করে। নতুন কোডে সাবকমান্ড ফর্ম পছন্দ করুন।

| পতাকা বা উপনাম | সমতুল্য |
| --- | --- |
| `--control-center `, `--about `, `--default-apps ` | ` control-center ` (` about ` এবং ` apps` পৃষ্ঠা সহ) |
| `--printers`, `argvus printers` | `control-center printers` |
| `--displays `, `--monitors ` পৃষ্ঠা | ` control-center displays` |
| `--network-interfaces ` | ` control-center network interfaces` |
| `--system-monitor `, `--terminal `, `--game-snake ` | ` system-monitor `, ` terminal `, ` game-snake` |
| `--calendar `, `--removable-devices `, `--storage ` | ` taskbar-calendar `, ` removable-devices` |
| `--focus `, `--clock ` | ` focus `, ` clock` |
| `--spf `, `--superfile ` | ফাইল ম্যানেজার (` spf`) |
| `--yazi `, `--yazy ` | ফাইল ব্রাউজার (` yazi`) |
| `--setup ` | ` setup` |
| `--start-desktop ` | ` tty` শুরু হয় (কোন আর্গুমেন্ট ফরওয়ার্ড করা হয় না) |
| `--version `, `-V `, ` version ` | ` ARGVUS <version>` প্রিন্ট করে
| `help `, `--help `, `-h ` | ব্যবহার প্রিন্ট করে || ` networkctl `, ` bluetoothctl ` | ` network `, ` bluetooth` |
| `widget-telemetry-toggle `, ` widget-telemetry-block ` | ` widget-telemetry toggle `, ` widget-telemetry block` |
| `theme-switch ` | ` config theme-apply` |
| `effects-toggle ` | ` config effects ` |কন্ট্রোল সেন্টার তার প্রথম আর্গুমেন্ট হিসাবে লিগ্যাসি পৃষ্ঠা ফ্ল্যাগ গ্রহণ করে এবং সেগুলিকে পৃষ্ঠা নামের সাথে মানচিত্র করে। উদাহরণ: `--apps ` হয়ে যায় ` apps `, `--keyboard-layout ` হয়ে যায় ` locale `, এবং `--hostname ` হয়ে যায় ` system`.

## Hyprland স্ক্রিপ্ট কমান্ডগুলো

এই রান প্যাকেজ স্ক্রিপ্ট এবং Hyprland কনফিগারেশন দ্বারা ব্যবহৃত হয়:`ARGVUS Keybindings-hypr `, ` ARGVUS Keybindings-launcher `, ` scratchpad `, ` spaces-switch `, ` toggle-sidebar `, ` brightness-switch `, ` toggle-mode `, ` keep-awake `, ` hypr-power-menu`.

`argvus hypr-screenshot` হল `argvus capture`-এর পুরোনো নাম, এবং এর বিকল্পগুলো `argvus capture`-এ অনুবাদ হয়। আপনার ব্যবহারকারী-কপি `hypr-screenshot.sh` শুধু এই রুটটি প্রতিস্থাপন করে। দেখুন [ARGVUS Capture](#argvus-capture)।

ব্যবহারকারীর কনফিগারেশনের একটি স্ক্রিপ্ট প্যাকেজ করাকে ওভাররাইড করে। লুকআপ অর্ডারটি hyprland. লুকআপের ক্রম: ব্যবহারকারীর কনফিগারেশন কপি, তারপর ARGVUS ডেটা কপি, তারপর স্টেট কপি, তারপর জেনারেট করা কপি এবং শুধুমাত্র তারপর  ` hyprland.lua ` `/usr/share/argvus` এর অধীনে প্যাকেজ করা ফাইল।## উদাহরণ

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

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / নাম বা কীওয়ার্ড দিয়ে খুঁজুন   Enter সন্নিবেশ   Ctrl+C কপি   Ctrl+D প্রিয়   Esc.

শুরুতে সব ট্যাব খোলে। বাঁ ও ডান তীরচিহ্ন দিয়ে বিভাগ বদলান। টার্মিনাল সংস্করণে (`--tui`) Tab দিয়ে তালিকা, সন্নিবেশ, কপি ও প্রিয়-এর মধ্যে ফোকাস ঘোরে, Shift+Tab দিলে উল্টো দিকে যায়; Enter ফোকাস করা বোতামটি চালায়; তালিকা থেকে ইমোজিটি সন্নিবেশ করে। কোনো বোতামে ফোকাস থাকলে বাঁ ও ডান তীরচিহ্ন দিয়ে ত্বকের রং বাছুন। ওপর ও নিচের তীরচিহ্ন দিয়ে ইমোজির তালিকায় সরুন।

## সেটআপ `argvus setup` প্যাকেজ করা ডিফল্টগুলিকে `/usr/share/argvus/<app>` থেকে `~/.config/argvus/data/<app>` এ কপি করে, যাতে আপনি সেগুলি কাস্টমাইজ করতে পারেন। এটি কখনই প্যাকেজ করা ফাইল সম্পাদনা করে না।

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

ইতিমধ্যেই বিদ্যমান একটি গন্তব্য রিপোর্ট করা হয়েছে এবং একা ছেড়ে দেওয়া হয়েছে, যদি না `--force ` দেওয়া হয়। `--force ` এর সাথে, অনুলিপি করার আগে বিদ্যমান ডিরেক্টরির নাম পরিবর্তন করে `<name>.bak-<timestamp>` করা হয়েছে।

`argvus ` অ্যাপটি বিশেষ: এটি তার প্যাকেজ করা ডিরেক্টরির বিষয়বস্তু কনফিগারেশন রুটে কপি করে। যেহেতু সেটআপ চলাকালীন কনফিগারেশন রুট ইতিমধ্যেই বিদ্যমান থাকে, বর্তমান কোডে `--copy argvus `-এর `--force` প্রয়োজন৷

সেটআপ কিছু পরিবর্তন করার আগে প্রতিটি বিকল্প যাচাই করে। অবৈধ অ্যাপের নাম (খালি, `.` দিয়ে শুরু, বা `/` আছে) প্রত্যাখ্যান করা হয়েছে।

## সেশন এবং পুনরায় লোড

`SUPER + SHIFT + R ` ` argvus sessionctl reload ` চালায়। সেশন কন্ট্রোলার জেনারেট করা কনফিগারেশন প্রয়োগ করে এবং শুধুমাত্র তার মালিকানাধীন উপাদানগুলি পুনরায় চালু করে। এটি হোম ডিরেক্টরিতে `/usr/share/argvus` কপি করে না এবং এটি একটি বিকৃত JSON ফাইল প্রতিস্থাপন করে না।

## রাতের আলো

**ডেস্কটপ ও ইনপুট > ডিসপ্লে > নাইট লাইট** খুলুন অথবা `argvus control-center displays night-light ` চালান। ` argvus config display night-light` এর মাধ্যমে তাপমাত্রা, ম্যানুয়াল অ্যাক্টিভেশন এবং নির্দিষ্ট স্থানীয় সময়সূচী কনফিগার করুন। কমান্ড, অবস্থা এবং রানটাইম প্রয়োজনীয়তার জন্য [নাইট লাইট](/docs/user-guide/night-light/) দেখুন।

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` শেয়ার করা ARGVUS টার্মিনাল ফ্রেমের ভিতরে একটি ইন্টারেক্টিভ কমান্ড চালায়। Ctrl+E ফ্রেম বন্ধ করে; এর কলার স্থানীয় ফুটার সরবরাহ করে। এটিকে একটি টার্মিনালের ভিতরে ব্যবহার করুন, বা ` argvus tui-terminal --term kitty -- ...`-তে পাঠানো কমান্ড হিসাবে। ফ্রেম সবসময় মাউস ক্যাপচার করে এবং ১০,০০০ লাইনের ইতিহাস রাখে। কমান্ড মাউস রিপোর্টিং অনুরোধ করলে ফ্রেম ক্লিক, ড্র্যাগ ও হুইল ইভেন্ট কমান্ডের কাছে পাঠায়। অন্যথায় মূল স্ক্রিনের কমান্ডের জন্য হুইল ফ্রেমের ইতিহাস স্ক্রল করে (হেডারে ↑ N দেখায়, কতগুলো লাইন পিছিয়ে গেছে), এবং ফুল-স্ক্রিন কমান্ডে তীরচিহ্ন কী হিসাবে পাঠায়। বাম বোতামের ড্র্যাগ কন্টেন্ট এলাকার টেক্সট নির্বাচন করে এবং বোতাম ছাড়লে ক্লিপবোর্ডে কপি করে। কী টাইপ বা পেস্ট করলে লাইভ স্ক্রিনে ফিরে আসে।` argvus tui-terminal --term kitty --profile ai-agents ` লুকানো ট্যাব এবং শুধুমাত্র ক্লিপবোর্ড শর্টকাট সহ একটি ডেডিকেটেড কিটি কনফিগারেশন ব্যবহার করে। কলার কমান্ড এবং শিরোনাম সরবরাহ করে; ` argvus-ai` ক্লাসের জন্য উইন্ডো প্লেসমেন্ট হাইপ্রল্যান্ড নিয়ম দ্বারা পরিচালিত হয়।

## লঞ্চার ও অনুসন্ধান

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

অনুসন্ধান সেট করুন: প্রিয়, সাম্প্রতিক ফাইল দেখান, ফাইলের নাম সূচিবদ্ধ করুন, সূচিবদ্ধ ফোল্ডার, বাদ দেওয়া ফোল্ডার, সূচিকরণ থামান, লুকানো ফাইল অন্তর্ভুক্ত করুন, অ্যানিমেশন কমান.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

অ্যাপ্লিকেশন লঞ্চার থেকে খুলুন: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). বিন্যাসের মোড, জানালার ধরন ও টাস্কবারের অবস্থান বেছে নিন। **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: নির্বাচন. **Enter**: প্রয়োগ. **Esc**: বন্ধ. নতুন বিন্যাস প্রয়োগ করলে বর্তমান ওয়ালপেপার বজায় থাকে।

থিম ও মোড নির্বাচক নিজেদের উইন্ডোতে অগ্রগতি দেখায়, সেশনের স্প্ল্যাশ ছাড়াই। পুনরায় লোডের আগে টাস্কবারের চূড়ান্ত অবস্থান প্রস্তুত হয় এবং প্রয়োজনীয় পুনরারম্ভ এক systemd লেনদেনে একত্রিত হয়।

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle উইন্ডোর কার্যকর কোণের ব্যাসার্ধ এবং Hyprland-এর বৈশ্বিক ব্লার সেটিং অনুসরণ করে। অ্যানিমেশন চালু থাকলে সব সময় ফেড ব্যবহার করে।

Lifecycle খোলা থাকলে সব মনিটরে ডেস্কটপে ক্লিক ও স্ক্রল বন্ধ থাকে এবং Hyprland-এর সাধারণ শর্টকাট স্থগিত থাকে।

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` চলাচল · `Tab` প্যানেল বদলান · `/` অনুসন্ধান · `Esc` বন্ধ করুন

প্যানেলের কোণ কন্ট্রোল সেন্টার বা মোড নির্বাচকে সেট করা গোলাকৃতি অনুসরণ করে।

**ARGVUS ক্লিপবোর্ড** · `argvus clipboard` · `Super + H` · `↑` `↓` (নেভিগেট করুন) · `/` (খুঁজুন) · `Enter` (কপি করুন) · `Delete` (ইতিহাস মুছুন) · `Esc` (বন্ধ করুন)

**ARGVUS ক্লিপবোর্ড (TUI)** · `argvus clipboard --tui` · `↑` `↓` (নেভিগেট করুন) · টাইপ করুন (খুঁজুন) · `Enter` (কপি করুন) · `Ctrl+D` (ইতিহাস মুছুন) · `Esc` (বন্ধ করুন)

**ARGVUS লকের সময়সীমা** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (নেভিগেট করুন) · `Enter` (নির্বাচন) · `Esc` (বন্ধ করুন)

**ARGVUS আবহাওয়া** · `argvus weather` · `Super + Shift + W` · এখন · আগামী ২৪ ঘণ্টা · ৭ দিন

- `argvus weather --gui` · ঘণ্টাভিত্তিক / দৈনিক · Tab ট্যাব · ←/→ নেভিগেট করুন · R নতুন করে প্রদর্শন · L অবস্থান · U তাপমাত্রার একক · Esc বন্ধ করুন
- `argvus weather --tui` · এখন / আগামী ২৪ ঘণ্টা / ৭ দিন · `Tab` / `← →` ট্যাব · `↑ ↓` স্ক্রল · `R` রিফ্রেশ · `L` অবস্থান · `Esc` বন্ধ

অবস্থান · `argvus weather-location`

**কার্যক্রম** → **তাপমাত্রার একক** · `Enter` · °C ↔ °F

`argvus keep-awake [status|status-json|on|off|toggle]`

## ARGVUS পাসওয়ার্ড জেনারেটর

**ARGVUS পাসওয়ার্ড জেনারেটর** · `argvus password-generator` · `Super + Shift + P` · লঞ্চার → **ARGVUS Password Generator**

Control Center → চেহারা → অ্যাপ্লিকেশনের বিন্যাস → অ্যাপ্লিকেশনের ইন্টারফেস → ARGVUS Password Generator · TUI (ডিফল্ট) / GTK

- **এলোমেলো** · 8–100 অক্ষর · সংখ্যা · প্রতীক
- **শব্দ** · 3–20 অংশ · বড় হাতের অক্ষর দিয়ে শুরু করুন · সম্পূর্ণ শব্দ ব্যবহার করুন
- **পিন** · 3–12

`↑` `↓` / `Tab` নেভিগেট করুন · `←` `→` পাসওয়ার্ডের ধরন বেছে নিন / অক্ষর / অংশ · `Enter` / `Space` টগল

`C` **পাসওয়ার্ড কপি করুন** · `R` **নতুন পাসওয়ার্ড তৈরি করুন** · `Esc` বন্ধ করুন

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

Enter এজেন্টকে আলাদা উইন্ডোতে খোলে এবং নির্বাচক বন্ধ করে।

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · ইতিহাস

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

তীর চিহ্ন দিয়ে নির্বাচন সরে; `/` বা টাইপ করলে খোঁজা শুরু হয়; `Enter` নির্বাচন করে; `Tab` খোঁজা ও গ্রিডের মধ্যে বদলায়; `Esc` খোঁজা মোছে, তারপর ফিরে যায়, তারপর বন্ধ করে।

### ARGVUS TUI

ARGVUS TUI অ্যাপগুলো ট্যাব ছাড়া মাঝখানে ভাসমান উইন্ডোতে খোলে। স্বচ্ছতা ও ব্লার চালু থাকলে লঞ্চারের পটভূমি ঝাপসা হয়।

**ARGVUS Emoji (TUI)** · 110 × 28 সেল

`Enter` সন্নিবেশ · `Ctrl+C` কপি

বিভাগ, ইমোজি, তার তারকা বা কোনো বোতামে ক্লিক করা যায়; মাউসের চাকা তালিকা স্ক্রল করে।

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` ওভারলে খোলে। `region` ওভারলেটি সংশ্লিষ্ট মোডে খোলে। `window`, `monitor` ও `all` তাৎক্ষণিক কাজ করে: `image` ছবি তোলে, `video toggle` রেকর্ডিং শুরু বা বিরতি দেয়, এবং `text` টেক্সট পড়ে। `video stop` রেকর্ডিং সংরক্ষণ করে। `video status` একটি স্থিতির লাইন ছাপে, এবং `video status --taskbar --follow` টাস্কবারের স্থিতি স্ট্রিম করে। `history` Appearance-এ বেছে নেওয়া ইন্টারফেসে ক্যাপচারের ইতিহাস খোলে, যদি না `--gui` বা `--tui` দেওয়া হয়।

`--delay` `0`, `3`, `5` বা `10` সেকেন্ড গ্রহণ করে। `argvus capture --help` ব্যবহারের নিয়ম ছাপে। কী, পছন্দসমূহ ও ফাইল [ARGVUS Capture](/docs/components/argvus-capture/)-এ বর্ণিত আছে।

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

একবারের ক্যাপচারের জন্য `--lang` দিয়ে মডেলের কোড দিন। সংরক্ষিত পছন্দ অপরিবর্তিত থাকে।

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`--active-window` বা `--region` ছাড়া `argvus ocr` ARGVUS Capture থেকে এলাকা চায়। এলাকাটি ARGVUS Capture-এ টেক্সট মোডে বেছে নেওয়া হয়। `slurp` ব্যবহৃত হয় না।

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

## শ্রুতিলিখন · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**বাক্‌ শনাক্তকরণ** · GTK / TUI. অ্যাপ্লিকেশন ইন্টারফেসে প্রতিলিপি দেখার ধরন বেছে নিন। রেকর্ডিং সূচক GTK-তেই থাকে।

- GTK · `Enter` থামান · `Esc` বাতিল
- GTK / TUI · `Enter` কপি করুন · `Esc` বন্ধ করুন
  > আপনি প্রতিলিপিটি কপি করেননি। আপনি কি সত্যিই বন্ধ করতে চান?

মাইক্রোফোনটি মিউট করা আছে। ডিক্টেশন ব্যবহার করতে মিউট বন্ধ করুন।

### সহায়ক সরঞ্জাম · `argvus-assistive-tools`

- স্ক্রিন রিডার (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- কথা শনাক্তকরণ (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Orca চলমান থাকলে ARGVUS ইন্টারফেসের ভাষা বদলানোর সময় সেটি স্বয়ংক্রিয়ভাবে পুনরায় চালু হয়।
