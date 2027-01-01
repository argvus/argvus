---
title: ARGVUS انسٹال کریں۔
description: ARGVUS کو انسٹال کریں، اپ ڈیٹ کریں، ہٹائیں اور کنفیگر کریں۔
---

ARGVUS دستخط شدہ OrbitBits پیکیج ریپوزٹری (packages.orbitbits.com) کے ذریعے آرک لینکس پیکیج کے طور پر تقسیم کیا جاتا ہے۔

## انسٹال کرنے سے پہلے

ARGVUS انسٹال کرنے سے پہلے آفیشل Arch Linux `multilib ` ریپوزٹری کو فعال کریں۔ `/etc/pacman.conf ` میں ترمیم کریں اور `[multilib]` سیکشن اور اس کی ` Include` لائن دونوں کو غیر تبصرہ کریں:

```ini
[multilib]
Include = /etc/pacman.d/mirrorlist
```

پھر پیکیج ڈیٹا بیس کو ہم آہنگ کریں اور مکمل سسٹم اپ گریڈ کریں:

```sh
sudo pacman -Syu
```

فوری انسٹالر OrbitBits ریپوزٹری کو تشکیل دیتا ہے، لیکن `multilib` کو آپ کے لیے فعال نہیں کرتا ہے۔

## فوری انسٹال کریں۔

آرک لینکس کی تازہ تنصیب پر، آپ پہلے کسی دوسرے ڈیسک ٹاپ ماحول کو انسٹال کیے بغیر براہ راست TTY سے ARGVUS انسٹال کر سکتے ہیں۔

چلائیں:

```sh
curl -fsSL https://argvus.orbitbits.com/install.sh | sh
```

انسٹالر:

1. OrbitBits سائننگ کلید ڈاؤن لوڈ کرتا ہے، اس کے فنگر پرنٹ کی جانچ کرتا ہے، اسے درآمد کرتا ہے اور مقامی طور پر دستخط کرتا ہے۔
2. OrbitBits پیکیج ریپوزٹری کو کنفیگر کرتا ہے۔
3. پیکج ڈیٹا بیس کو اپ ڈیٹ کرتا ہے۔
4. `argvus` پیکیج اور اس کے انحصار کو انسٹال کرتا ہے۔

انسٹالیشن کے بعد، لاگ آؤٹ کریں اور اپنے ڈسپلے مینیجر سے **ARGVUS** کو منتخب کریں۔

> **نوٹ:** فوری انسٹالر کو `curl `، ` sudo`، اور معیاری آرک لینکس پیکیج مینجمنٹ ٹولز کی ضرورت ہوتی ہے۔

## صرف ذخیرہ کنفیگر کریں۔

ڈیسک ٹاپ کو انسٹال کیے بغیر OrbitBits پیکیج ریپوزٹری کو ترتیب دینے کے لیے، چلائیں:

```sh
curl -fsSL https://argvus.orbitbits.com/repo-install.sh | sh
```

اس کے بعد دستی طور پر ARGVUS انسٹال کریں:

```sh
sudo pacman -Syu argvus
```

## دستی تنصیب

اگر آپ ریپوزٹری کو مرحلہ وار ترتیب دینے کو ترجیح دیتے ہیں تو درج ذیل کمانڈز استعمال کریں۔

### 1. ریپوزٹری سائننگ کلید ڈاؤن لوڈ کریں۔

```sh
curl -fsSLo /tmp/orbitbits.gpg https://packages.orbitbits.com/keys/orbitbits.gpg
```

### 2. دستخطی کلید درآمد کریں۔

```sh
sudo pacman-key --add /tmp/orbitbits.gpg
```

### 3. کلید پر مقامی طور پر دستخط کریں۔

پہلی کمانڈ کلید کا فنگر پرنٹ دکھاتی ہے۔ دستخط کرنے سے پہلے تصدیق کریں کہ یہ `DE28 149E 82A4 6E51 82C4 2E71 6FC4 9061 3020 3368` ہے۔

```sh
pacman-key --finger DE28149E82A46E5182C42E716FC4906130203368
sudo pacman-key --lsign-key DE28149E82A46E5182C42E716FC4906130203368
```

### 4. OrbitBits ریپوزٹری کو کنفیگر کریں۔

```sh
curl -fsSL https://packages.orbitbits.com/arch/orbitbits.conf \
  | sudo tee /etc/pacman.d/orbitbits.conf
```

ذخیرہ کنفیگریشن کو `/etc/pacman.conf` میں شامل کریں:

```sh
echo "Include = /etc/pacman.d/orbitbits.conf" \
  | sudo tee -a /etc/pacman.conf
```

ریپوزٹری کنفیگریشن `[orbitbits]` ریپوزٹری شامل کرتی ہے، جہاں ARGVUS پیکیج شائع ہوتے ہیں، `SigLevel = Required` کے ساتھ۔ Pacman پیکجوں کو صرف اس صورت میں قبول کرتا ہے جب ان کے دستخط درست ہوں اور مقامی کیرنگ کے ذریعے قابل اعتماد ہوں۔

### 5. ARGVUS انسٹال کریں۔

```sh
sudo pacman -Syu argvus
```

انسٹالیشن کے بعد، لاگ آؤٹ کریں اور اپنے ڈسپلے مینیجر سے **ARGVUS** کو منتخب کریں۔

## اپ ڈیٹ

باقی آرک لینکس کے ساتھ مل کر ARGVUS کو اپ ڈیٹ کریں:

```sh
sudo pacman -Syu
```

صرف ARGVUS پیکیج کو اپ ڈیٹ کرنے کے لیے:

```sh
sudo pacman -S argvus
```

> **تجویز:** آرک لینکس عام طور پر انفرادی پیکجوں کو اپ ڈیٹ کرنے کے بجائے `sudo pacman -Syu` کے ساتھ مکمل سسٹم اپ گریڈ کرنے کی تجویز کرتا ہے۔

## ARGVUS کو ہٹا دیں۔

انحصار کو برقرار رکھتے ہوئے ARGVUS کو ہٹا دیں جو اب بھی دوسرے انسٹال شدہ پیکجوں کے لیے درکار ہیں:

```sh
sudo pacman -R argvus
```

ARGVUS اور انحصار کو ہٹا دیں جو اب کسی انسٹال شدہ پیکیج کے لیے درکار نہیں ہیں:

```sh
sudo pacman -Rns argvus
```

### OrbitBits ریپوزٹری کو ہٹا دیں۔

اگر آپ OrbitBits پیکیج ریپوزٹری کو بھی ہٹانا چاہتے ہیں تو اس کی کنفیگریشن کو ہٹا دیں۔ اس ریپوزٹری سے انسٹال کیے گئے دوسرے پیکیج، صرف ARGVUS نہیں، بھی اپ ڈیٹ حاصل کرنا بند کر دیں گے:

```sh
sudo rm /etc/pacman.d/orbitbits.conf
```

پھر `/etc/pacman.conf` سے متعلقہ لائن کو ہٹا دیں:

```text
Include = /etc/pacman.d/orbitbits.conf
```

آپ اس کے ساتھ فائل میں ترمیم کر سکتے ہیں:

```sh
sudo nano /etc/pacman.conf
```

### دستخط کرنے والی کلید کو ہٹا دیں۔

پیک مین کیرنگ سے OrbitBits ریپوزٹری سائننگ کلید کو ہٹانے کے لیے، یہ کمانڈ چلائیں:

```sh
sudo pacman-key --delete DE28149E82A46E5182C42E716FC4906130203368
```

> **انتباہ:** اس کلید کو صرف اس وقت ہٹائیں جب آپ OrbitBits ریپوزٹری کو بھی ہٹا رہے ہوں۔ دیگر OrbitBits پیکیجز کو اس کی ابھی بھی ضرورت ہو سکتی ہے۔

## صارف کی ترتیب

پیکیج کی تنصیب `$HOME ` میں کنفیگریشن نہیں لکھتی ہے۔ ARGVUS `/usr/share/argvus` سے پیکڈ ڈیفالٹس پڑھتا ہے اور انہیں آپ کی ہوم ڈائرکٹری میں کاپی کیے بغیر کام کرتا ہے۔

رن ٹائم کنفیگریشن اس عمومی ترجیح کی پیروی کرتی ہے:

```text
~/.config/argvus/data/generated/<app>  ->  ~/.config/argvus/data/<component>/<app>  ->  $XDG_CONFIG_HOME/<app>  ->  /usr/share/argvus/<app>  ->  upstream defaults
```

`argvus-config ` وہ واحد جزو ہے جو `~/.config/argvus/data/generated/` لکھتا ہے، اور وہ پروجیکشن ایکٹو لیئر ہے: ایک منظم یا مقامی کاپی صرف اس وقت اثر انداز ہوتی ہے جب متعلقہ تیار کردہ فائل غائب ہو۔ARGVUS کے زیر انتظام کنفیگریشن `~/.config/argvus/` کے تحت رہتی ہے۔ ایک اختیاری `$XDG_CONFIG_HOME/<app>` اوور رائڈ ان ایپلی کیشنز کے لیے دستیاب رہتا ہے جو مقامی صارف کنفیگریشن کو سپورٹ کرتی ہیں۔

`argvus --setup` ڈسپیچر اختیاری ہے اور واضح دستی کے لیے ہے۔
اوور رائیڈ کرتا ہے، بازیابی نہیں۔ اگر `~/.config/argvus ` کو حذف کر دیا جاتا ہے، ` SUPER + SHIFT + R`
کیننیکل پروفائل اور جنریٹڈ رن ٹائم اسٹیٹ کو نارمل کے ذریعے دوبارہ بناتا ہے۔
پائپ لائن کو دوبارہ لوڈ کریں۔

```sh
argvus --setup --copy foot-tui
argvus --setup --copy kitty-tui
argvus --setup --copy-all
```

`--copy-all` تعاون یافتہ TUI پروفائل فائلوں کی ایک واضح اجازت یافتہ فہرست ہے۔ یہ
`/usr/share/argvus` کلون نہیں کرتا اور اسکرپٹس، خدمات، اثاثوں کو کاپی نہیں کرتا،
تیار کردہ فائلیں یا `config.json `۔ کرنٹ دیکھنے کے لیے ` argvus --setup --help` چلائیں۔
اختیارات ایک بار کاپی ہونے کے بعد، فائلیں صارف کی ملکیت میں اوور رائیڈز اور پیکیج بن جاتی ہیں۔
اپ گریڈ ان کی جگہ نہیں لیتے ہیں۔

موجودہ کاپی شدہ کنفیگریشن کو تبدیل کرنے کے لیے، `--force` استعمال کریں۔ ARGVUS اسے تبدیل کرنے سے پہلے ٹائم اسٹیمپڈ بیک اپ بناتا ہے:

```sh
argvus --setup --copy <app> --force
```

## Hyprland صارف کو اوور رائیڈ کرتا ہے۔

مکمل ہائپرلینڈ اوور رائیڈ گائیڈ کے لیے، بشمول ایک مکمل مقامی ترتیب اور بڑھنے والے ARGVUS ٹکڑوں کے درمیان فرق، دیکھیں [Hyprland overrides](/docs/argvus-hyprland/hyprland-overrides/)۔

```sh
mkdir -p ~/.config/argvus/data/hypr
nano ~/.config/argvus/data/hypr/user.lua
```

### ورچوئل مشین فال بیک

ARGVUS `systemd-detect-virt --vm` کے ذریعے ورچوئل مشین کا پتہ لگاتا ہے اور ورچوئل مشین کی فراہم کردہ GPU کی بنیاد پر رینڈرر منتخب کرتا ہے۔ سافٹ ویئر رینڈرنگ صرف اس وقت استعمال ہوتی ہے جب ورچوئل مشین میں 3D ایکسلریشن نہ ہو۔ دیکھیں [ورچوئل مشینیں](/docs/user-guide/virtual-machines/)۔

اگر خودکار انتخاب آپ کی ورچوئل مشین پر کام نہ کرے تو `/etc/environment` میں `ARGVUS_VM_RENDERING` سیٹ کریں:

```sh
ARGVUS_VM_RENDERING=software
```

قدریں `auto` (پہلے سے طے شدہ)، `software` اور `hardware` ہیں۔ مشین کو ری بوٹ کریں تاکہ لاگ ان اسکرین اور سیشن دونوں قدر پڑھ سکیں۔

نتیجے کی تصدیق کے لیے یہ استعمال کریں:

```sh
argvus virtualization environment
```

ورچوئل مشین میں آؤٹ پٹ میں `ARGVUS_VM_RENDERER=software` یا `ARGVUS_VM_RENDERER=hardware` شامل ہوتا ہے۔
