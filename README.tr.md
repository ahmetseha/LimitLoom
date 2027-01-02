# Limitloom

Limitloom; Codex, Claude Code ve Gemini kullanım limitlerinden ne kadar kaldığını ve ne zaman yenileneceğini Windows sistem tepsisinde gösteren ücretsiz ve açık kaynaklı bir uygulamadır. Kendi hesabı yoktur ve hiçbir veri toplamaz. [English](README.md)

## İndir ve kur

**[Windows için Limitloom’u indir](https://github.com/ahmetseha/LimitLoom/releases/latest/download/Limitloom-Setup.exe)** (64 bit, yaklaşık 5 MB)

Ya da terminalden winget ile kur:

```powershell
winget install SehaStudio.Limitloom
```

1. Dosyayı indirdiysen `Limitloom-Setup.exe` dosyasını aç. Limitloom yalnızca senin kullanıcına kurulur, yönetici izni istemez.
2. Kullandığın aracın yanındaki **Bağla** düğmesine bas. Giriş gerekiyorsa aracın resmî giriş sayfası tarayıcıda açılır.
3. Limitlerini görmek için sistem tepsisindeki Limitloom simgesine tıkla. Windows yeni simgeleri **^** okunun arkasına gizler. Hep görünmesi için simgeyi görev çubuğuna sürükle.

Limitloom, Windows 11 için hazırlandı. 64 bit Windows 10’da da çalışması beklenir ama denenmedi.

### Windows uyarı gösterirse

Kurulum dosyası henüz imzalı değil. Bu yüzden Windows yayıncıyı tanımaz.

- **Tarayıcı dosyanın sık indirilmediğini söylüyorsa:** dosyayı saklamayı seç.
- **“Windows kişisel bilgisayarınızı korudu” çıkıyorsa:** **Ek bilgi**’ye, sonra **Yine de çalıştır**’a bas.
- **Akıllı Uygulama Denetimi engellediyse:** devam düğmesi yoktur. Windows 11’in bu özelliği imzasız programların çoğunu durdurur. Yalnızca Limitloom için kapatmanı önermiyoruz.

Limitloom’u yalnızca bu depodan indir.

## Araçlar için gerekenler

- **Codex:** Codex CLI ya da resmî VS Code eklentisi ve ChatGPT girişi.
- **Claude Code:** Terminaldeki Claude Code ya da resmî VS Code eklentisi ve Claude aboneliği.
- **Gemini:** Google’ın [Antigravity CLI](https://antigravity.google/docs/getting-started/?tab=cli) aracı ve Google girişi.

Limitloom limitleri bu programlara sorar. İstem göndermez, yani okuma limitinden harcamaz.

## Sorular

**Hangi limitleri gösterir?** 5 saatlik ve 7 günlük limiti, yenilenmelerine kalan süreyle birlikte. Sağlayıcı bazı modeller için ayrı limit bildirirse onlar da görünür.

**API anahtarı veya parola ister mi?** Hayır. Bilgisayarındaki araçların girişini kullanır.

**WSL içindeki araçlarla çalışır mı?** Hayır. Yalnızca doğrudan Windows’a kurulmuş araçları bulur.

**Cursor veya GitHub Copilot desteği var mı?** Hayır, yalnızca Codex, Claude Code ve Gemini var.

**macOS veya Linux sürümü var mı?** Hayır.

## Gizlilik

Limitloom’un sunucusu ve izleme kodu yoktur. Konuşmaları, istemleri, parolaları, çerezleri ve giriş dosyalarını okumaz. Kendisi yalnızca **Güncelleme ara** düğmesine bastığında internete bağlanır. Bağladığın araçlar kendi sağlayıcılarıyla konuşur.

## Güncelleme ve kaldırma

- **Güncelleme:** Ayarlar → Hakkında → **Güncelleme ara**.
- **Kaldırma:** Windows Ayarları → Uygulamalar → Yüklü uygulamalar → Limitloom. Ayarlarını da silmek için kaldırma penceresindeki kutuyu işaretle.

Ayrıntılar ve geliştirici belgeleri [İngilizce README](README.md) dosyasında. Lisans: [MIT](LICENSE). Limitloom bağımsız bir projedir. OpenAI, Anthropic veya Google ile bağlantısı yoktur.
