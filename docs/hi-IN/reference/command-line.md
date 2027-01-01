---
title: कमांड लाइन
description: argvus कमांड, इसके उपकमांड, कीबाइंडिंग के लिए रखे गए झंडे, और जहां प्रत्येक चलता है।
---

`/usr/bin/argvus` ARGVUS का सार्वजनिक प्रवेश बिंदु है। यह `argvus-cli` क्रेट से निर्मित एक रस्ट प्रोग्राम है। प्रत्येक उपकमांड या तो उस प्रोग्राम के अंदर चलता है, कमांड निर्देशिका से एक सहायक निष्पादन योग्य चलाता है, या एक पैकेज्ड स्क्रिप्ट चलाता है।

अपने संस्करण के साथ स्थापित सूची के लिए `argvus --help` चलाएँ। उपकमांड अग्रणी `--` के बिना लिखे गए हैं। `--` फॉर्म केवल वहीं रखे जाते हैं जहां कीबाइंडिंग या डेस्कटॉप प्रविष्टि उनका उपयोग करती है।

## जहां प्रत्येक कमांड चलती है- **प्रक्रिया में:** कमांड कार्यक्षेत्र की एक लाइब्रेरी है और `argvus` के अंदर चलती है। कोई अलग निष्पादन योग्य मौजूद नहीं है. ये हैं `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`,`tui-terminal`, `sensors` और `setup`।- **सहायक:** `/usr/lib/argvus/commands/` में एक अलग निष्पादन योग्य, `argvus` पैकेज द्वारा स्थापित। ये हैं `control-center` (टर्मिनल एप्लिकेशन), `argvus-du` (`argvus du` के साथ लॉन्च) और GTK 4 एप्लिकेशन `taskbar-calendar`, `removable-devices`, `focus` और `clock`।- **निजी निष्पादन योग्य फ़ाइल:** एक निष्पादन योग्य फ़ाइल जिसे कोई और पैकेज `/usr/lib/argvus/commands/` में इंस्टॉल करता है। `argvus` केवल इसे शुरू करता है। इसमें `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `ssh`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` और `greeter-*` एंट्री पॉइंट शामिल हैं।
- **स्क्रिप्ट:** एक पैकेज्ड शेल स्क्रिप्ट जो `/bin/sh` के साथ चलती है। ये नीचे सूचीबद्ध हाइप्रलैंड स्क्रिप्ट कमांड हैं।

`ARGVUS_COMMANDS_DIR` परीक्षण और `DESTDIR` जांच के लिए कमांड डायरेक्टरी को बदलता है। एक निजी निष्पादन योग्य जो वहां नहीं मिला है उसे `PATH` पर देखा गया है।

## प्रति एप्लिकेशन एक विंडो

अधिकांश ARGVUS एप्लिकेशन एक ही विंडो रखते हैं। उसे दोबारा शुरू करने पर दूसरी विंडो नहीं खुलती। विंडो पहले से खुली हो तो Hyprland उसे फ़ोकस में लाता है (अगर वह किसी दूसरे वर्कस्पेस पर है तो वहीं चला जाता है) और नया कमांड बिना कुछ खोले समाप्त हो जाता है। यह इन पर लागू होता है:

- `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` और `weather --tui` से शुरू होने वाले टर्मिनल पिकर;
- GTK ओवरले `argvus clipboard --gui` और `argvus weather --gui`। इनका अपना वर्कस्पेस नहीं है, इसलिए दूसरा कॉल कुछ नहीं करता: न प्रति खोलता है, न पहली विंडो बंद करता है। `argvus weather-location` का अपना लॉक है;
- `argvus control-center` और `argvus game-snake`;
- स्वतंत्र पैकेज `argvus-connect`, `argvus-todo`, `argvus-backup` और `argvus-wellness`, जो अपने रिपॉज़िटरी में वही नियम लागू करते हैं।

Hyprland के बाहर कोई विंडो नहीं मिल सकती, इसलिए `$XDG_RUNTIME_DIR` में लॉक फ़ाइल `argvus-<name>.lock` (सेट न होने पर `/tmp`) निर्णय लेती है।

अपवाद: `argvus ferret` कई विंडो खोल सकता है। `argvus terminal`, `argvus spf` और `argvus yazi` एक विंडो तक सीमित नहीं हैं। `argvus viewer` एक विंडो तक सीमित नहीं है; हर बार शुरू करने पर नई विंडो खुलती है। `argvus files` भी एक विंडो तक सीमित नहीं है; हर बार शुरू करने पर नई विंडो खुलती है।

## उपकमांड

| आदेश | चलता है | नोट्स |
| --- | --- | --- |
| `argvus config ...` | प्रक्रिया में | कॉन्फ़िगरेशन मॉडल और उपकरण. `theme-switch` और `effects-toggle` द्वारा भी पहुंचा गया। |
| `argvus theme ...` | प्रक्रिया में | `apply ID` थीम स्विच है (`theme-switch` के समान)। थीम बिल्ड: `list` स्थापित थीम, `check DIRECTORY` इंस्टॉल किए गए टेम्पलेट्स के विरुद्ध एक थीम, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`। [उपस्थिति और थीम](/docs/developer-guide/subsystems/appearance-and-themes/) देखें। |
| `argvus i18n ...` | प्रक्रिया में | अनुवाद: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`। |
| `argvus keys ...` | प्रक्रिया में | एसएसएच कुंजी प्रबंधक। `gpg` GPG उपकमांड के लिए एक उपनाम है। |
| `argvus gpg ...` | प्रक्रिया में | GPG कुंजियाँ: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`। |
| `argvus projects ...` | प्रक्रिया में | प्रोजेक्ट पिकर, ARGVUS Projects के लिए चुने गए इंटरफ़ेस में (एक रन के लिए `--gui` या `--tui`)। |
| `argvus ssh ...` | प्रक्रिया में | SSH होस्ट पिकर, ARGVUS SSH के लिए चुने गए इंटरफ़ेस में: `[--gui\|--tui]`, `open HOST`, `list`। `list` को छोड़कर इसे SSH सेवा (`sshd.service` या `sshd.socket`) चालू होनी चाहिए। |
| `argvus terminal ...` | प्रक्रिया में | ARGVUS टर्मिनल प्रोफ़ाइल। |
| `argvus system-monitor ...` | प्रक्रिया में | बीटॉप सिस्टम मॉनिटर; `--gpu` केवल GPU बॉक्स का चयन करता है, और `--panel [--cpu|--mem|--gpu]` इसे ARGVUS TUI शेल में एम्बेड करता है। |
| `argvus du` | हेल्पर (टर्मिनल एप्लिकेशन) | एक समर्पित किटी विंडो में ARGVUS डिस्क उपयोग विश्लेषक खोलता है और एनसीडीयू चलाता है। |
| `argvus network ...` | प्रक्रिया में | नेटवर्कमैनेजर स्थिति और नियंत्रण (`networkctl` को उपनाम के रूप में रखा गया है)। |
| `argvus bluetooth ...` | प्रक्रिया में | ब्लूटूथ स्थिति और नियंत्रण (`bluetoothctl` को उपनाम के रूप में रखा गया है)। || `argvus widget-telemetry block ...` | प्रक्रिया में | वेबार टेलीमेट्री ब्लॉक। यह बार का गर्म रास्ता है. || `argvus widget-telemetry toggle ...` | प्रक्रिया में | टेलीमेट्री ब्लॉकों को चालू और बंद और उनके क्रम को स्विच करता है। |
| `argvus game-snake` | निजी निष्पादन योग्य | स्वतंत्र `argvus-game-snake` प्रोजेक्ट से टर्मिनल स्नेक गेम, एक वैकल्पिक पैकेज। एक टर्मिनल के बाहर यह एक को खोलता है। |
| `argvus connect` | निजी निष्पादन योग्य | ARGVUS Connect, पढ़ने और लिखने की पहुँच वाले फ़ोल्डर के रूप में Google Drive, स्वतंत्र `argvus-connect` पैकेज से, एक वैकल्पिक पैकेज। यह इंस्टॉल न होने पर कमांड रुककर बताती है कि इसे कैसे इंस्टॉल करें (`sudo pacman -S argvus-connect`)। रूप: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`। |
| `argvus todo` | निजी निष्पादन योग्य | ARGVUS TODO, एक स्थानीय-प्रथम कार्य प्रबंधक (परियोजनाएँ, अनुभाग और कार्य) जिसमें GTK विंडो और TUI है, स्वतंत्र `argvus-todo` पैकेज से, एक वैकल्पिक पैकेज। इंस्टॉल न होने पर कमांड रुककर बताती है कि इसे कैसे इंस्टॉल करें (`sudo pacman -S argvus-todo`)। रूप: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`। सभी तर्क बिना बदलाव के आगे भेजे जाते हैं। |
| `argvus backup` | निजी निष्पादन योग्य | ARGVUS Backup, restic पर आधारित एक बैकअप उपकरण जिसमें GTK विंडो और TUI है, स्वतंत्र `argvus-backup` पैकेज से, एक वैकल्पिक पैकेज। इंस्टॉल न होने पर कमांड रुककर बताती है कि इसे कैसे इंस्टॉल करें (`sudo pacman -S argvus-backup`)। रूप: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`। सभी तर्क बिना बदलाव के आगे भेजे जाते हैं। |
| `argvus wellness` | निजी निष्पादन योग्य | ARGVUS Wellness, आँखों के विश्राम, पानी और गतिविधि की याद दिलाने वाला उपकरण, जिसमें GTK विंडो और TUI है, स्वतंत्र `argvus-wellness` पैकेज से, एक वैकल्पिक पैकेज। इंस्टॉल न होने पर कमांड रुककर बताती है कि इसे कैसे इंस्टॉल करें (`sudo pacman -S argvus-wellness`)। रूप: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`। सभी तर्क बिना बदलाव के आगे भेजे जाते हैं। |
| `argvus viewer` | निजी निष्पादन योग्य | ARGVUS Viewer, GTK विंडो वाला छवि और PDF दर्शक, स्वतंत्र पैकेज `argvus-viewer` से, जिसे `argvus` निर्भरता के रूप में इंस्टॉल करता है। इंस्टॉल न होने पर कमांड रुक जाता है और इंस्टॉल करने का तरीका दिखाता है (`sudo pacman -S argvus-viewer`)। रूप: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`। सभी आर्गुमेंट बिना बदलाव आगे भेजे जाते हैं। |
| `argvus files` | निजी निष्पादन योग्य | ARGVUS Files, GTK 4 विंडो वाला फ़ाइल प्रबंधक, स्वतंत्र पैकेज `argvus-files` से, जिसे `argvus` निर्भरता के रूप में इंस्टॉल करता है। इंस्टॉल न होने पर कमांड रुक जाता है और इंस्टॉल करने का तरीका दिखाता है (`sudo pacman -S argvus-files`)। रूप: `argvus files [--select] [--split] [PATH...]`। सभी तर्क बिना बदले आगे भेजे जाते हैं। |
| `argvus wallpapers [--gui\|--tui]` | डिस्पैचर → GTK विंडो या टर्मिनल गैलरी | ARGVUS Wallpapers, वॉलपेपर गैलरी। बिना फ़्लैग के यह ऐप्लिकेशन इंटरफ़ेस में ARGVUS Wallpapers के लिए चुना गया इंटरफ़ेस खोलता है (डिफ़ॉल्ट रूप से टर्मिनल गैलरी); `--tui` टर्मिनल गैलरी और `--gui` GTK विंडो खोलता है, केवल एक बार के लिए। |
| `argvus firewall` | निजी निष्पादन योग्य | ARGVUS Firewall, इस कंप्यूटर का फ़ायरवॉल, GTK विंडो और TUI के साथ, `argvus-firewall` पैकेज से। बिना कमांड के यह ARGVUS Firewall के लिए चुना गया इंटरफ़ेस खोलता है। रूप: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`। |
| `argvus control-center [page]` | हेल्पर (टर्मिनल एप्लिकेशन) | नियंत्रण केंद्र खोलता है, या पहले से खुली हुई विंडो पर फ़ोकस करता है। |
| `argvus welcome [--if-needed]` | डिस्पैचर → नियंत्रण केंद्र | नियंत्रण केंद्र में एकीकृत स्वागत पृष्ठ खोलता है। `--if-needed` एक बार खुलता है जब तक कि प्रति-उपयोगकर्ता प्रगति रिकॉर्ड नहीं करता कि वेलकम पहले ही प्रदर्शित, पूर्ण या खारिज कर दिया गया था। |
| `argvus taskbar-calendar [args]` | जीटीके 4 एप्लीकेशन | डिफ़ॉल्ट रूप से `toggle` है। |
| `argvus removable-devices [args]` | जीटीके 4 एप्लीकेशन | डिफ़ॉल्ट रूप से `menu`। |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | जीटीके 4 एप्लीकेशन | ARGVUS फोकस पॉपअप। प्रति सत्र एक उदाहरण. |
| `argvus focus status --taskbar [--follow]` | प्रक्रिया में | फ़ोकस टास्कबार संकेतक को वेबार JSON के रूप में उत्सर्जित करता है; `--follow` स्ट्रीम GTK लोड किए बिना बदल जाती है। |
| `argvus capture ...` | निजी निष्पादन योग्य | स्क्रीनशॉट, स्क्रीन रिकॉर्डिंग, टेक्स्ट पढ़ना और कैप्चर इतिहास। देखें [ARGVUS Capture](#argvus-capture)। |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | जीटीके 4 एप्लीकेशन | ARGVUS क्लॉक पॉपअप। प्रति सत्र एक उदाहरण; `--background` बिना पॉपअप के अलार्म को सक्रिय रखता है। |
| `argvus loading-theme ...` | /usr/lib/argvus/loading-theme/splash पर पैक किया गया `splash` | प्रत्यक्ष सत्र पुनः लोड का ओवरले; थीम स्विच इसका उपयोग नहीं करता है. |
|  `/usr/lib/argvus/loading-theme/splash` `argvus session`, `start`, `tty`, `sessionctl` | निजी निष्पादनयोग्य | सत्र प्रवेश बिंदु और सत्र नियंत्रक। |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | निजी निष्पादनयोग्य | स्वागतकर्ता प्रवेश बिंदु. |
| `argvus accounts` | निजी निष्पादनयोग्य | खाता उपकरण। |
| `argvus launcher`, `snippets`, `git` | निजी निष्पादनयोग्य | लांचर और पिकर उपकरण. |
| `argvus tui-terminal` | प्रक्रिया में | टीयूआई अनुप्रयोगों के लिए टर्मिनल रैपर। |
| `argvus sensors` | प्रक्रिया में | `sensors -j` से लाइव तापमान अवलोकन। |
| `argvus virtualization [environment]` | प्रक्रिया में | इस मशीन का हाइपरवाइज़र दिखाता है, या भौतिक हार्डवेयर पर `none`। `environment` वर्चुअल मशीनों के लिए सत्र चर दिखाता है (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS`, और सॉफ़्टवेयर रेंडरिंग के साथ `LIBGL_ALWAYS_SOFTWARE` और `ARGVUS_LOW_POWER`)। देखें [वर्चुअल मशीनें](/docs/user-guide/virtual-machines/)। |
| `app-profiles-yazi-keymap` | निजी निष्पादन योग्य | कीमैप सहायक. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | निजी निष्पादनयोग्य | सूचनाएं, प्रदर्शन और टास्कबार क्रियाएँ। |
| `argvus setup [options]` | प्रक्रिया में | पैकेज्ड डिफॉल्ट्स को उपयोगकर्ता कॉन्फ़िगरेशन में कॉपी करता है। नीचे देखें। |

सूचना संकेतक `argvus notifications taskbar --follow` से Dunst के परेशान न करें मोड पर नज़र रखता है। इवेंट-आधारित निगरानी उपलब्ध न होने पर टास्कबार हर दो सेकंड में मौजूदा स्थिति कमांड चलाता है।

रिकॉर्डिंग संकेतक को स्थिति `argvus capture video status --taskbar --follow` से मिलती है, हर बदलाव के लिए एक JSON पंक्ति। इवेंट निगरानी उपलब्ध न होने पर टास्कबार हर सेकंड `argvus capture video status` चलाता है।

रिक्त स्थान और रिक्त मान सहित तर्क अपरिवर्तित अग्रेषित किए जाते हैं। मानक इनपुट, आउटपुट, त्रुटि, सिग्नल और निकास स्थिति चलने वाले कमांड से संबंधित हैं। एक अज्ञात नाम `argvus --help` चलाने के संकेत के साथ विफल रहता है। एक कमांड जो इन-प्रोसेस चलता है, एक परिवर्तित मान को पारित करने के बजाय एक तर्क को अस्वीकार कर देता है जो वैध यूटीएफ -8 (निकास स्थिति 2) नहीं है; एक अलग प्रोग्राम चलाने वाले कमांड को बाइट्स अपरिवर्तित प्राप्त होते हैं।

## झंडे और उपनाम

ये नाम मौजूद हैं ताकि कीबाइंडिंग, डेस्कटॉप प्रविष्टियाँ और पुरानी स्क्रिप्ट काम करती रहें। नए कोड में उपकमांड फॉर्म को प्राथमिकता दें।

| झंडा या उपनाम | समतुल्य |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (`about` और `apps` पेजों के साथ) |
| `--printers` / `argvus printers` | `control-center printers` |
| `--displays`, `--monitors` पेज | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | फ़ाइल प्रबंधक (`spf`) |
| `--yazi`, `--yazy` | फ़ाइल ब्राउज़र (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | `tty` प्रारंभ होता है (कोई तर्क अग्रेषित नहीं किया जाता) |
| `--version`, `-V`, `version` | `ARGVUS <version>` प्रिंट करता है |
| `help`, `--help`, `-h` | उपयोग प्रिंट करता है || `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

नियंत्रण केंद्र लीगेसी पेज फ़्लैग को अपने पहले तर्क के रूप में स्वीकार करता है और उन्हें पेज नामों पर मैप करता है। उदाहरण: `--apps` `apps` बन जाता है, `--keyboard-layout` `locale` बन जाता है, और `--hostname` `system` बन जाता है।

## हाइप्रलैंड स्क्रिप्ट कमांड

ये पैकेज्ड स्क्रिप्ट चलाते हैं और हाइप्रलैंड कॉन्फ़िगरेशन द्वारा उपयोग किए जाते हैं:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`।

`argvus hypr-screenshot` `argvus capture` का पुराना नाम है, और इसके विकल्प `argvus capture` में बदल दिए जाते हैं। आपकी उपयोगकर्ता प्रति `hypr-screenshot.sh` केवल इसी रूट को बदलती है। देखें [ARGVUS Capture](#argvus-capture)।

उपयोगकर्ता के कॉन्फ़िगरेशन में एक स्क्रिप्ट पैकेज्ड स्क्रिप्ट को ओवरराइड करती है। लुकअप ऑर्डर hyprland. खोज क्रम: उपयोगकर्ता की कॉन्फ़िगरेशन कॉपी, फिर ARGVUS डेटा कॉपी, फिर स्टेट कॉपी, फिर जेनरेट की गई कॉपी, और उसके बाद ही  `hyprland.lua` `/usr/share/argvus` के तहत पैक की गई फ़ाइल।

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / नाम या खोजशब्द से खोजें   Enter सम्मिलित करें   Ctrl+C कॉपी करें   Ctrl+D पसंदीदा   Esc.

चयनकर्ता सभी टैब पर खुलता है। बाएँ और दाएँ तीर कुंजियाँ श्रेणी बदलती हैं। टर्मिनल संस्करण (`--tui`) में Tab से फ़ोकस सूची, सम्मिलित करें, कॉपी करें और पसंदीदा के बीच घूमता है; Shift+Tab उल्टी दिशा में जाता है। Enter फ़ोकस वाले बटन को चलाता है; सूची से यह इमोजी सम्मिलित करता है। किसी बटन पर फ़ोकस होने पर बाएँ और दाएँ तीर कुंजियाँ त्वचा का रंग चुनती हैं। ऊपर और नीचे की तीर कुंजियाँ इमोजी सूची में चलती हैं।

## उदाहरण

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

## सेटअप

`argvus setup` पैकेज्ड डिफॉल्ट्स को `/usr/share/argvus/<app>` से `~/.config/argvus/data/<app>` में कॉपी करता है, ताकि आप उन्हें कस्टमाइज़ कर सकें। यह कभी भी पैक की गई फ़ाइलों को संपादित नहीं करता है।

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

जो गंतव्य पहले से मौजूद है उसकी सूचना दी जाती है और उसे अकेला छोड़ दिया जाता है, जब तक कि `--force` नहीं दिया जाता है। `--force` के साथ, कॉपी से पहले मौजूदा निर्देशिका का नाम बदलकर `<name>.bak-<timestamp>` कर दिया जाता है।

`argvus` ऐप विशेष है: यह अपनी पैकेज्ड निर्देशिका की सामग्री को कॉन्फ़िगरेशन रूट में कॉपी करता है। क्योंकि सेटअप चलने पर कॉन्फ़िगरेशन रूट पहले से मौजूद होता है, `--copy argvus` को वर्तमान कोड में `--force` की आवश्यकता होती है।

सेटअप कुछ भी बदलने से पहले हर विकल्प को मान्य करता है। अमान्य ऐप नाम (खाली, `.` से शुरू होने वाले, या `/` वाले) अस्वीकार कर दिए जाते हैं।

## सत्र और पुनः लोड करें

`SUPER + SHIFT + R` `argvus sessionctl reload` चलाता है। सत्र नियंत्रक जेनरेट किए गए कॉन्फ़िगरेशन को लागू करता है और केवल उसके स्वामित्व वाले घटकों को पुनरारंभ करता है। यह `/usr/share/argvus` को होम डायरेक्टरी में कॉपी नहीं करता है, और यह विकृत JSON फ़ाइल को प्रतिस्थापित नहीं करता है।

## रात की रोशनी

**डेस्कटॉप और इनपुट > डिस्प्ले > नाइट लाइट** खोलें या `argvus control-center displays night-light` चलाएं। `argvus config display night-light` के माध्यम से तापमान, मैन्युअल सक्रियण और निश्चित स्थानीय शेड्यूल कॉन्फ़िगर करें। कमांड, स्थिति और रनटाइम आवश्यकताओं के लिए [नाइट लाइट](/docs/user-guide/night-light/) देखें।

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` साझा ARGVUS टर्मिनल फ्रेम के अंदर एक इंटरैक्टिव कमांड चलाता है। Ctrl+E फ़्रेम बंद कर देता है; इसका कॉलर स्थानीयकृत फ़ुटर की आपूर्ति करता है। इसे टर्मिनल के अंदर या `argvus tui-terminal --term kitty -- ...` को दिए गए आदेश के रूप में उपयोग करें। फ़्रेम हमेशा माउस को कैप्चर करता है और 10,000 पंक्तियों का इतिहास रखता है। जब कमांड माउस रिपोर्टिंग का अनुरोध करती है, तो फ़्रेम क्लिक, ड्रैग और व्हील घटनाएँ उसे भेजता है। अन्यथा मुख्य स्क्रीन पर किसी कमांड के लिए व्हील फ़्रेम का इतिहास स्क्रॉल करता है (हेडर में “↑ N” दिखता है, यानी कितनी पंक्तियाँ पीछे हैं), और पूर्ण-स्क्रीन कमांड को तीर कुंजियाँ भेजता है। बाएँ बटन का ड्रैग सामग्री क्षेत्र में टेक्स्ट चुनता है और बटन छोड़ने पर क्लिपबोर्ड पर कॉपी करता है। कोई कुंजी दबाने या पेस्ट करने पर लाइव स्क्रीन पर लौट आता है।

`argvus tui-terminal --term kitty --profile ai-agents` छिपे हुए टैब और केवल क्लिपबोर्ड शॉर्टकट के साथ एक समर्पित किट्टी कॉन्फ़िगरेशन का उपयोग करता है। कॉल करने वाला आदेश और शीर्षक प्रदान करता है; कक्षा `argvus-ai` के लिए विंडो प्लेसमेंट को हाइप्रलैंड नियम द्वारा नियंत्रित किया जाता है।

## लॉन्चर और खोज

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

खोज सेट करें: पसंदीदा, हाल की फ़ाइलें दिखाएँ, फ़ाइल नाम अनुक्रमित करें, अनुक्रमित फ़ोल्डर, बाहर रखा फ़ोल्डर, अनुक्रमण रोकें, छिपी फ़ाइलें शामिल करें, एनिमेशन कम करें.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

एप्लिकेशन लॉन्चर से खोलें: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). लेआउट मोड, विंडो की व्यवस्था और टास्कबार की जगह चुनें। **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: चुनें. **Enter**: लागू करें. **Esc**: बंद करें. नया लेआउट लागू करने पर मौजूदा वॉलपेपर बना रहता है।

थीम और मोड चयनक सत्र स्प्लैश के बिना अपनी विंडो में प्रगति दिखाते हैं। पुनः लोड से पहले टास्कबार की अंतिम स्थिति तैयार होती है और आवश्यक पुनरारंभ एक systemd लेनदेन में किए जाते हैं।

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle विंडो के प्रभावी कोने के रेडियस और Hyprland की वैश्विक ब्लर सेटिंग का पालन करता है। ऐनिमेशन चालू होने पर हमेशा फ़ेड का उपयोग होता है।

Lifecycle खुला रहने पर सभी मॉनिटर पर डेस्कटॉप क्लिक और स्क्रॉल रुक जाते हैं और Hyprland के सामान्य शॉर्टकट निलंबित रहते हैं।

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` नेविगेट करें · `Tab` पैनल बदलें · `/` खोज · `Esc` बंद करें

पैनल के कोने कंट्रोल सेंटर या मोड चयनकर्ता में तय की गई गोलाई का पालन करते हैं।

**ARGVUS क्लिपबोर्ड** · `argvus clipboard` · `Super + H` · `↑` `↓` (नेविगेट करें) · `/` (खोजें) · `Enter` (कॉपी करें) · `Delete` (इतिहास मिटाएँ) · `Esc` (बंद करें)

**ARGVUS क्लिपबोर्ड (TUI)** · `argvus clipboard --tui` · `↑` `↓` (नेविगेट करें) · लिखें (खोजें) · `Enter` (कॉपी करें) · `Ctrl+D` (इतिहास मिटाएँ) · `Esc` (बंद करें)

**ARGVUS लॉक होने का समय** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (नेविगेट करें) · `Enter` (चुनें) · `Esc` (बंद करें)

**ARGVUS मौसम** · `argvus weather` · `Super + Shift + W` · अब · अगले 24 घंटे · 7 दिन

- `argvus weather --gui` · प्रति घंटा / दैनिक · Tab टैब · ←/→ नेविगेट करें · R ताज़ा · L स्थान · U तापमान की इकाई · Esc बंद करें
- `argvus weather --tui` · अब / अगले 24 घंटे / 7 दिन · `Tab` / `← →` टैब · `↑ ↓` स्क्रॉल · `R` रीफ़्रेश · `L` स्थान · `Esc` बंद करें

स्थान · `argvus weather-location`

**कार्रवाइयाँ** → **तापमान की इकाई** · `Enter` · °C ↔ °F

## ARGVUS पासवर्ड जनरेटर

**ARGVUS पासवर्ड जनरेटर** · `argvus password-generator` · `Super + Shift + P` · लॉन्चर → **ARGVUS Password Generator**

Control Center → दिखावट → आवेदन शैली → ऐप्लिकेशन इंटरफ़ेस → ARGVUS Password Generator · TUI (डिफ़ॉल्ट) / GTK

- **यादृच्छिक** · 8–100 वर्ण · अंक · चिह्न
- **शब्द** · 3–20 भाग · बड़े अक्षर से शुरू करें · पूरे शब्द इस्तेमाल करें
- **पिन** · 3–12

`↑` `↓` / `Tab` नेविगेट करें · `←` `→` पासवर्ड का प्रकार चुनें / वर्ण / भाग · `Enter` / `Space` टॉगल

`C` **पासवर्ड कॉपी करें** · `R` **नया पासवर्ड बनाएँ** · `Esc` बंद करें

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

Enter एजेंट को अलग विंडो में खोलता है और चयनकर्ता को बंद करता है।

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · इतिहास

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

तीर कुंजियों से चयन हिलता है; `/` या टाइप करने पर खोज होती है; `Enter` चुनता है; `Tab` खोज और ग्रिड के बीच बदलता है; `Esc` पहले खोज साफ़ करता है, फिर वापस जाता है, फिर बंद करता है।

### ARGVUS TUI

ARGVUS TUI ऐप बिना टैब वाली फ़्लोटिंग विंडो में बीच में खुलते हैं। पारदर्शिता और धुंधलापन चालू होने पर लॉन्चर की पृष्ठभूमि धुंधली होती है।

**ARGVUS Emoji (TUI)** · 110 × 28 सेल

`Enter` सम्मिलित करें · `Ctrl+C` कॉपी करें

श्रेणी, इमोजी, उसके तारे या किसी बटन पर क्लिक किया जा सकता है; माउस व्हील सूची को स्क्रॉल करता है।

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` ओवरले खोलता है। `region` ओवरले को सही मोड में खोलता है। `window`, `monitor` और `all` तुरंत काम करते हैं: `image` चित्र लेता है, `video toggle` रिकॉर्डिंग शुरू या रोकता है, और `text` टेक्स्ट पढ़ता है। `video stop` रिकॉर्डिंग सहेजता है। `video status` स्थिति की एक पंक्ति प्रिंट करता है, और `video status --taskbar --follow` टास्कबार की स्थिति स्ट्रीम करता है। `history` कैप्चर इतिहास को दिखावट में चुने इंटरफ़ेस में खोलता है, जब तक `--gui` या `--tui` न दिया जाए।

`--delay` `0`, `3`, `5` या `10` सेकंड स्वीकार करता है। `argvus capture --help` उपयोग का तरीका प्रिंट करता है। कुंजियाँ, सेटिंग्स और फ़ाइलें [ARGVUS Capture](/docs/components/argvus-capture/) में बताई गई हैं।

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

एक कैप्चर के लिए `--lang` के साथ मॉडल कोड दें। सहेजी गई पसंद वैसी ही रहेगी।

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` को बिना `--active-window` या `--region` के चलाने पर वह ARGVUS Capture से क्षेत्र माँगता है। क्षेत्र ARGVUS Capture में टेक्स्ट मोड में चुना जाता है। `slurp` का उपयोग नहीं होता।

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

## श्रुतलेख · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**वाक् पहचान** · GTK / TUI. ऐप्लिकेशन इंटरफ़ेस में प्रतिलेख की विंडो चुनें। रिकॉर्डिंग संकेतक GTK में रहता है।

- GTK · `Enter` रोकें · `Esc` रद्द करना
- GTK / TUI · `Enter` कॉपी करें · `Esc` बंद करें
  > आपने प्रतिलेख कॉपी नहीं किया है। क्या आप वाकई विंडो बंद करना चाहते हैं?

माइक्रोफ़ोन म्यूट है। बोलकर लिखने के लिए इसे अनम्यूट करें।

### सहायक उपकरण · `argvus-assistive-tools`

- स्क्रीन रीडर (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- वाक् पहचान (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Orca चल रहा हो तो ARGVUS इंटरफ़ेस की भाषा बदलने पर वह अपने आप दोबारा शुरू होता है।
