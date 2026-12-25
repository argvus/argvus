---
title: Karşılayan
description: Selamlamayı başlatan oturum açma selamlayıcısı, argvus paketinde gönderilir.
---

`argvus-greeter`, greetd için giriş selamlayıcısıdır. Klavye öncelikli bir terminaldir
Kurulu Wayland oturumlarını keşfeden ön uç, hesapları kendileriyle birlikte gösterir.
avatarları seçer ve seçilen hesap için aktif ARGVUS temasını uygular.

Masaüstünün tek paketi olan `argvus` paketinin bir parçasıdır. Kaynağı yaşıyor
argvus deposundaki `crates/argvus-greeter`'da, kök Cargo'nun bir üyesi olarak
çalışma alanıdır ve  `argvus` `argvus`'nun geri kalanıyla birlikte oluşturulmuştur.

Karşılayan kişi kullanıcıların kimliğini doğrulamaz. greetd kimlik doğrulamayı şu şekilde yönetir:
PAM. Başlatıcı, karşılayıcıyı `argvus tui-terminal` ile açar, böylece karşılayıcı
ayrı bir terminal programına ihtiyacınız var.

Karşılayıcı yapılandırma dosyaları `/etc/argvus` altına yüklenir. Kullanım
Paketin sağladığı kurulum seçeneklerini görmek için `argvus greeter-setup --help`. `--enable` ve `--now`, `/etc/greetd/config.toml` dosyasını yeniden kurar, ancak mevcut `[initial_session]` bölümünü (**System Administration > Users & Groups > Users** içinde ayarlanan otomatik giriş) korur ve `Kept automatic login from the previous greetd config` yazdırır.
Oturum açma akışı için bkz. [Oturumlar](/docs/user-guide/sessions/).

Oturumlar `/usr/share/wayland-sessions` ve `/usr/share/xsessions` içinde bulunur. X11 oturumları yalnızca `startx` (`xorg-xinit` paketi) ve `Xorg` (`xorg-server` paketi) birlikte kuruluysa görünür ve `startx` ile başlatılır. Okunamayan oturum dizinleri ve girdileri atlanır ve günlüğe yazılır; böylece bozuk bir `.desktop` dosyası diğerlerini gizlemez. `XDG_CURRENT_DESKTOP` oturumun tüm `DesktopNames` değerlerini `:` ile birleştirilmiş olarak alır, `XDG_SESSION_DESKTOP` ise ilkini alır.

`greeter.toml` dosyasının `[session]` bölümündeki `default` değeri tam olarak bir oturum seçer: önce kimlik (`.desktop` dosya adı), sonra ad, sonra `DesktopNames` ile eşleştirilir. Örneğin `default = "hyprland"` ARGVUS yerine düz Hyprland'i seçer. `default` değeri `argvus` ise ve ARGVUS oturumu kurulu değilse başka bir Hyprland oturumu seçilir.

Geçersiz veya okunamayan bir `greeter.toml`, girişi engellemez: karşılayıcı varsayılan değerlerle çalışır ve durum satırında bir uyarı gösterir. Eksik çeviri kataloğları yerleşik İngilizce metinlere döner. Oturum açma ekranı beklenmedik şekilde kapanırsa yeniden açılır. Art arda beş hatadan sonra karşılayıcının dizgicisi sonlanır ve greetd karşılayıcıyı yeniden başlatır; en az 60 saniye çalışmış bir oturum açma ekranı sayımı sıfırlar.

Oturum açma aktarım soketi, her istemciye çekirdek eş kimlik bilgileriyle yetki verir. Yalnızca root, yardımcı sahip ve greetd tarafından kimliği doğrulanan hesap kontrol komutları gönderebilir. Soket kullanıcılar arası bağlantılara izin vermesine rağmen diğer yerel hesaplar reddedilir. Hazırlanan bir DRM çerçevesi master'ı edinen tanımlayıcıyla paylaşılır; yardımcı, ekranı devralmadan önce bu tanımlayıcıyı bekler. Döndürücü tüm etkin monitörlerde gösterilir.

Kimlik doğrulama alanına odaklanıldığında, yazdırılabilir karakterler (`j` ve `k` dahil) yanıta girer. Sekme ve Shift-Tab, odağı taşır; Geri tuşu son karakteri kaldırır. Bu, gizli ve gizli olmayan istemler için geçerlidir.

Esc yazılan metni siler. Hiçbir metin yazılmadıysa Esc, PAM hâlâ çalışırken bile devam eden oturum açma denemesini iptal eder ve odağı hesap listesine taşır. Oturum başladıktan sonra deneme artık iptal edilemez. Açık bir deneme varken başka bir hesap ya da başka bir oturum seçmek o denemeyi iptal eder; böylece parola daha önce seçilen hesaba asla gönderilmez.

Ctrl+U kimlik doğrulama alanını temizler; Ctrl, Alt ve Super ile yapılan diğer kombinasyonlar hiçbir karakter yazmaz. Kilitli hesap ve kilidin açılmasına kalan dakika gibi PAM iletileri, denemenin sonucuyla birlikte görünür kalır. Yaygın PAM hataları (kilitli veya süresi dolmuş hesap, süresi dolmuş parola, çok fazla deneme ve oturum açmaya izin verilmemesi) çevrilir.

Başlangıçta oturum açma ekranı, sistemde ayarlanmış klavyeyi kendi birleştiricisine uygular. Klavye ayarları önce `/etc/vconsole.conf` içindeki `XKB*` değerlerinden, sonra `/etc/X11/xorg.conf.d/00-keyboard.conf` dosyasından, en son ise `/etc/vconsole.conf` içindeki `KEYMAP` değerinden alınır; `KEYMAP` değeri `/usr/share/systemd/kbd-model-map` ile dönüştürülür. Bu yalnızca `/etc/argvus/hyprland-argvus-greeter.lua` hâlâ varyantsız `kb_layout = "us"` içeriyorsa yapılır. Orada başka bir düzen ya da bir varyant ayarlanmışsa korunur. Sistemde hiçbir şey yapılandırılmamışsa ya da uygulama başarısız olursa düzen olduğu gibi kalır ve oturum açma devam eder. Oturum açma klavyesini değiştirmek için, örneğin, `localectl set-x11-keymap br abnt2` komutunu çalıştırın; yeni klavye, oturum açma ekranı bir sonraki başlatılışta kullanılır.

Parola alanının sağ alt köşesinde bir klavye simgesi ve etkin düzenin adı gösterilir, örneğin `Portuguese (Brazil)`. Caps Lock açıkken «Caps Lock açık» uyarısı simgenin yanındaki düzen adının yerini alır. Bu gösterge yaklaşık yarım saniye içinde güncellenir. Birleştirici bir klavye bildirmezse hiçbir şey gösterilmez.

Hesap listesi, siz terminalde gezinirken veya terminali yeniden boyutlandırırken seçilen hesabı görünür tutmak için kaydırılır.