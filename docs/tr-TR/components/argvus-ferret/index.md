# ARGVUS Ferret

ARGVUS Ferret, GGUF ve Ollama modelleriyle yerel sohbet sunar. Başlatıcı ve yapay zekâ menüsünde kullanmak için isteğe bağlı `argvus-ai` paketini kurun.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` gönder · `Shift+Enter` yeni satır · `F2` Uyarılar · `?` kısayollar · `← / /resume` sohbetler.

Her açılışta yeni bir sohbet başlar. Bir sohbeti sürdürmek için `/sessions` kullanın. Dizin değişimini Enter ile onaylayın veya Esc ile iptal edin.

- Çalışma dizini — `/cd ../` · `!pwd`
- Sohbeti sil — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Girdi geçmişi — `↑` / `↓`
- Temizle / Çık — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Komutları süzmek için `/` yazın ve tamamlamak için Tab tuşuna basın. `!pwd` gibi komutlar yerel kabukta çalışır. Çıktı (en çok 32 KiB) sohbete kaydedilir ve sonraki mesajla birlikte modele iletilir. Durdurmak için Esc tuşuna basın.

Metin otomatik olarak alt satıra kayar ve giriş alanı altı satıra kadar genişler. Planlama sırasında uyarıların yanında Plan mode görünür. Shift+Tab ile kip değiştirilir.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Model listesi altta açılır. Etkin model bir noktayla işaretlenir. İkinci sütunda kullanılabilir GGUF üst verileri veya Ollama ayrıntıları gösterilir.

Komut çıktısı daraltılmış görünür. Ctrl+T çıktıyı genişletir. Beceri önerileri projenin AGENTS.md dosyasını ve beceri dizinini kullanır.

Sohbet, biçimlendirilmiş Markdown gösterir ve tanınan kod bloklarında sözdizimini renklendirir. `Ctrl+O`, kod bloğu sınırları ve dil etiketleriyle birlikte özgün Markdown metnini kopyalar.

Plan dosyaları okuyabilir. F6 planı Build modunda uygular; bu mod dosya oluşturabilir ve düzenleyebilir. Ctrl+T sonuçları gösterir.

Dosyayı sil / Değişen dosyanın üzerine yaz → `F6` Onayla · `F7` Reddet.

`/sessions` · Oturum ayrıntıları · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Uyarılar. k Sakla · Esc Kaldır · Ctrl+O Kopyala.

`/permissions` — İzinler

- **Sor** — Ağ ve dış erişimi onayla.
- **Otomatik** — Önceden tanımlı ağ sorgusuna izin ver.
- **Tam erişim** — Build araçlarını onaysız çalıştır.
- **Salt okunur** — Dosya değişikliklerini onayla.

Dosya düzenlemelerinde yalnızca işlem ve dosya yolu gösterilir.

## Oturumlar ve ayarlar

Yeni oturumlar Build ile açılır. Plan dosyaları okuyup Markdown biçiminde plan sunar.

- Oturumlar (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Yönetilen modeller — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Ortak ARGVUS ayarları — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
