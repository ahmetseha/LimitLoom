# Limitloom: kısa başlangıç

Limitloom, Codex, Claude Code ve Gemini limitlerinden ne kadar kaldığını Windows sistem tepsisinde gösterir. Hesabı, sunucusu ve izleme kodu yoktur.

1. **Kur.** Kurulum dosyasını çalıştır. Yönetici izni gerekmez. Paket henüz imzalı olmadığı için Windows uyarı gösterebilir.
2. **Codex’i bağla.** İlk açılışta veya Ayarlar → Bağlantılar’da **Bağla**’ya bas. Oturum kapalıysa **ChatGPT ile giriş yap** düğmesi çıkar ve girişi tarayıcıda tamamlarsın. Codex CLI ya da VS Code’un resmî Codex eklentisi yeterli.
3. **Claude Code’u bağla.** **Bağla**’ya bas. Limitloom `~/.claude/settings.json` dosyanı yedekler ve bir durum satırı ekler. Değerler, Claude Code’daki ilk yanıttan sonra gelir. Kendi durum satırın varsa değiştirilmez, betiğine ekleyeceğin satır ekranda gösterilir.
4. **Gemini’yi bağla.** Google’ın Antigravity CLI aracı gerekir. Kurulu değilse **Kurulum sayfasını aç** düğmesini kullan, sonra **Bağla** ve **Google ile giriş yap**.
5. **Kullan.** Tepsi simgesine tıkla. Simge gizliyse görev çubuğundaki yukarı oka bas ve Limitloom simgesini görev çubuğuna sürükle.

**Çubuklar:** Her parça bir saat veya bir gündür. Altındaki küçük işaret, sürenin ne kadarının kaldığını gösterir. Dolu kısım işareti geçiyorsa limiti eşit tempodan yavaş kullanıyorsun.

**Ölçüm:** “Ölçümü başlat” o anki değerleri işaretler. Panel, bitirene kadar farkı yüzde puanı olarak gösterir.

**“Eski veri” ne demek?** Son değer 10 dakikadan eski. Limitloom Claude Code’u kendisi sorgulayamaz. Claude Code’u kullandığında yeni değer gelir.

**Kaldırma:** Bağlantıyı kesince Claude Code’a eklenen satır kaldırılır. Her şeyi silmek için Ayarlar → Gizlilik’ten yerel verileri temizle, sonra uygulamayı Windows ayarlarından kaldır.
