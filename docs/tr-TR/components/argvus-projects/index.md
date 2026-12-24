---
title: Projeleri
description: Argvus projeleri aracılığıyla proje seçici ve proje yapılandırması.
---

`argvus projects` projelerinizi listeler ve açar. Bu, `argvus`'nun işlem içi bir komutudur.
paket ve `SUPER + O` seçiciyi açar.

## Komutlar

```text
argvus projects [--gui|--tui]      bir proje seçer (SUPER + O), seçilen arayüzde
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```

## Arayüz

`argvus projects`, listeyi Control Center → Görünüm görünümü → Uygulama Style → Uygulama arayüzleri → **ARGVUS Projects** altında seçilen arayüzde açar (varsayılan TUI). `--gui` ve `--tui`, tek bir çalıştırma için arayüz seçer. `argvus projects pick` de aynı tercihi izler.

TUI, 1060×700 boyutunda yüzen bir pencerede açılır. Yazmak listeyi süzer; ↑ ve ↓ seçer; Tab ve Shift+Tab liste ile düğmeler arasında geçer; ← ve → düğmeler arasında hareket eder; Enter odaktaki düğmeyi çalıştırır; Esc kapatır. Fare tıklaması ve tekerleği de çalışır. Ayrıntı paneli yolu, Git dalını ve kısayolu gösterir. Düğmeler **Aç** ve **Yolu kopyala**dır.

## Proje nedir

Proje, yapılandırmada (`/projects/paths`) listelenen bir dizin veya
`/projects/roots`'da listelenen bir kök. En fazla dokuz proje listeleniyor:
`SUPER + CTRL + N` kısayolları. Bir projeyi açmak Hyprland çalışma alanına odaklanır. İlk kez bir
proje açılır, ARGVUS bir terminal başlatır ve bunun içinde `/projects/editor`'da ayarlanan düzenleyici bulunur.

Yapılandırma `argvus config` aracılığıyla okunur ve yazılır, böylece Kontrol Merkezi ve
aynı listeye bakın.

## Proje çalışma alanları ve görev çubuğu

Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

Tüm monitörlerde açık projeleri görmek için Yardımcı Araçlar bölümünde AI Agents yanındaki Projeler klasörünün üzerine gelin. Çalışma alanına geçmek için projeye tıklayın.

Kurallı dizin yolu, kararlı bir çalışma alanı kimliğini belirler; liste sırasını değiştirmek çalışma alanını değil kısayolu değiştirir. Aynı dizin adına sahip projeler ayrı kalır ve aynı dizine olan sembolik bağlantılar tekilleştirilir. Terminal ve düzenleyici başlatmaları açıkça projenin çalışma alanını hedefler. Mevcut bir süreci/pencereyi yeniden kullanan düzenleyiciler, o uygulamanın kendi çalışma alanı davranışını koruyabilir.

Güncellemeden önce açılan çalışma alanları mevcut pencerelerini ve yerel adlarını korur. Güncellemeden sonra bir projenin açılması, onun yeni yoldan türetilmiş kimliğini kullanır; Uygun olduğunda eski proje pencerelerini kapatın. Eski bir ad dizini güvenilir bir şekilde tanımlamadığından hiçbir otomatik ilişkilendirme veya taşıma girişiminde bulunulmaz. Yinelenen dizin adlarıyla, belirsiz bir ad yerine seçiciyi, bir sayıyı veya tam kurallı yolu kullanın.

Bir projenin açılması, `$XDG_RUNTIME_DIR/argvus/project-workspaces.json`'yu yapılandırılmış proje listesinden ve çevirilerden atomik olarak yeniden oluşturur. Bu, yapılandırma değil, çalışma alanı etiketleri ve araç ipuçlarına ilişkin oturum meta verileridir; düzenlemeyin. Etiketlerini yenilemek için listeyi veya dili değiştirdikten sonra projeyi yeniden açın. Bu entegrasyon için hem `argvus` hem de `argvus-shell`'nun yanı sıra `argvus-shell` yapılandırmasını güncelleyin.

## Projeler

`argvus projects list --resolved` → `argvus launcher`

Ana başlatıcı Quickshell/QML ve yerel Rust arama motoruyla uygulama, pencere, ayar, eylem, proje, SSH sunucusu, dosya ve kısayol arar. Dizinleme başlangıçta kapalıdır; klasörleri açıkça seçin. Yalnızca adlar ve yollar dizinlenir, belge içerikleri okunmaz. Son dosyalar XDG kaydına bağlıdır. Gizli dosyalar varsayılan olarak dışlanır ve dizin sembolik bağlantıları izlenmez.

`Super + O` seçiciyi seçilen arayüzde açar (varsayılan TUI). **Ada veya yola göre ara**. `↑` / `↓` · `Enter` · `Esc`
