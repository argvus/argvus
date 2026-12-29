# ARGVUS Web Apps

Web Apps’i başlatıcıdan veya aşağıdaki komutlardan biriyle açın. Bir ad ve HTTP veya HTTPS adresi girip kaydedin. Kayıtlı uygulamaları arayabilir, açabilir, düzenleyebilir ve kaldırabilirsiniz.

Aşağıdaki komutla Denetim Merkezi’nde Web Apps için GTK veya TUI seçin.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

TUI’de pencerede bir arama alanı, Web App listesi ve ayrıntı paneli bulunur. Ayrıntı paneli ad, URL, tarayıcı, profil ve simge kaynağını gösterir; düğmeler Aç, Yeni, Düzenle ve Kaldır’dır. Tab ve Shift+Tab odağı liste ile düğmeler arasında taşır. Enter odaklanan düğmeyi çalıştırır. Listede Enter seçili Web App’i açar; hiç Web App yoksa yenisini oluşturur. Yukarı ve aşağı ok tuşları bir Web App seçer, fare tekerleği listeyi kaydırır. Formda Tab ile yukarı ve aşağı ok tuşları alanlar ile Kaydet ve İptal düğmeleri arasında gezinir. Enter bir metin alanını düzenler veya seçenekli alanda sonraki seçeneğe geçer. Sol ve sağ ok tuşları seçenekli bir alanı değiştirir. Listede Ctrl+N oluşturur, Ctrl+E düzenler, Ctrl+Delete kaldırır. Formda Ctrl+S kaydeder. Esc uygulamayı kapatır veya formdan çıkar. Fare ile satırlara, alanlara ve düğmelere tıklanabilir.

Otomatik seçim uyumlu varsayılan tarayıcıyı tercih eder, gerekirse kurulu başka bir tarayıcı kullanır. Simge siteden, dosyadan, görsel URL’sinden veya temadan alınabilir. Paylaşılan profil mevcut oturumu kullanır. Yalıtılmış profil çerezleri ve ayarları ayırır. Profil verilerini silmek için ayrıca onay gerekir.

[English reference](../../../en/components/argvus-web-apps/index.md)
