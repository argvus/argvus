---
title: Komut satırı
description: argvus komutu, alt komutları, tuş atamaları için tutulan işaretler ve her birinin çalıştığı yer.
---

`/usr/bin/argvus`, ARGVUS'un halka açık giriş noktasıdır. `argvus-cli` kasasından oluşturulmuş bir Rust programıdır. Her alt komut ya o programın içinde çalışır, komutlar dizininden çalıştırılabilir bir yardımcı dosyayı çalıştırır ya da paketlenmiş bir komut dosyasını çalıştırır.

Sürümünüzle birlikte yüklenen liste için `argvus --help` komutunu çalıştırın. Alt komutlar, baştaki `--` olmadan yazılır. `--` formları yalnızca bir tuş bağlama veya masaüstü girişinin bunları kullandığı yerde tutulur.

## Her komutun çalıştığı yer

- **İşlem içi:** komut, çalışma alanının bir kitaplığıdır ve `argvus` içinde çalışır. Ayrı bir yürütülebilir dosya mevcut değildir. Bunlar `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` ve `setup`.
- **Yardımcı:** `/usr/lib/argvus/commands/`'da `argvus` paketi tarafından yüklenen ayrı bir yürütülebilir dosya. Bunlar `control-center` (terminal uygulaması), `argvus-du` (`argvus du` ile piyasaya sürüldü) ve GTK 4 uygulamaları `taskbar-calendar`, `removable-devices`, `focus` ve GTK 4 uygulamalarıdır. `clock`.
- **Özel yürütülebilir dosya:** `/usr/lib/argvus/commands/`'da başka bir paketin yüklediği yürütülebilir dosya. `argvus` yalnızca onu başlatır. Bunlar arasında `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` ve `greeter-*` giriş noktaları.
- **Komut Dosyası:** `/bin/sh` ile çalıştırılan paketlenmiş bir kabuk komut dosyası. Bunlar aşağıda listelenen Hyprland komut dosyası komutlarıdır.

`ARGVUS_COMMANDS_DIR`, testler ve `DESTDIR` kontrolleri için komutlar dizinini değiştirir. Orada bulunmayan özel bir yürütülebilir dosya `PATH`'da aranır.

## Uygulama başına tek pencere

ARGVUS uygulamalarının çoğu tek pencere tutar. Yeniden başlatmak ikinci bir pencere açmaz. Pencere zaten açıksa Hyprland onu odaklar (başka bir çalışma alanındaysa oraya geçer) ve yeni komut hiçbir şey açmadan sona erer. Bu şunlar için geçerlidir:

- `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` ve `weather --tui` ile başlatılan terminal seçicileri;
- GTK katmanları `argvus clipboard --gui` ve `argvus weather --gui`. Bunların kendi çalışma alanı yoktur (layer-shell katmanlarıdır), bu yüzden ikinci çağrı bir şey yapmaz: bir kopya açmaz ve ilk pencereyi kapatmaz. `argvus weather-location` kendi kilidine sahiptir;
- `argvus control-center` ve `argvus game-snake`;
- bağımsız `argvus-connect`, `argvus-todo`, `argvus-backup` ve `argvus-wellness` paketleri; bunlar kendi depolarında aynı kuralı uygular.

Hyprland dışında pencere bulunamaz; bu nedenle `$XDG_RUNTIME_DIR` içindeki `argvus-<name>.lock` kilit dosyası karar verir (ayarlı değilse `/tmp`).

İstisnalar: `argvus ferret` birden fazla pencere açabilir. `argvus terminal`, `argvus spf` ve `argvus yazi` tek pencereyle sınırlı değildir. `argvus viewer` tek pencereyle sınırlı değildir; her başlatmada yeni bir pencere açılır. `argvus files` da her başlatmada yeni bir pencere açar.

## Alt komutlar

| Komut | Koşular | Notlar |
| --- | --- | --- |
| `argvus config ...` | Süreçte | Yapılandırma modeli ve araçları. Ayrıca `theme-switch` ve `effects-toggle` tarafından da ulaşıldı. |
| `argvus theme ...` | Süreçte | `apply ID` tema anahtarıdır (`theme-switch` ile aynı). Tema yapıları: `list` yüklü temalar, `check DIRECTORY` yüklü şablonlara karşı bir tema, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. Bkz. [Görünüm ve temalar](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | Süreçte | Çeviriler: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | Süreçte | SSH anahtar yöneticisi. `gpg`, GPG alt komutlarının takma adıdır. |
| `argvus gpg ...` | Süreçte | GPG anahtarları: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | Süreçte | Proje seçici; ARGVUS Projects için seçilen arayüzde (tek çalıştırma için `--gui` veya `--tui`). |
| `argvus ssh ...` | Süreçte | SSH sunucu seçici; ARGVUS SSH için seçilen arayüzde: `[--gui\|--tui]`, `open HOST`, `list`. `list` dışında SSH hizmetinin (`sshd.service` veya `sshd.socket`) çalışmasını gerektirir. |
| `argvus terminal ...` | Süreçte | ARGVUS terminal profili. |
| `argvus system-monitor ...` | Süreçte | Btop sistem monitörü; `--gpu` yalnızca GPU kutularını seçer ve `--panel [--cpu|--mem|--gpu]` bunu ARGVUS TUI kabuğuna yerleştirir. |
| `argvus du` | Yardımcı (terminal uygulaması) | ARGVUS Disk Kullanım Analizcisini özel bir Kitty penceresinde açar ve ncdu'yu çalıştırır. |
| `argvus network ...` | Süreçte | NetworkManager durumu ve kontrolleri (`networkctl` takma ad olarak tutulur). |
| `argvus bluetooth ...` | Süreçte | Bluetooth durumu ve kontrolleri (`bluetoothctl` takma ad olarak tutulur). |
| `argvus widget-telemetry block ...` | Süreçte | Taskbar telemetri bloğu. Bu barın sıcak yoludur. || `argvus widget-telemetry toggle ...` | Süreçte | Telemetri bloklarını ve sıralarını açar, kapatır. |
| `argvus game-snake` | Özel yürütülebilir dosya | Bağımsız `argvus-game-snake` projesinden terminal Snake oyunu, isteğe bağlı bir paket. Bir terminalin dışında bir tane açılır. |
| `argvus connect` | Özel yürütülebilir dosya | ARGVUS Connect, okuma ve yazma erişimli bir klasör olarak Google Drive; bağımsız `argvus-connect` paketinden, isteğe bağlı bir paket. Kurulu değilse komut durur ve nasıl kurulacağını gösterir (`sudo pacman -S argvus-connect`). Biçimler: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Özel yürütülebilir dosya | ARGVUS TODO, yerel öncelikli bir görev yöneticisi (projeler, bölümler ve görevler); GTK penceresi ve TUI ile, bağımsız `argvus-todo` paketinden, isteğe bağlı bir paket. Kurulu değilse komut durur ve nasıl kurulacağını gösterir (`sudo pacman -S argvus-todo`). Biçimler: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Tüm bağımsız değişkenler değiştirilmeden iletilir. |
| `argvus backup` | Özel yürütülebilir dosya | ARGVUS Backup, restic tabanlı bir yedekleme aracı; GTK penceresi ve TUI ile, bağımsız `argvus-backup` paketinden, isteğe bağlı bir paket. Kurulu değilse komut durur ve nasıl kurulacağını gösterir (`sudo pacman -S argvus-backup`). Biçimler: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Tüm bağımsız değişkenler değiştirilmeden iletilir. |
| `argvus wellness` | Özel yürütülebilir dosya | ARGVUS Wellness, göz molaları, su içme ve hareket için hatırlatıcılar; GTK penceresi ve TUI ile, bağımsız `argvus-wellness` paketinden, isteğe bağlı bir paket. Kurulu değilse komut durur ve nasıl kurulacağını gösterir (`sudo pacman -S argvus-wellness`). Biçimler: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Tüm bağımsız değişkenler değiştirilmeden iletilir. |
| `argvus viewer` | Özel yürütülebilir dosya | ARGVUS Viewer, GTK penceresiyle resim ve PDF görüntüleyici; bağımsız `argvus-viewer` paketinden; bunu `argvus` bağımlılık olarak kurar. Kurulu değilse komut durur ve nasıl kurulacağını gösterir (`sudo pacman -S argvus-viewer`). Biçimler: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Tüm argümanlar değiştirilmeden iletilir. |
| `argvus files` | Özel yürütülebilir dosya | ARGVUS Files, GTK 4 penceresiyle dosya yöneticisi; bağımsız `argvus-files` paketinden; bunu `argvus` bağımlılık olarak kurar. Kurulu değilse komut durur ve nasıl kurulacağını gösterir (`sudo pacman -S argvus-files`). Biçimler: `argvus files [--select] [--split] [PATH...]`. Tüm argümanlar değiştirilmeden iletilir. |
| `argvus wallpapers [--gui\|--tui]` | Yönlendirici → GTK penceresi veya terminal galerisi | ARGVUS Wallpapers, duvar kağıdı galerisi. Bayrak olmadan Uygulama arayüzleri içinde ARGVUS Wallpapers için seçilen arayüzü açar (varsayılan olarak terminal galerisi); `--tui` terminal galerisini, `--gui` GTK penceresini yalnızca bu çalıştırma için açar. |
| `argvus firewall` | Özel yürütülebilir dosya | ARGVUS Firewall, bu bilgisayarın güvenlik duvarı; GTK penceresi ve TUI ile `argvus-firewall` paketinden gelir. Komut verilmezse ARGVUS Firewall için seçilen arayüzü açar. Biçimler: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Yardımcı (terminal uygulaması) | Kontrol Merkezini açar veya zaten açık olan pencereye odaklanır. |
| `argvus welcome [--if-needed]` | Sevk Görevlisi → Kontrol Merkezi | Kontrol Merkezinde entegre Hoş Geldiniz sayfasını açar. `--if-needed`, Hoş Geldiniz'in zaten görüntülendiğini, tamamlandığını veya kapatıldığını kullanıcı başına ilerleme kaydetmediği sürece bir kez açılır. |
| `argvus taskbar-calendar [args]` | GTK 4 uygulaması | Varsayılan olarak `toggle` şeklindedir. |
| `argvus removable-devices [args]` | GTK 4 uygulaması | Varsayılan olarak `menu` şeklindedir. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 uygulaması | ARGVUS Odak açılır penceresi. Oturum başına bir örnek. |
| `argvus focus status --taskbar [--follow]` | Süreçte | Focus görev çubuğu göstergesini Taskbar JSON olarak yayar; `--follow`, GTK yüklenmeden değişiklikleri aktarıyor. |
| `argvus capture ...` | Özel çalıştırılabilir dosya | Ekran görüntüleri, ekran kaydı, metin okuma ve yakalama geçmişi. Aşağıdaki ARGVUS Capture bölümüne bakın. |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 uygulaması | ARGVUS Saat açılır penceresi. Oturum başına bir örnek; `--background`, alarmları açılır pencere olmadan aktif tutar. |
| `argvus loading-theme ...` | Paketlenmiş `splash`, `/usr/lib/argvus/loading-theme/splash`'da | Doğrudan oturum yeniden yüklemelerinin yer paylaşımı; bir tema anahtarı onu kullanmaz. |
| `argvus session`, `start`, `tty`, `sessionctl` | Özel yürütülebilir dosyalar | Oturum giriş noktaları ve oturum denetleyicisi. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Özel yürütülebilir dosyalar | Karşılama giriş noktaları. |
| `argvus accounts` | Özel yürütülebilir dosyalar | Hesap araçları. |
| `argvus launcher`, `snippets`, `git` | Özel yürütülebilir dosyalar | Başlatıcı ve seçici araçlar. |
| `argvus tui-terminal` | Süreçte | TUI uygulamaları için terminal sarıcı. |
| `argvus sensors` | Süreçte | `sensors -j`'dan canlı sıcaklığa genel bakış. |
| `argvus virtualization [environment]` | Süreçte | Bu makinenin sanallaştırma platformunu gösterir; fiziksel donanımda `none`. `environment`, sanal makineler için oturum değişkenlerini gösterir (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` ve yazılım oluşturma kullanılırken `LIBGL_ALWAYS_SOFTWARE`, `ARGVUS_LOW_POWER`). Bkz. [Sanal makineler](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Özel yürütülebilir dosya | Tuş haritası yardımcısı. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Özel yürütülebilir dosyalar | Bildirimler, görüntüleme ve görev çubuğu eylemleri. |
| `argvus setup [options]` | Süreçte | Paketlenmiş varsayılanları kullanıcı yapılandırmasına kopyalar. Aşağıya bakın. |

Bildirim göstergesi, Dunst’un Rahatsız Etmeyin modunu `argvus notifications taskbar --follow` ile izler. Olay tabanlı izleme kullanılamadığında görev çubuğu mevcut durum komutunu iki saniyede bir çalıştırır.

Kayıt göstergesi durum bilgisini `argvus capture video status --taskbar --follow` komutundan alır; her değişiklik için bir JSON satırı gelir. Olay izleme kullanılamadığında görev çubuğu `argvus capture video status` komutunu saniyede bir çalıştırır.

Bağımsız değişkenler, boşluklar ve boş değerler de dahil olmak üzere değiştirilmeden iletilir. Standart giriş, çıkış, hata, sinyaller ve çıkış durumu çalışan komuta aittir. Bilinmeyen bir ad, `argvus --help`'yu çalıştırmak için bir ipucu vererek başarısız oluyor. İşlem sırasında çalışan bir komut, değiştirilmiş bir değeri iletmek yerine geçerli UTF-8 olmayan bir bağımsız değişkeni (çıkış durumu 2) reddeder; Ayrı bir programı çalıştıran komutlar, baytları değişmeden alır.

## Bayraklar ve takma adlar

Bu adlar, tuş atamalarının, masaüstü girişlerinin ve eski komut dosyalarının çalışmaya devam etmesi için mevcuttur. Yeni kodda alt komut formunu tercih edin.

| Bayrak veya takma ad | Eşdeğer |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (`about` ve `apps` sayfalarıyla) |
| `--printers` / `argvus printers` | `control-center printers` |
| `--displays`, `--monitors` sayfası | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | dosya yöneticisi (`spf`) |
| `--yazi`, `--yazy` | dosya tarayıcısı (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | `tty`'yu başlatır (hiçbir bağımsız değişken iletilmez) |
| `--version`, `-V`, `version` | baskılar `ARGVUS <version>` |
| `help`, `--help`, `-h` | kullanımı yazdırır || `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

Kontrol Merkezi, eski sayfa bayraklarını ilk argüman olarak kabul eder ve bunları sayfa adlarıyla eşler. Örnekler: `--apps`, `apps` olur, `--keyboard-layout`, `locale` olur ve `--hostname`, `system` olur.

## Hyprland komut dosyası komutları

Bunlar paketlenmiş komut dosyalarını çalıştırır ve Hyprland yapılandırması tarafından kullanılır:

`scratchpad`, weather-location  toggle-sidebar  emoji-picker  `spaces-switch` ,  `emoji-picker`  `toggle-sidebar`  `weather-location`  `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`, brightness-switch, toggle-mode, idle-timeout, keep-awake, hypr-power-menu.

`argvus hypr-screenshot`, `argvus capture` komutunun eski adıdır ve seçenekleri `argvus capture` komutuna çevrilir. Kullanıcı yapılandırmasındaki `hypr-screenshot.sh` kopyası yalnızca bu yolu değiştirir. Aşağıdaki ARGVUS Capture bölümüne bakın.

Kullanıcının yapılandırmasındaki bir komut dosyası, paketlenmiş olanı geçersiz kılar. Arama sırası, hyprland. Arama sırası: kullanıcının yapılandırma kopyası, ardından ARGVUS veri kopyası, ardından durum kopyası, ardından oluşturulan kopya ve ancak bundan sonra  `hyprland.lua` `/usr/share/argvus` altında paketlenmiş dosya.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Ada veya anahtar sözcüğe göre ara   Enter Ekle   Ctrl+C Kopyala   Ctrl+D Favoriler   Esc.

Seçici Tümü sekmesinde açılır. Sol ve sağ ok tuşları kategoriyi değiştirir. Terminal sürümünde (`--tui`) Tab odağı liste, Ekle, Kopyala ve Favori arasında döndürür; Shift+Tab ters yönde gider. Enter odaktaki düğmeyi çalıştırır; listedeyken emojiyi ekler. Bir düğme odaktayken sol ve sağ ok tuşları ten rengini seçer. Yukarı ve aşağı ok tuşları emoji listesinde gezinir.

## Örnekler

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

## Kurulum

`argvus setup`, paketlenmiş varsayılanları `/usr/share/argvus/<app>`'dan `~/.config/argvus/data/<app>`'ya kopyalar, böylece bunları özelleştirebilirsiniz. Paketlenmiş dosyaları asla düzenlemez.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

Zaten var olan bir hedef raporlanır ve `--force` verilmediği sürece yalnız bırakılır. `--force` ile mevcut dizin, kopyadan önce `<name>.bak-<timestamp>` olarak yeniden adlandırılır.

`argvus` uygulaması özeldir: paketlenmiş dizininin içeriğini yapılandırma köküne kopyalar. Kurulum çalıştırıldığında yapılandırma kökü zaten mevcut olduğundan, `--copy argvus`'nun geçerli kodda `--force`'ya ihtiyacı vardır.

Kurulum, herhangi bir şeyi değiştirmeden önce her seçeneği doğrular. Geçersiz uygulama adları (boş, `.` ile başlayan veya `/` içeren) reddedilir.

## Oturum ve yeniden yükleme

`SUPER + SHIFT + R`, `argvus sessionctl reload`'yu çalıştırır. Oturum denetleyicisi oluşturulan yapılandırmayı uygular ve yalnızca sahip olduğu bileşenleri yeniden başlatır. `/usr/share/argvus`'yu ana dizine kopyalamaz ve hatalı biçimlendirilmiş bir JSON dosyasının yerini almaz.

## Gece Lambası

**Masaüstü ve Giriş > Ekranlar > Gece Işığı**'nı açın veya `argvus control-center displays night-light`'yu çalıştırın. `argvus config display night-light` aracılığıyla sıcaklığı, manuel aktivasyonu ve sabit yerel programları yapılandırın. Komutlar, durum ve çalışma zamanı gereksinimleri için [Gece Işığı](/docs/user-guide/night-light/) konusuna bakın.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]`, paylaşılan ARGVUS terminal çerçevesi içinde etkileşimli bir komut çalıştırır. Ctrl+E çerçeveyi kapatır; arayan kişi yerelleştirilmiş altbilgiyi sağlar. Bunu bir terminalin içinde veya `argvus tui-terminal --term kitty -- ...`'ya iletilen komut olarak kullanın. Çerçeve fareyi her zaman yakalar ve 10.000 satırlık geçmişi tutar. Komut fare raporlaması istediğinde çerçeve tıklamaları, sürüklemeleri ve tekerlek olaylarını ona iletir. Aksi halde tekerlek, ana ekrandaki bir komutun çerçeve geçmişinde kaydırır (üst bilgide geri kaydırılan satır sayısı “↑ N” olarak görünür) ve tam ekran komutlara ok tuşları gönderir. Sol düğme sürüklemesi içerik alanındaki metni seçer ve düğme bırakıldığında panoya kopyalar. Bir tuşa basmak veya yapıştırmak canlı ekrana döndürür.

`argvus tui-terminal --term kitty --profile ai-agents`, gizli sekmelere ve yalnızca pano kısayollarına sahip özel bir Kitty yapılandırması kullanır. Arayan kişi komutu ve unvanı sağlar; pencere yerleşimi `argvus-ai` sınıfı için Hyprland kuralıyla gerçekleştirilir.

## Başlatıcı ve Arama

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Aramayı yapılandır: Favoriler, Son dosyaları göster, Dosya adlarını dizine ekle, Dizinlenen klasör, Hariç tutulan klasör, Dizinlemeyi duraklat, Gizli dosyaları dahil et, Animasyonları azalt.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Uygulama başlatıcısından açın: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Yerleşim modunu, pencere düzenini ve görev çubuğunun konumunu seçin. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Seç. **Enter**: Uygula. **Esc**: Kapat. Bir düzen uygulandığında mevcut duvar kâğıdı korunur.

Seçilmeyen kartların opaklığı %40; alt mod önizlemelerinin boyutu ana önizlemelerin %75’idir.

Tema ve mod seçicileri oturum açılış ekranı olmadan ilerlemeyi kendi pencerelerinde gösterir. Yeniden yüklemeden önce görev çubuğunun son konumu hazırlanır; gerekli yeniden başlatmalar tek bir systemd işleminde birleştirilir.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle, etkin pencere köşe yarıçapını ve Hyprland genel bulanıklık ayarlarını izler. Animasyonlar açıkken her zaman solma geçişini kullanır.

Lifecycle açıkken tüm monitörlerde masaüstü tıklamaları ve kaydırma engellenir, normal Hyprland kısayolları askıya alınır.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Gezin · `Tab` Panel değiştir · `/` Arama · `Esc` Kapat

Panel köşeleri, Denetim Merkezi veya mod seçicide ayarlanan yuvarlaklığı kullanır.

**ARGVUS Pano** · `argvus clipboard` · `Super + H` · `↑` `↓` (Gezin) · `/` (Ara) · `Enter` (Kopyala) · `Delete` (Geçmişi temizle) · `Esc` (Kapat)

**ARGVUS Pano (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Gezin) · Yazın (Ara) · `Enter` (Kopyala) · `Ctrl+D` (Geçmişi temizle) · `Esc` (Kapat)

**ARGVUS Kilit zaman aşımı** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Gezin) · `Enter` (Seç) · `Esc` (Kapat)

**ARGVUS Hava** · `argvus weather` · `Super + Shift + W` · Şimdi · Sonraki 24 saat · 7 gün

- `argvus weather --gui` · Saatlik / Günlük · Tab Sekmeler · ←/→ Gezin · R Yenileme · L Konum Location · U Sıcaklık birimi · Esc Kapat
- `argvus weather --tui` · Şimdi / Sonraki 24 saat / 7 gün · `Tab` / `← →` Sekmeler · `↑ ↓` Kaydır · `R` Yenile · `L` Konum · `Esc` Kapat

Konum Location · `argvus weather-location`

**Eylemler** → **Sıcaklık birimi** · `Enter` · °C ↔ °F

## ARGVUS Parola Üretici

**ARGVUS Parola Üretici** · `argvus password-generator` · `Super + Shift + P` · Launcher → **ARGVUS Password Generator**

Control Center → Görünüm görünümü → Uygulama Style → Uygulama arayüzleri → ARGVUS Password Generator · TUI (Varsayılan olarak) / GTK

- **Rastgele** · 8–100 karakterler · Sayılar · Simgeler
- **Kelimeler** · 3–20 parçalar · Büyük harfle başla · Tam kelimeler kullan
- **PIN** · 3–12

`↑` `↓` / `Tab` Gezin · `←` `→` Parola türünü seçin / Karakterler / Parçalar · `Enter` / `Space` Toggle

`C` **Parolayı kopyala** · `R` **Yeni parola üret** · `Esc` Kapat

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

Enter, aracıyı ayrı bir pencerede açar ve seçiciyi kapatır.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Geçmiş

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

Ok tuşları seçimi taşır; `/` veya yazmak aramayı başlatır; `Enter` seçer; `Tab` arama ile ızgara arasında geçiş yapar; `Esc` aramayı temizler, geri döner, sonra kapatır.

### ARGVUS TUI

ARGVUS TUI uygulamaları sekmesiz, ortalanmış yüzen pencerelerde açılır. Saydamlık ve bulanıklaştırma etkinken başlatıcının arka planı bulanıklaşır.

**ARGVUS Emoji (TUI)** · 110 × 28 hücre

`Enter` Ekle · `Ctrl+C` Kopyala

Bir kategoriye, emojiye, yıldızına veya bir düğmeye tıklayabilirsiniz; fare tekerleği listeyi kaydırır.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` kaplamayı açar. `region`, kaplamayı ilgili modda açar. `window`, `monitor` ve `all` hemen çalışır: `image` görüntü yakalar, `video toggle` kaydı başlatır veya duraklatır, `text` metni okur. `video stop` kaydı kaydeder. `video status` tek bir durum satırı yazdırır, `video status --taskbar --follow` ise görev çubuğu için durumu akıtır. `history`, `--gui` veya `--tui` verilmedikçe geçmişi Görünüm'de seçilen arayüzde açar.

`--delay` değerleri `0`, `3`, `5` veya `10` saniyedir. `argvus capture --help` kullanım bilgisini yazdırır. Tuşlar, tercihler ve dosyalar [ARGVUS Capture](/docs/components/argvus-capture/) sayfasında anlatılır.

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

Tek bir yakalama için model kodunu `--lang` ile verin. Kayıtlı tercih değişmez.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`--active-window` veya `--region` olmadan çalışan `argvus ocr`, alanı ARGVUS Capture'dan ister. Alan, ARGVUS Capture'da Metin modunda seçilir. `slurp` kullanılmaz.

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

## Dikte · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Konuşma tanıma** · GTK / TUI. Döküm görüntüleyicisini Uygulama Arayüzleri bölümünden seçin. Kayıt göstergesi GTK kullanır.

- GTK · `Enter` Durdur · `Esc` Cancel
- GTK / TUI · `Enter` Kopyala · `Esc` Kapat
  > Dökümü kopyalamadınız. Pencereyi gerçekten kapatmak istiyor musunuz?

Mikrofon sessize alınmış. Dikteyi kullanmak için mikrofonun sesini açın.

### Yardımcı Araçlar · `argvus-assistive-tools`

- Ekran okuyucu (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Konuşma tanıma (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Orca çalışıyorsa ARGVUS arayüz dili değiştiğinde otomatik olarak yeniden başlar.
