---
title: ARGVUS Capture
description: Ekran görüntüleri, ekran kaydı, metin ve QR kodu okuma, sabitlenmiş görüntüler ve yakalama geçmişi; klavye veya fareyle.
---

ARGVUS Capture ekranın görüntüsünü alır ve ekranı kaydeder. Ayrıca bir görüntüden metin ve QR kodlarını okur. Eski `hyprshot` betiğinin yerini alır. Bir bölge, bir pencere, bir monitör veya tüm monitörler için çalışır.

**Print** tuşuyla açın ya da şunu çalıştırın:

```sh
argvus capture                 # Görüntü modunda kaplamayı aç
argvus capture image window    # odaktaki pencereyi şimdi yakala
argvus capture video toggle    # odaktaki monitörün kaydını başlat veya duraklat
argvus capture text region     # bir bölge seç ve metnini oku
argvus capture history --gui   # geçmişi bir pencere olarak aç
```

Kaplama ekranı kaplar. Bir mod ve kapsam seçin, sonra **Enter** tuşuna basın ya da seçime çift tıklayın.

## Komutlar

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- Kapsam olmadan veya `region` ile `image`, kaplamayı açar. `window`, `monitor` veya `all` ile hemen yakalar.
- `--delay` şu değerleri kabul eder: `0`, `3`, `5` veya `10` saniye. Önce geri sayım gösterilir.
- `--cursor`, imleci görüntüye ekler.
- `--copy`, `--save` ve `--annotate`, yalnızca bu yakalama için eylemi seçer. Bunlar yoksa, hemen yapılan bir yakalama (`window`, `monitor` veya `all`) kaydedilir ve kopyalanır. Kaplamadaki bir bölge, Tercihler'de ayarlanan eylemi kullanır.
- Kapsam olmadan `video toggle`, odaktaki monitörü kaydeder. `video region`, kaplamayı Video modunda açar. `video window`, odaktaki pencereyi kaydeder. `all` kayıtlar için kullanılamaz.
- `video stop`, kaydı durdurur ve dosyayı kaydeder.
- `video status`, tek bir durum satırı yazdırır. `video status --taskbar --follow`, durum her değiştiğinde bir JSON satırı yazdırır. Görev çubuğu bu biçimi kullanır.
- `text`, seçilen alanın metnini okur. `--lang`, `por` gibi bir dil kodu alır. `--stdout`, metni göstermek yerine yazdırır.
- `history`, yakalamaları listeler. Arayüzü Görünüm'deki tercihi izler. Bkz. aşağıdaki Geçmiş bölümü.

`argvus capture --help` kullanım bilgisini yazdırır.

## Klavye kısayolları

Varsayılan kısayollar [Klavye kısayolları](/docs/argvus-hyprland/keyboard-shortcuts/) sayfasında listelenmiştir.

| Kısayol | Eylem |
| --- | --- |
| `Print` | ARGVUS Capture'ı aç |
| `SHIFT + Print` | Yakalama geçmişini aç (`argvus capture history`) |
| `SUPER + Print` | Odaktaki pencereyi yakala (tıklama gerekmez) |
| `SUPER + Shift + Print` | Odaktaki monitörü yakala |
| `SUPER + Ctrl + Print` | Metni oku (`argvus ocr`, bkz. Metin ve QR kodları bölümü) |
| `SUPER + G` | Ekran kaydını başlat, duraklat veya sürdür |
| `SUPER + Shift + G` | Kaydı durdur ve kaydet |

## Kaplamadaki tuşlar

Her tuş gösterilen modlarda çalışır. Bir modda listelenmeyen bir tuş orada bir şey yapmaz.

| Tuş | Eylem | Modlar |
| --- | --- | --- |
| `1` | Görüntü modu | Tümü |
| `2` | Video modu | Tümü |
| `3` | Metin modu | Tümü |
| `R` | Bölge | Tümü |
| `W` | Pencere | Tümü |
| `M` | Monitör | Tümü |
| `A` | Tüm monitörler | Görüntü |
| `D` | Gecikme: 0, 3, 5 ve 10 saniye arasında döner | Tümü |
| `K` | İmleci dahil et | Görüntü |
| `O` | Kayıtta sistem sesi | Video |
| `N` | Kayıtta mikrofon | Video |
| `L` | Metin için dil | Metin |
| `C` | Görüntüyü kopyala | Görüntü |
| `S` | Görüntüyü kaydet ve kopyala | Görüntü |
| `E` | Not ekle | Görüntü |
| `T` | Metni çıkar | Görüntü |
| `Q` | QR kodunu oku | Görüntü, Metin |
| `P` | Görüntüyü ekrana sabitle | Görüntü |
| `H` | Geçmişi aç | Tümü |
| `?` veya `F1` | Yardımı göster | Tümü |
| `Esc` | Geri dön | Tümü |
| `Enter` | Modun ana eylemini çalıştır | Tümü |
| Oklar | Nişangâhı, seçimi veya hedefi taşı | Tümü |
| `Ctrl` + Oklar | Bir piksel taşı | Tümü |
| `Shift` + Oklar | Seçimi yeniden boyutlandır | Tümü |
| `Space` | Önce ilk köşeyi, sonra ikinciyi belirle | Tümü |
| `Tab` | Sonraki pencere, monitör veya denetim | Tümü |

Harfler büyük veya küçük harfle çalışır. **Bölge seçildikten sonra** ayarı **Eylem tuşunu bekle** olarak ayarlıysa, bir bölge seçtikten sonra eylem tuşlarından birine basın (`C`, `S`, `E`, `T`, `Q` veya `P`). Metin modunda `Enter` metni okur. Video modunda `Enter` kaydı başlatır.

## Fare

Fare, klavyeyle aynı işi yapar.

- Bir pencereyi veya monitörü vurgulamak için imleci taşıyın.
- Bir bölge seçmek için sürükleyin. Seçimi taşımak için içinde sürükleyin, boyutunu değiştirmek için kenarlarından sürükleyin.
- Vurgulanan alanı onaylamak için çift tıklayın.
- Geri dönmek için sağ tıklayın.

## Görüntüler

- **Kopyala**, görüntüyü panoya koyar.
- **Kaydet ve kopyala**, bir PNG dosyası kaydeder ve kopyalar. Dosya kaydedilemezse görüntü panoda kalır ve bir ileti bunu söyler.
- **Not ekle**, görüntüyü kaydeder ve not düzenleyicide (`satty`) açar. Özgün dosya değişmez. Notlu kopya, adında `- annotated` ile birlikte yanına kaydedilir.
- **Metni çıkar** ve **QR kodunu oku** aşağıda anlatılmıştır.
- **Sabitle**, görüntüyü kaydeder ve diğer pencerelerin üstünde küçük bir pencerede gösterir. Bkz. Sabitleme bölümü.
- **Gecikme**, geri sayımla birlikte yakalamadan önce bekler. Geri sayım sırasında ARGVUS Capture yeniden başlatılırsa iptal olur. Geri sayıma tıklamak da iptal eder.

Kaydedilen her görüntüden sonra bir bildirim çıkar. Bildirimde **Aç**, **Klasörü aç** ve **Not ekle** seçenekleri bulunur.

## Kayıt

- `2` tuşuna basmak Video modunu açar. Bir bölge seçin ve **Enter** tuşuna basın. İnce bir kenarlık kaydedilen alanı gösterir.
- **SUPER + G**, odaktaki monitörü kaydeder. Duraklatmak için tekrar basın, sürdürmek için yine basın.
- **SUPER + Shift + G**, kaydı durdurur ve dosyayı kaydeder. **Aç** ve **Klasörü aç** seçenekli bir bildirim çıkar.
- Kayıtlar `gpu-screen-recorder` ile yazılır. Başlatan komut sona erse de çalışmaya devam ederler.
- Sistem sesi ve mikrofon tek bir ses parçasında birleştirilir. Kaplamada `O` ve `N` ile ya da Tercihler'de açıp kapatın.

**Bilinen sınır:** pencere kaydı, pencerenin bulunduğu yeri kaydeder. Pencere taşınırsa onu takip etmez.

Görev çubuğu göstergesi kayıt durumunu gösterir. İpucu, mikrofonun ne zaman kaydedildiğini de söyler.

## Metin ve QR kodları

- **Metin** için isteğe bağlı `argvus-assistive-tools` paketi ve en az bir Tesseract dili gerekir. Bunlar yoksa kaplama şunu gösterir: "Metni çıkarmak için argvus-assistive-tools ve bir Tesseract dili yükleyin".
- `--stdout` yoksa metni `argvus ocr` gösterir. `--stdout` varsa metin yazdırılır.
- Metin modunda `L` tuşuna basın ya da tek bir yakalama için `--lang` kullanın. Kaydedilmiş dil değişmez.
- **SUPER + Ctrl + Print**, `argvus ocr` komutunu çalıştırır. Bölge seçimi ARGVUS Capture'ı Metin modunda açar. Bu kısayol yalnızca yardımcı araçlar kuruluysa oluşturulur.
- **QR kodları:** `Q`, görüntüdeki kodları okur. Kodlar bir pencerede metin olarak gösterilir. Bir kod herhangi bir adres içerebileceği için hiçbir zaman açılmaz. Kod bulunamazsa bir bildirim bunu söyler.

## Sabitleme

Sabitlenmiş bir görüntü, kendi sınıfına sahip normal bir penceredir. Hyprland onu yüzer hale getirir ve sabitler, bu yüzden pencerelerin olağan kısayolları ona da çalışır.

Sabitlenmiş pencerede:

| Tuş | Eylem |
| --- | --- |
| Oklar | Görüntüyü taşı |
| `+` veya `-` | Büyüt veya küçült |
| `C` | Görüntüyü kopyala |
| `E` | Görüntüye not ekle |
| `Esc` veya `Q` | Sabitlenmiş pencereyi kapat |

## Geçmiş

`argvus capture history`, iki klasördeki görüntüleri ve kayıtları en yeniden eskiye listeler. Geçmişi doğrudan **SHIFT + Print** ile açabilirsiniz. Arayüzü Denetim Merkezi → Görünüm → Uygulama Stili → Uygulama arayüzleri → **ARGVUS Capture** bölümünden ayarlanır.

- **Grafik**, bir pencere açar.
- **Terminal** (varsayılan), bir terminal penceresi açar.

Geçmişte yalnızca iki yakalama klasörünün doğrudan içindeki görüntüler ve kayıtlar görünür. Alt klasörler ve diğer klasörler listelenmez. Ayarlarda bir klasörü değiştirirseniz eski dosyalar diskte kalır, ama listelenmez.

Tuşlar iki arayüzde de aynıdır:

| Tuş | Eylem | Şunun için çalışır |
| --- | --- | --- |
| `1` | Tümünü göster | Tümü |
| `2` | Yalnızca görüntüleri göster | Tümü |
| `3` | Yalnızca kayıtları göster | Tümü |
| `/` | Ada veya tarihe göre ara (yalnızca gün, `YYYY-AA-GG`) | Tümü |
| `N` | Yeni yakalama; geçmiş önce kapanır | Tümü |
| `Enter` | Dosyayı varsayılan uygulamada aç | Görüntüler ve kayıtlar |
| `F` | Klasörünü aç | Görüntüler ve kayıtlar |
| `C` | Görüntüyü kopyala | Yalnızca görüntüler |
| `E` | Görüntüye not ekle | Yalnızca görüntüler |
| `P` | Görüntüyü ekrana sabitle | Yalnızca görüntüler |
| `Delete` | Onaydan sonra dosyayı çöp kutusuna taşı | Görüntüler ve kayıtlar |
| `Esc` | Önce aramayı temizle; ikinci kez geçmişi kapat | Tümü |

- Arama, her kelimenin eşleşmesini ister. Bir ok tuşu sizi listeye geri döndürür ve arama korunur.
- `Enter`, bir görüntüyü görüntüler için varsayılan uygulamada, bir kaydı ise videolar için varsayılan uygulamada açar. Bu uygulamaları Denetim Merkezi → Varsayılan Uygulamalar bölümünden seçersiniz.
- Terminalde geçmiş, `Enter` veya `F` sonrasında açık kalır. Uygulama, onun önünde yüzen bir pencere olarak açılır. Grafik arayüz tüm pencerelerin üstündedir ve bir dosya açıldığında kapanır.
- Fareyle filtreler, arama ve tuş ipuçları tıklanabilir. Terminalde bir tıklama satırı seçer, seçili satıra tekrar tıklamak onu açar ve fare tekerleği seçimi hareket ettirir. Grafik arayüzde çift tıklama dosyayı açar.

`C`, `E` ve `P`, bir kayıt için bir şey yapmaz ve geçmiş bir ileti gösterir. **Delete**, iki arayüzde de onay ister. Pencerede **Esc** önce onayı iptal eder. Terminalde oklar, `Page Up`, `Page Down`, `Home` ve `End` listede gezinmeyi sağlar.

## Tercihler

Tercihler **Denetim Merkezi → Araçlar ve Tanılama → Capture** bölümündedir ya da `argvus control-center capture` komutunu çalıştırın. Sayfanın iki grubu vardır: **Görüntüler** ve **Kayıtlar**. Her değişiklik hemen kaydedilir. Yapılandırmada `/extensions/capture` altında saklanırlar.

| Sayfadaki etiket | Saklanan anahtar | Varsayılan | Seçenekler (saklanan değer) |
| --- | --- | --- | --- |
| Bölge seçildikten sonra | `region_action` | Not ekle | Not ekle (`annotate`), Kaydet ve kopyala (`save`), Kopyala (`copy`), Eylem tuşunu bekle (`ask`) |
| Görüntülere imleci ekle | `show_cursor` | Kapalı | Açık (`true`), Kapalı (`false`) |
| Gecikme | `delay` | Gecikme yok | Gecikme yok (`0`), 3, 5 veya 10 saniye (`3`, `5`, `10`) |
| Görüntü klasörü | `image_directory` | Resimler klasörü → `Screenshots` | Mutlak yol veya `~/...` |
| Kare hızı | `video_fps` | 60 | `30`, `60` |
| Dosya biçimi | `video_format` | MKV | `mkv`, `mp4` |
| Sistem sesini kaydet | `system_audio` | Açık | `true`, `false` |
| Mikrofonu kaydet | `microphone` | Sesi kapalı değilken | Sesi kapalı değilken (`auto`), Her zaman (`on`), Hiçbir zaman (`off`) |
| Kayıt klasörü | `video_directory` | Videolar klasörü → `Screen recordings` | Mutlak yol veya `~/...` |

- **Sesi kapalı değilken**, varsayılan bir giriş aygıtı varsa ve sesi kapalı değilse mikrofonu kaydeder. **Her zaman**, varsayılan bir giriş aygıtı varsa mikrofonu kaydeder. **Hiçbir zaman**, mikrofonu kaydetmez.
- Boş veya göreli bir klasör tercihi yok sayılır ve varsayılan klasör kullanılır.
- Geçersiz bir değer varsayılanına döner. Diğer tercihler geçerli kalır.
- Bir klasör tercihi yalnızca yeni dosyaların nereye gideceğini değiştirir. Mevcut dosyalar taşınmaz.

## Dosyalar ve klasörler

Klasör seçilmemişse dosyalar XDG kullanıcı klasörlerine gider:

| Tür | Klasör (İngilizce ad) | Dosya adı |
| --- | --- | --- |
| Görüntü | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Notlu görüntü | Aynı klasör | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Kayıt | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (veya `.mp4`) |

- Klasör adları çevirilerden gelir ve burada İngilizce gösterilir. Bir klasör yoksa oluşturulur.
- Bir dosya asla değiştirilmez. Kullanılmış bir ad numara alır, örneğin `Screenshot 2026-12-26_13-00-00 (2).png`.
- Dosya yalnızca tamamlandığında görünür.
- Kayıt durumu `$XDG_CACHE_HOME/argvus/hypr` (veya `~/.cache/argvus/hypr`) önbelleğinde tutulur. Görev çubuğu bunu okur. Bu dosyaları düzenlemeyin.

## hypr-screenshot ile uyumluluk

`argvus hypr-screenshot` hâlâ çalışır. `argvus capture` komutunu çağırır:

| Eski seçenek | Şimdi |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Kullanıcı yapılandırmanızdaki `hypr-screenshot.sh` kopyası yalnızca bu yolun yerine geçer. Varsayılan kısayollar ve görev çubuğu bu kopyayı kullanmaz. Doğrudan `argvus capture` komutunu çağırırlar.

## Paketler

ARGVUS Capture şu programları kullanır:

- `grim` görüntüleri alır.
- `satty` notları düzenler.
- `gpu-screen-recorder` ekranı kaydeder.
- `wl-clipboard` (`wl-copy`) panoyu doldurur.
- `xdg-user-dirs`, görüntü ve kayıt klasörlerini sağlar.
- `libnotify` (`notify-send`) bildirimleri gösterir.
- `libpulse` (`pactl`) mikrofonu denetler.

`argvus` paketi `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` ve `libpulse` paketlerine bağlıdır. `argvus-desktop` paketi `wl-clipboard` paketine bağlıdır. `argvus-assistive-tools` isteğe bağlıdır ve yalnızca metin okuma için gerekir.

## Sorun giderme

- **Kaplama açılmıyor veya layer shell hatası gösteriyor.** ARGVUS Capture, layer-shell desteği olan bir compositor gerektirir. Hyprland bunu sağlar.
- **Görüntü alınmıyor.** `grim` kurulu mu ve Hyprland çalışıyor mu kontrol edin.
- **Not ekle hiçbir şey yapmıyor.** `satty` kurulu mu kontrol edin.
- **Metin okuma argvus-assistive-tools kurmanızı söylüyor.** İsteğe bağlı paketi ve bir Tesseract dilini kurun. Sonra kurulu dilleri listelemek için `argvus ocr languages` çalıştırın.
- **Kayıt başlamıyor.** Kaydedici dosyasını 10 saniye içinde açmalıdır. Ekran işlemci tarafından çiziliyorsa (yazılım işleme, ör. `llvmpipe`), ARGVUS kaydın bir GPU gerektirdiğini gösterir. Bu, 3D hızlandırması olmayan bir sanal makinede yaygındır: sanal makinenin ayarlarında 3D hızlandırmayı açın. `gpu-screen-recorder` kurulu mu kontrol edin ve durumu görmek için `argvus capture video status` çalıştırın.
- **Kayıt kaydedilmediğini söylüyor.** Klasörün boş alanını kontrol edin. Uzun bir kaydı durdurmak iki dakikaya kadar sürebilir.
- **Mikrofon kaydedilmiyor.** Tercihler'de **Mikrofonu kaydet** ayarını kontrol edin. **Sesi kapalı değilken** seçiliyse varsayılan giriş aygıtı var olmalı ve sesi kapalı olmamalıdır. Görev çubuğu ipucunu kontrol edin.
- **Sabitlenmiş görüntü kapanmıyor.** Sabitlenmiş pencereye tıklayın ve **Esc** veya **Q** tuşuna basın.
- **Bir tercih uygulanmıyor.** Değer geçersiz olabilir. Geçersiz değer varsayılanına döner. Denetim Merkezi'nde tercihi yeniden ayarlayın.

## İlgili sayfalar

- [Klavye kısayolları](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Görev çubuğu](/docs/argvus-shell/taskbar/)
- [Komut satırı](/docs/reference/command-line/)
- [Denetim Merkezi](/docs/components/argvus-control-center/)
