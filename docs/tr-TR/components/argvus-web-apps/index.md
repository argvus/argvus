# ARGVUS Web Apps

Web Apps’i başlatıcıdan veya aşağıdaki komutlardan biriyle açın. Bir ad ve HTTP veya HTTPS adresi girip kaydedin. Kayıtlı uygulamaları arayabilir, açabilir, düzenleyebilir ve kaldırabilirsiniz.

Aşağıdaki komutla Denetim Merkezi’nde Web Apps için GTK veya TUI seçin.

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

Otomatik seçim uyumlu varsayılan tarayıcıyı tercih eder, gerekirse kurulu başka bir tarayıcı kullanır. Simge siteden, dosyadan, görsel URL’sinden veya temadan alınabilir. Paylaşılan profil mevcut oturumu kullanır. Yalıtılmış profil çerezleri ve ayarları ayırır. Profil verilerini silmek için ayrıca onay gerekir.

[English reference](../../../en/components/argvus-web-apps/index.md)
