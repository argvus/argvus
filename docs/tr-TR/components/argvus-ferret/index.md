# ARGVUS Ferret

ARGVUS Ferret `argvus-ai` içinde kullanılabiliyorsa yapay zekâ ajanları menüsünde ilk sırada görünür.

ARGVUS Ferret, yerel dil modelleri için terminalde çalışan bir sohbet uygulamasıdır. GGUF modellerini llama.cpp ile, Ollama'ya kurulu modelleri Ollama ile çalıştırır. Çıkarım bilgisayarınızda kalır: Ferret çalışma ortamlarıyla yalnızca loopback arabirimi üzerinden konuşur ve Ollama bulut modellerini reddeder.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Commit edilmemiş değişiklikleri incele" --agent reviewer --permission read-only
```

`--workspace`, Ferret'i Plan ve Build'in okuyup değiştirebileceği bir proje diziniyle açar. Ferret terminal dışından, örneğin başlatıcıdan açılırsa bir terminal penceresinde açılır.

## Paketler

| Paket | Gerekli | Sağladığı |
|---|---|---|
| `argvus` | Evet | `argvus ferret` komutu. `llama-cpp`, `ollama` 0.40 veya üstü ve `bubblewrap` paketlerine bağımlıdır. |
| `argvus-ai` | Evet | Ferret'i etkinleştirir, başlatıcıya ve yapay zekâ menüsüne ekler. Bu paket yoksa `argvus ferret` durur ve nasıl kurulacağını gösterir. |
| `llama-cpp` | Evet | GGUF modellerini çalıştıran `llama-server` ve `llama-cli`. |
| `ggml` | Evet | llama.cpp'nin tensör kitaplığı ve CPU arka ucu. `llama-cpp` ile birlikte kurulur. |
| `ollama` | Evet | Ollama çalışma ortamı ve `ollama` komutu. |
| `bubblewrap` | Evet | Build'in çalıştırdığı komutlar için korumalı alan. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

GPU arka ucu yoksa iki çalışma ortamı da CPU'da çalışır. `argvus-ai` kaldırıldığında sohbetler ve modeller korunur.

## GPU hızlandırma

### Vulkan ile llama.cpp

Vulkan; AMD, Intel ve NVIDIA GPU'larla çalışır. llama.cpp'nin Vulkan arka ucunu, Vulkan yükleyicisini ve GPU'nuzun sürücüsünü kurun.

| Paket | Amaç |
|---|---|
| `ggml-vulkan` | llama.cpp'nin Vulkan arka ucu. `ggml` ve `vulkan-icd-loader` paketlerine bağımlıdır. |
| `vulkan-icd-loader` | Vulkan yükleyicisi. Kurulu Vulkan sürücülerini bulur. |
| `vulkan-radeon` | AMD GPU'lar için Vulkan sürücüsü. |
| `vulkan-intel` | Intel GPU'lar için Vulkan sürücüsü. |
| `nvidia-utils` | Tescilli sürücüyü kullanan NVIDIA GPU'lar için Vulkan sürücüsü. |
| `vulkan-nouveau` | Açık kaynak Nouveau sürücüsünü kullanan NVIDIA GPU'lar için Vulkan sürücüsü. |
| `vulkan-tools` | İsteğe bağlı. Sürücüyü denetlemek için `vulkaninfo` sağlar. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

GPU'nun göründüğünü denetleyin:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

Ferret'te `/devices` aynı listeyi, llama.cpp ve Ollama sürümlerini ve sistem belleğini gösterir. Aygıtı ve ona yerleştirilecek model katmanı sayısını seçin:

```text
/set --device=Vulkan0 -ngl=all
```

Model video belleğine sığmıyorsa `-ngl=20` gibi daha az katman kullanın. Kalan katmanlar CPU'da çalışır. `--device=none` yalnızca CPU'yu kullanır. Aygıt belirtilmezse llama.cpp kendisi seçer; bu durumda `llama-server` başlamazsa Ferret `--device=none` veya belirli bir aygıt önerir.

`ggml` başka isteğe bağlı arka uçlar da listeler: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (CPU'da BLAS) ve `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan`, Ollama'ya Vulkan hızlandırma ekler. `ollama` ve `vulkan-icd-loader` paketlerine bağımlıdır ve yukarıdaki sürücüleri kullanır. Arch Linux ayrıca NVIDIA CUDA için `ollama-cuda` ve AMD ROCm için `ollama-rocm` sunar.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret, `127.0.0.1:11434` adresindeki Ollama hizmetini kullanır. Hizmet çalışmıyorsa Ferret, bulut modelleri kapalı ve aynı anda tek model yüklü olacak şekilde `ollama serve` başlatır ve kapanırken onu durdurur. Ollama'nın sürekli çalışması için hizmeti `sudo systemctl enable --now ollama` ile etkinleştirin. GPU'ya kaç katman gideceğine Ollama karar verir; `/set -ngl=N`, Ollama modelleri için `num_gpu` değerini belirler.

### Örnek: GTX 750 Ti

GTX 750 Ti (2 GiB) ve Qwen2.5 3B Q4_K_M ile `Vulkan0`, 3 GPU katmanı, 4 iş parçacığı, 2048 bağlam ve 0,7 sıcaklık kullanın:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Aynı değerler llama.cpp'de `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7` şeklindedir. Aynı değerlerle Ferret'in bildirdiği hız `llama-cli` ile aynıdır.

## Model edinme

llama.cpp ile Hugging Face'ten bir GGUF modeli indirin. `-hf` seçeneği ilk kullanımda depoyu ve nicemlemeyi llama.cpp önbelleğine indirir:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Bir Ollama modeli indirin:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` veya `Alt+M` model seçiciyi açar. Listede şunlar bulunur:

- model dizinindeki GGUF dosyaları; varsayılan dizin `$XDG_DATA_HOME/argvus/ferret/models/` (`/storage` ile değiştirilir);
- `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` ve `$HF_HUB_CACHE` veya `$HF_HOME/hub` içindeki GGUF dosyaları;
- `/import` ile eklenen GGUF dosyaları;
- çalışan bir Ollama'nın modelleri.

Parçalı bir GGUF modeli, tüm parçaları mevcutsa ilk parçasıyla bir kez görünür. Nokta, geçerli modeli işaretler. İkinci sütun GGUF açıklamasını veya Ollama ayrıntılarını gösterir. Yazarak süzün; Enter seçer, Esc kapatır. Bir GGUF'nin mutlak yolunu veya bir Ollama model adını da yazabilirsiniz. Ferret yalnızca yerel Ollama modellerini kullanır: `:cloud` veya `-cloud` ile biten adlar reddedilir.

## Kipler

| Kip | Davranış |
|---|---|
| Chat | Varsayılan. `llama-cli` ve `ollama run` gibi yalnızca mesajlarınızı ve belirlediğiniz değerleri gönderir; araç veya Ferret talimatı eklemez. |
| Plan | Proje dosyalarını listeler, arar, okur ve Markdown biçiminde bir planla yanıt verir. `!` komutları engellenir. |
| Build | İzin düzeyine göre dosya oluşturur, değiştirir ve komut çalıştırır. |

Alt bilgi geçerli kipi gösterir. Shift+Tab kipler arasında geçiş yapar; `/chat`, `/plan` ve `/build` doğrudan birini seçer. Her sohbet kendi kipini saklar; eski sohbetler Chat ile açılır. Bir plandan sonra F6 onu Build'de uygular, F7 planlamaya devam eder. Plan ve Build'de bir ajan yanıt verir; Ajanlar bölümüne bakın.

Bir oturumda bir modelle ilk Plan veya Build turunda Ferret model boyutunu denetler: GGUF üst verisindeki parametre sayısı (`general.parameter_count` veya `general.size_label`), Ollama'nın bildirdiği parametre boyutu veya `3B` gibi model adındaki bir boyut. Parametre sayısı 7 milyardan az olan bir model, oturumda model başına bir kez, Plan ve Build'in dosya araçlarıyla başarısız olabileceğini ve Chat modunun (Shift+Tab veya `/chat`) onun için en uygun olduğunu belirten bir uyarı gösterir. Plan ve Build kullanılabilir kalır. Başsız (headless) modda uyarı, diğer uyarılar gibi standart hataya yazılır.

### Araçlar

Model proje üzerinde bu araçlarla çalışır. Plan ilk dördüne ve `delegate` aracına sahiptir.

| Araç | Ne yapar |
|---|---|
| `read` | Bir metin dosyasını numaralı satırlar hâlinde, her seferinde 400 satır okur; model sonraki satırları `offset` ve `limit` ile ister. |
| `grep` | Projede, bir dizinde veya bir dosyada düzenli ifade arar ve en fazla 200 eşleşmeyi `yol:satır: metin` olarak döndürür. |
| `glob` | `src/**/*.rs` gibi bir yol kalıbıyla dosya bulur. |
| `list` | Bir dizini en fazla üç düzeyli ağaç olarak gösterir. |
| `edit` | Bir dosyada tam metni değiştirir. Modelin dosyayı önceden okuması gerekmez. Model tüm geçişlerin değiştirilmesini istemedikçe metin bir kez geçmelidir. Modelin okumasından sonra değişmiş dosya reddedilir. Model boş bir `old_string` gönderdiğinde boş dosya doldurulur. |
| `write` | Bir dosyayı eksik dizinleriyle birlikte oluşturur veya modelin okuduğu ya da yazdığı bir dosyayı tümüyle değiştirir. Var olan boş dosya doğrudan yazılır. Modelin okumadığı var olan bir dosya reddedilir: 2 KiB'a kadarsa içeriği modele geri verilir ve çağrının tekrarı dosyayı değiştirir; daha uzun dosyanın önce okunması gerekir. |
| `delete` | Bir dosyayı siler. |
| `shell` | İzinler bölümünde anlatıldığı gibi bir komut çalıştırır. |
| `delegate` | Ajanlar bölümünde anlatıldığı gibi bir görevi başka bir ajana verir. |

Aynı konuşmanın önceki turlarında Ferret'in `write` veya `edit` ile oluşturduğu ya da değiştirdiği dosyalar, diskteki içerikleri değişmediği sürece okunmuş sayılır; model bu dosyaları yeniden okumadan değiştirebilir. Modelin okumadığı bir dosyada yapılan `edit`, dosyanın tamamını okunmuş saydırmaz.

`grep` ve `glob`, `.gitignore` ve `.ignore` ile dışlanan dosyaları ve ikili dosyaları atlar. Hiçbir araç sembolik bağlantıları izlemez veya `.git` içine girmez; `list`, `grep` ve `glob` ayrıca `target` ve `node_modules` dizinlerini atlar. Model her sonucun en fazla 16 KiB'ını alır.

### ARGVUS ve MCP araçları

`/usr/bin/argvus` kuruluysa modelin şu araçları da olur:

| Araç | Ne yapar | Plan |
|---|---|---|
| `argvus__theme_list` | Kurulu masaüstü temalarını listeler (`argvus theme list`). | Evet |
| `argvus__theme_check` | Projedeki bir tema dizinini denetler (`argvus theme check`). | Evet |
| `argvus__diagnostics` | Paket dosyalarını, başarısız hizmetleri, oturumu ve Hyprland yapılandırma hatalarını denetler (`argvus update verify`). | Evet |
| `argvus__theme_apply` | Kurulu bir temayı uygular (`argvus theme apply`). | Hayır |

MCP sunucularının araçları `mcp__SUNUCU__ARAÇ` olarak adlandırılır. Sunucular yalnızca ARGVUS ayarlarınızda, `~/.config/argvus/config/extensions.json` içindeki `ferret.mcp` altında yapılandırılır; bir proje sunucu ekleyemez:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret etkin sunucuları ilk Plan veya Build turunda başlatır ve onlarla standart giriş ve çıkış üzerinden konuşur. Sunucu adı harf, rakam ve `-` içerebilir. Yapılandırma değişince sunucular yeniden başlar; başlamayan bir sunucu bir uyarıda bildirilir ve dışarıda bırakılır. Sunucunun salt okunur olarak işaretlediği araçlar onay almadan, Plan'da da çalışır. Diğer MCP araçları ve `argvus__theme_apply` korumalı alanın dışında çalışır: yalnızca Build'de kullanılabilir ve izin Tam erişim değilse onay ister.

Bir proje ajanının `tools` alanında `__` ile biten bir ad, örneğin `mcp__files__` veya `argvus__`, onunla başlayan tüm araçlara izin verir.

### Proje kancaları

`AGENTS.md` içeren bir projede `.agents/hooks.json`, araç çağrılarının çevresinde çalışan komutları listeler:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- `post_edit` komutları, `edit`, `write` veya `delete` bir proje dosyasını değiştirdikten sonra çalışır; `{path}` dosyadır. Model her kancanın geçip geçmediğini ve başarısız bir kancanın çıktısını okur.
- `pre_shell` komutları her `shell` çağrısından önce çalışır; `{command}` komuttur. Başarısız bir kanca çağrıyı engeller ve model onun çıktısını okur.

Değerler kabuk için tırnak içine alınır. Kancalar `shell` çağrıları gibi çalışır: korumalı alanda, aynı izin ve onaylarla; onaylarında `hook` görünür. Geçersiz bir dosya bir uyarıyla yok sayılır.

## Ajanlar

Ajan, kendi araçları ve sınırları olan bir talimat kümesidir. Varsayılan olarak Plan'da `planner`, Build'de `coder` yanıt verir ve F6 bir planı her zaman `coder` ile uygular. Chat ajan kullanmaz.

| Ajan | Kip | Araçlar | Amaç |
|---|---|---|---|
| `planner` | Plan | tümü | Her adımın değiştirdiği dosyalarla birlikte adım adım bir uygulama planı yazar. |
| `coder` | Build | tümü | Değişiklikleri uygular ve projenin testleriyle doğrular. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Kodda bir şeyin nerede ve nasıl yapıldığını `yol:satır` belirterek yanıtlar. |
| `reviewer` | Build, Salt okunur | `read`, `grep`, `glob`, `list`, `shell` | Commit edilmemiş Git değişikliklerini hatalar, güvenlik riskleri ve `AGENTS.md` ihlalleri açısından inceler. |
| `packager` | Build | tümü | Arch Linux paketlemesini sürdürür: `PKGBUILD`, `.SRCINFO`, `makepkg` ve `namcap`. |
| `committer` | Build, Salt okunur | `read`, `grep`, `glob`, `list`, `shell` | Hazırlanmış değişiklikler için commit etmeden bir Conventional Commit mesajı yazar. |

F6 ve F7 için yalnızca `planner` bir planla yanıt verir. `reviewer` ve `committer`, `shell_allow` içinde olmayan her Git komutundan önce onay ister; örneğin `git diff` ve `git status`.

- `/agent AD` ajanın sonraki Plan ve Build turlarını yanıtlamasını sağlar ve onun kipini seçer. Sohbet ajanı saklar, alt bilgi onu kipin yanında gösterir. Adsız `/agent`, `planner` ve `coder`'a döner.
- `/agents` ajanları kaynağı ve açıklamasıyla listeler, geçerli olanı işaretler ve kullanılamayan proje dosyalarını gösterir.
- `#AD görev` bir ajana tek mesaj gönderir. Model yalnızca görevi alır; tur ajanın kipini ya da sohbetin kipini (Chat'te Plan) kullanır. İstemin başındaki `#` ajanları önerir. AD bir ajan değilse mesaj yazıldığı gibi gönderilir.

### Proje ajanları

`AGENTS.md` bulunan bir projede `.agents/agents/AD.md` dosyası bir ajan ekler veya aynı adlı yerleşik ajanın yerini alır. Ferret onu yalnızca proje içinde, sembolik bağlantıları izlemeden, en fazla 32 KiB okur.

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| Alan | Değerler |
|---|---|
| `name` | Zorunlu. `.md` olmadan dosya adı: harfler, rakamlar, `-` ve `_`, en fazla 64 karakter. |
| `description` | Zorunlu. Tek satır; model kime görev vereceğini seçerken onu okur. |
| `tools` | `delegate` dahil araç adları; `[a, b]`, `- ` ile başlayan satırlar veya virgülle ayrılmış. Yoksa kipin tüm araçları. |
| `mode` | `plan` veya `build`. |
| `permission` | `ask`, `auto`, `full` veya `read_only`. |
| `model` | Bir Ollama model adı veya bir GGUF dosyasının mutlak yolu. Yoksa sohbetin modeli. |
| `max_steps` | 1 ile 1024 arası. |
| `temperature` | 0 ile 5 arası. |

Frontmatter'dan sonraki metin ajanın talimatlarıdır ve boş olamaz. Diğer alanlar yok sayılır. Bir ajan oturumun izin verdiğinden fazlasını asla almaz: `plan` ajanı dosya değiştirmez, Plan turu salt okunur kalır ve `permission` yalnızca `/permissions` düzeyini daha katı yapabilir. Bir ajan başka bir model kullandığında Ferret bir uyarı gösterir ve o modeli ajanın turu için yükler.

### Görev verme

`delegate` ile bir ajan, kendi içinde tamamlanmış bir görevi başka bir ajana verir. Görevlendirilen ajan sohbet olmadan başlar: yalnızca kendi talimatlarını ve görevi alır. Çağıran turun ve kendi dosyasının sınırları içinde çalışır ve yeniden görev veremez. Adımları çağrının altında görünür; Ctrl+T genişletmedikçe son üçü gösterilir. Onay istekleri onun adıyla başlar. Çağıran taraf son yanıtı, en fazla 2 KiB, ve `edit`, `write` ve `delete` ile değişen dosyaları alır; komutların değiştirdiği dosyalar listelenmez.

## Klavye

| Tuş | İşlem |
|---|---|
| Enter | Gönder |
| Shift+Enter, Alt+Enter, Ctrl+J | Yeni satır |
| ↑ / ↓ | Tüm sohbetlerden gönderdiğiniz istemler; en yeniden sonra ↓ taslağınızı geri getirir |
| Home / Ctrl+A, End / Ctrl+E | Satır başı veya sonu |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | Model seçici |
| Alt+S | Çıkarım ayarları |
| ← | Konu merkezi: Tab ile duruma göre filtre, g ile projeye göre gruplama. Açma, oluşturma veya silme, çalışan yanıt bitene kadar bekler |
| F2 | Uyarılar: k sakla · Esc kaldır · Ctrl+O kopyala |
| F3 | Metin ara |
| Ctrl+T | Komut, araç çıktısını ve düşünceyi genişlet |
| PgUp / PgDn | Sohbeti kaydır |
| Ctrl+O | Son yanıtı Markdown olarak kopyala |
| y / n / a / s | Araç onayında: izin ver, isteğe bağlı bir gerekçeyle reddet, bu araca her zaman izin ver, turu durdur |
| F6 / F7 | Planı veya dosya işlemini onayla / reddet |
| Esc | Yanıtı veya komutu durdur |
| Ctrl+C / Ctrl+C Ctrl+C | Girdiyi temizle / çık |
| Ctrl+D × 2 | Sohbeti sil |
| ? | Klavye kısayolları |

Metin otomatik olarak alt satıra kayar ve giriş alanı altı satıra kadar genişler. Komutları süzmek için `/` yazın, tamamlamak için Tab tuşuna basın. Sohbet, sözdizimi renklendirmeli biçimli Markdown gösterir; kod bloğu sınırları ve başlık işaretleri görünür kalır. Ctrl+O, kod bloğu sınırları ve dil etiketleriyle özgün Markdown'u kopyalar.

## Komutlar

| Komut | İşlem |
|---|---|
| `/chat`, `/plan`, `/build` | Kipi seçer. |
| `/agent [AD]`, `/agents` | Ajanlar bölümünde anlatıldığı gibi ajan seçer veya listeler. |
| `/new`, `/clear` | Chat'te yeni bir sohbet başlatır. |
| `/sessions`, `/resume` | Konu merkezini açar: Tab/Shift+Tab filtre · g grupla · ↑/↓ · Enter · Esc · n yeni · Ctrl+D ×2 sil. |
| `/rename BAŞLIK` | Sohbeti yeniden adlandırır. |
| `/delete confirm` | Sohbeti siler. |
| `/export DOSYA` | Sohbeti çalışma dizinine Markdown olarak kaydeder. Dosya önceden var olmamalıdır. |
| `/retry`, `/regen` | Son yanıtı yeniden üretir. |
| `/edit METİN` | Son mesajınızı değiştirir ve yeniden üretir. |
| `/system METİN` | Sohbetin sistem mesajını belirler. |
| `/compact` | Eski turları geçerli modelle özetler; Hız ve bağlam bölümünde anlatılır. |
| `/undo` | Son Build turunun değiştirdiği dosyaları geri yükler ve turu kaldırır; Checkpoints bölümünde anlatılır. |
| `/bench` | Geçerli modelin hızını ölçer; Benchmark bölümünde anlatılır. |
| `/model`, `/gguf` | Model seçiciyi ve akıl yürütme düzeyi panelini açar; `/gguf` yalnızca GGUF dosyalarını listeler. |
| `/default MODEL` | Varsayılan modeli kaydeder. |
| `/import YOL` | Mutlak yoluyla bir GGUF dosyasını seçiciye ekler. |
| `/forget YOL` | İçe aktarılan bir GGUF'yi seçiciden kaldırır. Dosya korunur. |
| `/inspect YOL` | Bir GGUF dosyasının üst verilerini gösterir. |
| `/storage DİZİN` | Model dizinini değiştirir (mutlak yol). |
| `/devices` | Çalışma ortamı sürümlerini, llama.cpp aygıtlarını ve belleği gösterir. |
| `/set`, `/settings` | Çıkarım ayarları; aşağıda açıklanmıştır. |
| `/permissions` | Build'in izin düzeyini seçer. |
| `/cd [DİZİN]` | Çalışma dizinini gösterir veya değiştirir. |
| `/workspace DİZİN` | Bir proje dizinini yeni bir sohbette açar. |
| `/read YOL` | Bir proje dosyasını 32 KiB'ye kadar gösterir. |

Diğer girdiler:

- `!komut`, çalışma dizininde bir kabuk komutu çalıştırır; örneğin `!pwd`. Çıktı (en çok 32 KiB) komutun altında daraltılmış olarak gösterilir, sohbete kaydedilir ve sonraki mesajla gönderilir. Esc ile durdurulur. Plan'da kullanılamaz.
- `@path/to/file`, bir proje dosyasını mesaja ekler.
- `#explorer görev` mesajı bir ajana gönderir.
- `$example`, `.agents/skills/example/SKILL.md` becerisini kullanır. Öneriler `AGENTS.md` ve projenin beceri dizininden gelir.

Her açılış yeni bir sohbet başlatır. Başka bir dizindeki sohbete dönerken Enter o dizine geçer, Esc iptal eder.

### Checkpoints

Ferret her Build turundan önce proje dosyalarını kaydeder ve turdan sonra yeniden kaydeder. `/undo`, hâlâ kontrol noktası olan en son turun değiştirdiği dosyaları geri yükler ve o turu ve sonraki mesajları sohbetten kaldırır. `/undo` tekrarlanınca bir tur daha geri gider. Turdan sonra, örneğin düzenleyicinizde değişen bir dosya korunur ve listelenir. Ferret her sohbetin son 20 kontrol noktasını saklar.

Bir Git deposunda kontrol noktaları, ayrı bir indeksle oluşturulan `refs/ferret/` altındaki commit'lerdir: indeksiniz, dallarınız ve stash'iniz değişmez. Diğer dizinlerde Ferret, `.git`, `target` ve `node_modules` dizinlerini atlayarak en fazla 2000 dosyayı ve 64 MiB'ı `$XDG_STATE_HOME/argvus/ferret/checkpoints/` içine kopyalar. Proje dışında komutların değiştirdiği dosyalar geri yüklenmez.

### Benchmark

`/bench`, geçerli modele aynı istemi gönderir, sıcaklık 0 ve tohum 1 ile 128 belirteç üretir ve istem ile üretim hızını gösterir. Her çalıştırma modelin başlatma ayarlarıyla kaydedilir; sonuç, aynı modelin son beş çalıştırmasını hız değişimiyle gösterir, böylece `/set` değerlerini karşılaştırabilirsiniz.

## Arayüzsüz kip

`-p GÖREV`, betikler ve Makefile'lar için arayüz olmadan tek bir tur çalıştırır:

```bash
argvus ferret -p "Commit edilmemiş değişiklikleri incele" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Seçenek | Değerler |
|---|---|
| `-p`, `--prompt` | Görev. `-` görevi standart girişten okur. |
| `--agent` | Bir ajan adı. |
| `--mode` | `chat`, `plan` veya `build`. Varsayılan: `build`. |
| `--permission` | `ask`, `auto`, `full` veya `read-only`. Varsayılan: `ask`. |
| `--model` | Bir Ollama modeli veya mutlak bir GGUF yolu. Varsayılan: kayıtlı varsayılan model. |
| `--workspace` | Proje dizini. Varsayılan: geçerli dizin. |

Yanıt standart çıkışa gider; araç çağrıları, görev verilen ajanların adımları ve uyarılar standart hataya gider. Bir çağrıyı onaylayacak kimse yoktur; bu yüzden onay isteyecek çağrılar reddedilir ve modele nedeni söylenir; görevin ihtiyacını `--permission` ile seçin. Sohbet kaydedilmez. Çıkış kodu, tur bir yanıtla biterse 0, durursa veya başarısız olursa 1, geçersiz seçeneklerde veya model yoksa 2'dir.

## Çıkarım ayarları

Belirlemediğiniz değerler, `llama-cli` ve `ollama run` gibi modelin ve çalışma ortamının varsayılanlarını kullanır ve gönderilmez. Ferret yalnızca bağlamı belirler: başka bir değer seçmezseniz Chat'te 4096, Plan ve Build'de 8192 belirteç.

### /set komutu

```text
/set --temp=0.7 -c=4096            değerleri llama.cpp bayraklarıyla belirle
/set temperature=0.7 context=4096  veya ayar adlarıyla
/set reset --temp                  bir değeri temizle
/set reset all                     tüm genel değerleri temizle
/set                               ayarlar ekranını aç
```

Her değer `=` gerektirir ve bir satırda birden çok değer belirlenebilir. `/set` genel değerleri değiştirir ve ardından eşdeğer komutu gösterir. Bir Ollama modelinde `-c`, `-t`, `-ngl` ve `-b` sırasıyla `num_ctx`, `num_thread`, `num_gpu` ve `num_batch` değerlerini belirler. `extra_args` satırın geri kalanını alır; örneğin `/set extra_args=--no-warmup --mlock`.

Konuma dayalı `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` biçimi hâlâ çalışır ancak kullanımdan kaldırılmıştır.

### Ayarlar ekranı

`Alt+S`, `/settings` veya bağımsız değişkensiz `/set` ayarlar ekranını açar. Her satır değeri, bayrağını ve kaynağını gösterir: model varsayılanı, Ferret varsayılanı, genel veya bu model. Geçerli çalışma ortamının kullanmadığı satırlar soluk görünür. Ekranın altında eşdeğer komut yer alır.

| Tuş | İşlem |
|---|---|
| ↑ / ↓, PgUp / PgDn, Home / End | Gezin |
| Enter | Değeri düzenle; Enter uygular, Esc iptal eder, boş değer temizler |
| ← / → | İzin verilen değerler veya algılanan aygıtlar arasından seç |
| Del, Backspace | Değeri temizle |
| Tab | Genel değerlerle geçerli modelin değerleri arasında geçiş yap |
| Ctrl+S | Kaydet |
| Ctrl+O | Eşdeğer `llama-server` komutunu veya Ollama seçeneklerini kopyala |
| Esc | Kapat; kaydedilmemiş değişiklik varsa Enter bunları atar, başka bir tuş düzenlemeye devam eder |

Model değerleri, genel değerlerin yerine yalnızca o model için geçer. GGUF modelleri yollarıyla, Ollama modelleri adlarıyla tanınır.

### Başlatma ayarları (llama.cpp)

Bunlar `llama-server` seçenekleridir. Bir değişiklik, sonraki mesajda `llama-server` uygulamasını yeniden başlatır.

| Ayar | Bayraklar | Değerler | Anlamı |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` veya virgülle ayrılmış adlar, örneğin `Vulkan0` | Çıkarımda kullanılan aygıtlar. `none` yalnızca CPU'yu kullanır. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | sayı, `auto`, `all` | GPU'ya yerleştirilen model katmanları. |
| `threads` | `-t`, `--threads` | 1 veya daha fazla | Üretim için CPU iş parçacıkları. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 veya daha fazla | İstemi okumak için CPU iş parçacıkları. |
| `context` | `-c`, `--ctx-size` | 256 ile 4194304 arası | Belirteç cinsinden bağlam boyutu. Varsayılan: Chat'te 4096, Plan ve Build'de 8192. |
| `batch` | `-b`, `--batch-size` | 1 veya daha fazla | İstem okunurken mantıksal toplu iş boyutu. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 veya daha fazla | Fiziksel toplu iş boyutu. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | K önbelleğinin veri türü. Nicemlenmiş türler daha az bellek kullanır. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | `cache_type_k` ile aynı | V önbelleğinin veri türü. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Model dosyasının belleğe nasıl yükleneceği. |
| `extra_args` | — | `llama-server` bağımsız değişkenleri | Diğer `llama-server` seçenekleri. |

### Örnekleme ayarları (llama.cpp ve Ollama)

Bu değerler her istekle gider ve yeniden başlatma olmadan sonraki mesajdan itibaren geçerlidir.

| Ayar | Bayraklar | Değerler | Anlamı |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 ile 5 arası | Yanıtın rastgeleliği. Düşük değerler daha öngörülebilirdir. |
| `top_k` | `--top-k` | 0 ile 100000 arası | Yalnızca en olası k belirteç arasından seçer. 0 kapatır. |
| `top_p` | `--top-p` | 0 ile 1 arası | Bu toplam olasılığa kadar en olası belirteçler arasından seçer. |
| `min_p` | `--min-p` | 0 ile 1 arası | En olası belirtecin bu oranından daha az olası belirteçleri atar. |
| `typical_p` | `--typical`, `--typical-p` | 0 ile 1 arası | Yerel tipik örnekleme. 1 kapatır. |
| `repeat_penalty` | `--repeat-penalty` | 0 ile 5 arası | Tekrarlanan belirteçler için ceza. 1 kapatır. |
| `repeat_last_n` | `--repeat-last-n` | -1 veya daha fazla | Tekrar için denetlenen son belirteçler. -1 tüm bağlamı kullanır. |
| `presence_penalty` | `--presence-penalty` | -2 ile 2 arası | Daha önce görünen belirteçler için ceza. |
| `frequency_penalty` | `--frequency-penalty` | -2 ile 2 arası | Bir belirtecin görünme sıklığıyla artan ceza. |
| `seed` | `-s`, `--seed` | 0 ile 4294967295 arası | Rastgele tohum. Aynı tohum ve aynı değerler aynı yanıtı verir. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 veya daha fazla, bağlamdan küçük | Yanıtın en büyük uzunluğu. Ollama'ya `num_predict` olarak gönderilir. |

### Ollama ayarları

| Ayar | Bayraklar | Değerler | Anlamı |
|---|---|---|---|
| `num_ctx` | Ollama modelinde `-c` | 256 ile 4194304 arası | Bağlam boyutu. Varsayılan: Chat'te 4096, Plan ve Build'de 8192. |
| `num_gpu` | Ollama modelinde `-ngl` | -1 veya daha fazla | GPU'ya yerleştirilen katmanlar. |
| `num_thread` | Ollama modelinde `-t` | 1 veya daha fazla | CPU iş parçacıkları. |
| `num_batch` | Ollama modelinde `-b` | 1 veya daha fazla | İstem okunurken toplu iş boyutu. |
| `keep_alive` | — | `5m`, `1h`, `0` veya `-1` gibi bir süre | Ollama'nın modeli ne kadar süre yüklü tutacağı. `-1` sürekli yüklü tutar. |

### Ajan ayarları (Plan ve Build)

| Ayar | Bayraklar | Değerler | Anlamı |
|---|---|---|---|
| `max_steps` | — | 1 ile 1024 arası | Bir Plan veya Build turunun atabileceği model adımı sayısı. Varsayılan: 16. |

Model aynı araç çağrısını aynı bağımsız değişkenlerle üçüncü kez istediğinde de tur durur.

### Kabuk ayarları (Build)

Bu değerler geneldir: bir model bunları geçersiz kılamaz.

| Ayar | Bayraklar | Değerler | Anlamı |
|---|---|---|---|
| `shell_allow` | — | virgülle ayrılmış komutlar, örneğin `cargo check, cargo test, git status, git diff` | Korumalı alanda onay almadan çalışan komutlar: Otomatik düzeyde ağla birlikte bile, Salt okunur düzeyde komutlar normalde onay istese bile. Bir komut, ilk sözcükleri bir girdiyle eşleştiğinde ve `;`, `&`, `\|`, `>`, `<`, ters tırnak veya `$(` içermediğinde eşleşir. Varsayılan olarak boştur. |
| `ro_binds` | — | virgülle ayrılmış dizinler, örneğin `~/.cargo/bin, ~/.rustup` | Korumalı alana aynı yolda salt okunur bağlanan dizinler. `~/` ev dizininizdir. Aralarındaki `bin` dizinleri `PATH` içinde önce gelir. |

`/set` içinde bir liste, sonraki ayara kadar gelen sözcükleri alır; örneğin `/set shell_allow=cargo check, cargo test`.

### Ferret'in yönettiği bağımsız değişkenler

Ferret, `llama-server` uygulamasını her zaman model, `--host 127.0.0.1`, boş bir bağlantı noktası, rastgele bir API anahtarı, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` ve `--no-context-shift` ile başlatır. `extra_args`, sunucuyu ağa açan, web arayüzünü, araçlarını veya ajanını etkinleştiren ya da başka bir model yükleyen seçenekleri reddeder; örneğin `--host`, `--port`, `--api-key`, `-m` ve `-hf`. `-c` gibi kendi ayarı olan bir seçenek, o ayarın adı belirtilerek reddedilir.

### Akıl yürütme

| Ayar | Bayraklar | Değerler | Anlamı |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Ollama ve llama.cpp için akıl yürütme düzeyi. Ayarlardaki Akıl yürütme grubunda ya da `/set effort=high` ile ayarlanır; `reasoning` ve `think` takma ad olarak kabul edilir. |

`qwen3` gibi bazı modeller yanıt vermeden önce akıl yürütür ve bu akıl yürütmeyi önce akıtır. Ferret bunu canlı olarak, son altı satırıyla birlikte soluk bir "Düşünüyor…" bloğunda gösterir. Yanıt başladığında blok "Düşünce · N satır · Ctrl+T" olarak tek satıra katlanır ve Ctrl+T ile genişletilir. Ferret akıl yürütmeyi kaydetmez ve modele geri göndermez. Plan ve Build bunu her adım için gösterir; görev verilen ajanların akıl yürütmesi gizli kalır. Bir Ollama modelinden daha hızlı yanıt için akıl yürütmeyi `/set effort=off` ile ya da ayarlarda (Alt+S) kapatın. Arayüzsüz kipte model akıl yürütmeye başladığında Ferret standart hataya "Düşünüyor…" bildirimi yazar; akıl yürütmenin kendisi yazdırılmaz.

Akıl yürütme düzeyi kabul eden bir model seçilince «<model> için akıl yürütme düzeyini seçin» paneli açılır. Enter, düzeyi o modelin tüm konuşmalardaki varsayılanı yapar ve yalnızca geçerli konuşma için yapılmış seçimi kaldırır. `s` düzeyi yalnızca geçerli konuşmada kullanır; konuşmayla birlikte kaydedilir ve devam ettirildiğinde korunur. Esc model listesine döner. «(varsayılan)» modelin kendi varsayılanını, «(geçerli)» kullanılan düzeyi gösterir. Akıl yürütme denetimi olmayan modeller doğrudan seçilir. Düzeyler modele göre değişir: gpt-oss düşük, orta (varsayılan) ve yüksek kabul eder; qwen3 gibi akıl yürütme modelleri kapalı ve açık (varsayılan açık) kabul eder; diğer modellere hiçbir ayar gönderilmez. Kabul edilmeyen düzey uyarlanır: açık, modelin varsayılan düzeyi olur; gpt-oss üzerinde kapalı düşük olur (gpt-oss akıl yürütmeyi kapatamaz); kapalı/açık modellerde her düzey açık olur. Geçerli düzey; konuşmanın seçimi, sonra modelin ayarı, sonra genel ayardır.

### Hız ve bağlam

Her yanıttan sonra durum satırı, `llama-cli` gibi `[ Prompt: … t/s | Generation: … t/s ]` bilgisini ve kullanılan bağlamı gösterir. Sohbet bağlama sığmadığında Ferret en eski turları istekten çıkarır ve bir uyarı gösterir. Bu turlar kaydedilen sohbette kalır. Ferret yanıt için `max_tokens` değerini veya bağlamın dörtte birini ayırır.

Plan ve Build'de Ferret önce en eski araç sonuçlarını, modele bunları nasıl yeniden okuyacağını söyleyen kısa bir notla değiştirir ve en son sonucu eksiksiz tutar; turları ancak bundan sonra çıkarır. Bağlamı siz ayarlamadıysanız Plan ve Build 8192 belirteç kullanır. Sizin ayarladığınız 8192'nin altındaki bir değer Plan ve Build'de uyarı gösterir: Alt+S, bağlamı artırmak için ayarları açar.

`/compact`, geçerli modelden son iki tur dışındaki tüm turları özetlemesini ister. Sonraki istekler bu turların yerine özeti gönderir ve yeni bir `/compact` özeti genişletir. Kaydedilen sohbet tüm mesajları tutar; özetlenmiş bir mesajı düzenlemek veya yeniden üretmek özeti kaldırır.

## İzinler

`/permissions`, Build'in neler yapabileceğini seçer:

- **Sor**: ağ erişimini ve proje dışına erişimi onaylatır. Komutlar ağı olmayan bir Bubblewrap korumalı alanında çalışır.
- **Otomatik**: Sor gibidir; ayrıca `shell_allow` içindeki komutları ağla ve onay almadan çalıştırır.
- **Tam erişim**: Build araçlarını onay almadan, doğrudan hesabınızla çalıştırır; çalışma dizini dışındaki dosyalar hariç.
- **Salt okunur**: dosya değişikliklerini ve komutları onaylatır. Komutlar projeyi salt okunur görür; `shell_allow` içindekiler onay almadan çalışır.

Bir dosyayı silmek, değişmiş bir dosyanın üzerine yazmak ve çalışma dizini dışındaki her dosya her zaman onay ister. Onayda y veya F6 izin verir; n reddeder ve modelin okuyacağı bir gerekçe yazmanızı sağlar (Enter gönderir, F7 gerekçesiz reddeder); a, başka bir sohbet başlatana veya açana ya da çalışma dizinini değiştirene kadar aynı araca aynı gerekçeyle izin verir; s turu durdurur. Korumalı alanda ev dizini `ro_binds` dizinleri dışında boştur, Cargo geçici bir `CARGO_HOME` kullanır, `/etc/ssl` ve `/etc/ld.so.cache` kullanılabilir. Bir düzenlemenin veya dosya değiştirmenin onayı, değişikliği en fazla 40 satırlık bir diff olarak gösterir. Sohbette dosya değişikliklerinde yalnızca işlem ve dosya yolu gösterilir; Ctrl+T araç sonuçlarını gösterir. Çalışma dizinini değiştirmek izni Sor düzeyine döndürür.

## Dosyalar ve yapılandırma

- Sohbetler, istem geçmişi (en yeni 1000) ve `/bench` sonuçları (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Git dışındaki kontrol noktaları: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Proje kancaları: `AGENTS.md` içeren bir projede `.agents/hooks.json`.
- Yönetilen modeller: `$XDG_DATA_HOME/argvus/ferret/models/`.
- ARGVUS yapılandırması: `~/.config/argvus/config/extensions.json`, `ferret` altında:
  - `default_model`: açılışta seçilen model;
  - `model_directory`: model dizini;
  - `inference`: genel çıkarım ayarları;
  - `models`: her modelin değerleri;
  - `shell`: `allow` ve `ro_binds`, kabuk ayarları;
  - `mcp`: her biri `command`, `args`, `env` ve `enabled` içeren MCP sunucuları.

Eski sürümlerin kaydettiği ayarlar sonraki açılışta dönüştürülür. Eski varsayılanlara eşit değerler kaldırılır ve modelin varsayılanları geçerli olur. `$XDG_DATA_HOME/argvus/prompt` içindeki veriler `$XDG_DATA_HOME/argvus/ferret` dizinine taşınır.

## Sorun giderme

- **Ferret `argvus-ai` gerektiğini bildiriyor**: `sudo pacman -S argvus-ai` ile kurun.
- **`llama-server --list-devices` çıktısında GPU yok**: `ggml-vulkan` ve GPU'nuzun Vulkan sürücüsünü kurun, ardından `vulkaninfo --summary` ile denetleyin.
- **`llama-server` başlamıyor veya belleği yetmiyor**: `-ngl` değerini veya bağlamı (`-c`) azaltın ya da `-ctk=q8_0 -ctv=q8_0` kullanın. `--device=none` CPU'da çalışır.
- **Bir Ollama modeli seçicide yok**: `ollama pull` ile indirin ve `ollama --version` ile Ollama'nın 0.40 veya üstü olduğunu denetleyin.
- **Ferret son mesajın bağlamı aştığını bildiriyor**: `-c` ile bağlamı büyütün veya mesajı kısaltın.
