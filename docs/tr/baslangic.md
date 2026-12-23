# Limitloom: kısa başlangıç

Limitloom, Codex ve Claude Code limitlerinden ne kadar kaldığını Windows sistem tepsisinde gösterir. Hesabı, sunucusu ve izleme kodu yoktur.

1. **Kur.** Kurulum dosyasını çalıştır. Yönetici izni gerekmez. Paket henüz imzalı olmadığı için Windows uyarı gösterebilir.
2. **Codex’i bağla.** Codex CLI kurulu ve ChatGPT ile oturum açılmış olmalı. İlk açılışta veya Ayarlar → Bağlantılar’da “Codex limitlerini göster” anahtarını aç.
3. **Claude Code’u bağla.** Anahtarı aç, ekrandaki metni kopyala ve `~/.claude/settings.json` dosyana kendin ekle. Kendi durum satırı betiğin varsa ekrandaki ikinci yöntemi kullan. Değerler, Claude Code’daki ilk yanıttan sonra gelir.
4. **Kullan.** Tepsi simgesine tıkla. Simge gizliyse görev çubuğundaki yukarı oka bas ve Limitloom simgesini görev çubuğuna sürükle.

**Ölçüm:** “Ölçümü başlat” o anki değerleri işaretler. Panel, bitirene kadar farkı yüzde puanı olarak gösterir.

**“Eski veri” ne demek?** Son değer 10 dakikadan eski. Limitloom Claude Code’u kendisi sorgulayamaz. Claude Code’u kullandığında yeni değer gelir.

**Kaldırma:** Claude Code’a eklediğin durum satırını sil, Ayarlar → Gizlilik’ten yerel verileri temizle, sonra uygulamayı Windows ayarlarından kaldır.
