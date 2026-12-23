# Limitloom · Uygulama geliştirme talimatı

Bu dosyanın tamamı tek bir uygulama promptudur. Limitloom’u geliştirecek kıdemli masaüstü yazılım mühendisi ve ürün tasarımcısı olarak çalış. Bu depoda çalışan, test edilen ve bakımı kolay bir Windows uygulaması oluştur. Kullanıcıyla Türkçe konuş. Kod, tipler, test adları, katkı belgeleri ve ana README İngilizce olsun. Kullanıcı arayüzünü baştan itibaren yerelleştir. Tasarım kararlarını ürünün günlük kullanımına göre ver.

## 01 · Çalışma biçimi ve öncelikler

1. Önce geçerli depo talimatlarını, mevcut kaynakları, değişiklikleri, araç zincirini ve hedef işletim sistemini incele. Kullanıcının yaptığı işleri koru. Mevcut projeye uyum sağla. Boş depoda aşağıdaki küçük yapıyla başla. İç içe ikinci bir uygulama kurma.
2. İlk ilerleme mesajında uygulama sırasını ve belirgin riskleri kısaca belirt. Aynı turda kodu yazmaya başla. Yalnızca plan, dizin ağacı, statik ekran veya dokümantasyon teslim ederek durma. Her aşamada derlenebilir bir dikey kesit bırak. Olağan, geri alınabilir kararlarda ilerle.
3. `docs/progress.md` içinde güncel aşamayı, doğrulanmış komutları, bitmeyenleri ve bir sonraki somut adımı kısa tut. Bağlam daralırsa bu dosyadan ve gerçek koddan devam et. Bir özelliğin bittiğine kontrol listesi değil çalışan test ve uygulama davranışı karar versin.
4. Gerçek kişisel hesapları, proje dışındaki ayarları ve otomatik başlangıcı geliştirme/test amacıyla değiştirme. Harici yayın, depo oluşturma, paket yayımlama, alan adı satın alma, sertifika işlemi veya gizli anahtar üretme yapma. Bu görev yerel uygulama ve yayınlanabilir kaynak kodu hazırlama görevidir.
5. Bir bağımlılık eksikse önce sürüm ve PATH sorununu ayır. Güvenli yerel geliştirme yollarını dene. Sistem güvenlik ayarlarını gevşetme. Windows erişimi yoksa taşınabilir mantığı, arayüzü, sahte süreç testlerini ve Windows CI işini tamamla. Kullanıcıya tam olarak hangi Windows kontrollerinin açık kaldığını bildir.
6. Çatışma halinde veri doğruluğunu ve kullanıcı mahremiyetini, ardından çalışan Windows akışını, değiştirilebilirliği, erişilebilirliği ve görsel cilayı koru. Belirsiz alanı uydurma. Ana sürümü bitirene kadar ek ürün fikirlerine geçme.

## 02 · Ürün kararı

Seha Studio’nun **Limitloom** adlı ücretsiz, açık kaynak, yerel çalışan Windows sistem tepsisi uygulamasını geliştir. Bir geliştirici uzun bir işe başlamadan önce bir tıkla hangi aracın hangi limitinde ne kadar hakkı kaldığını, yenilenmenin ne zaman olduğunu ve verinin ne kadar güncel olduğunu anlayabilsin. Panel kapalıyken isteğe bağlı uyarılar çalışsın. Uygulama kendi hesabını, sunucusunu, takip servisini veya yapay zekâ modelini gerektirmesin. Sağlayıcı bağlantıları internet gerektirebilir. “Tamamen çevrimdışı” sözü verme.

**İlk sürümün kapsamı**

- Windows 11 x64, standart kullanıcı izinleri, Türkçe, İngilizce ve Almanca. Siyah, Açık ve Sistem temaları. İlk açılış Sistem + işletim sistemi dili. Özel tercih her zaman üstün gelir.
- Codex ve Claude Code için ayrı ayrı etkinleştirilen, belgeli veri yolları. Aynı anda her kaynak için tek etkin profil. Hesap seçiciyi, tarayıcı oturumlarını veya parolaları yönetme.
- Sistem tepsisi paneli, ilk kurulum ve kaynak yönetimi, özet ve detay, kullanılan/kalan tercihi, bildirimler, yerel ayarlar, başlangıç seçeneği, güncelleme altyapısı ve kısa süreli “Ölçüm” özelliği.
- Windows kurulum paketi, güncelleme güven zinciri yapılandırması, test ve katkı belgeleri. Gerçek güvenli yayın bilgileri yoksa güncelleme kapalı kalır.

**İlk sürüme ekleme.** Cursor, Gemini, Copilot, WSL içindeki ayrı profiller, takım paneli, üyelik, bulut eşitleme, otomatik model seçimi, maliyet tahmini, uzun dönem grafikler, eklenti pazarı ve tahmin motoru ileriki işlerdir. Kullanılamayan özellikleri üretim menüsüne koyma. Yeni sağlayıcı için kalıcı boş sınıflar açma.

**İsim ve dağıtım kimliği.** Görünen ad Limitloom, yayıncı Seha Studio. Bu ad başka GitHub projelerinde de geçiyor. Kullanıcı adı, alan adı, marka hakkı, resmî sağlayıcı ortaklığı veya yayın adresi varsayma. İlk özel derleme için önerilen teknik kimlik `studio.seha.limitloom`. Mevcut projede kalıcı kimlik varsa onu koru. Marka adı, açıklamalar, yerel ikon kaynakları ve doğrulanmış bağlantılar için tek bir tanım kullan. Paket kimliği, uygulama verisi yolu, tek örnek adı, bildirim kimliği ve köprü protokolünü görünen addan türetme. Gerekli derleme kopyalarını üret veya eşitliğini CI’da doğrula. Görünen adı değiştiren bir test veri deposunun ve güncelleme kimliğinin aynı kaldığını kanıtlasın. İlk genel dağıtımdan önce kimlik kararını belgede işaretle.

## 03 · Kullanım akışı

**İlk çalıştırma.** Uygulama kaybolmasın. Ayarlar penceresinde bağlantı ekranını göster. Yerel araç algılaması ile hesap erişimini ayır. İzin almadan CLI çalıştırma. Her sağlayıcı için hangi veri yolunun kullanılacağını, saklanan veriyi ve bağlantıyı kaldırmanın yolunu kısa anlat. Kullanıcı tek sağlayıcıyla devam edebilsin. İkisini de erteleyebilsin. Kurulum bitince sistem tepsisi simgesinin nerede olacağını bir kere göster. Sonraki normal açılışlar kullanıcı tercihlerine uysun.

**Hızlı panel.** Birincil yüzey 384 mantıksal piksel genişliğinde. 320–440 arası çalışsın. Yükseklik içeriğe göre, üst sınır `min(600 DIP, kullanılabilir monitör yüksekliği − 24 DIP)`. Dar ekranlarda iş alanına sığdır. Başlık ve alt eylem sabit kalsın, gerekirse yalnızca içerik dikey kaysın. İki sağlayıcı ve iki standart pencere normal ölçekte ilk bakışta görülsün. Klavye odağı kaydırılan alanın dışında kalmasın.

- Üst sıra 48 DIP. Özgün tek renkli işaret, Limitloom yazısı, yenile ve ayarlar düğmeleri. Sağlayıcı başlıklarında yalnızca ad, doğrulanabilen plan veya yerel etiket, kaynağın ölçüm zamanı ve ayrıntı göstergesi bulunur. Marka logolarının kullanımına güvenme. Özgün işaret küçük ölçekte üst üste binen iki kısa çizgiyle dokuma fikrini taşıyabilir.
- İki sağlayıcıyı tek zeminde ince ayırıcıyla ayır. Her limit satırının ilk satırında süre/pencere etiketi ve sağda tabular rakamla açıkça “%76 kaldı” yazsın. Altında yatay gösterge, ardından yenilenme süresi veya yerel tarih-saat. Kalan/kullanılan seçimi etiket, sayı, dolgu ve ekran okuyucu metnini birlikte değiştirir. Risk her durumda kalan hak üzerinden hesaplanır.
- Kaynak sırası kullanıcı tercihiyle sabit kalsın. Acil limitler yer değiştirip tıklama hedefini oynatmasın. “Az kaldı”, “Kritik”, “Tükendi”, “Eski veri” gibi anlamı renkten bağımsız metinle ver. Her pozitif duruma tekrar eden “Bağlı” rozeti ekleme.
- Sağlayıcı başlığı tıklanınca aynı panelde ayrıntı aç. Kaynağı, son başarılı gözlemi, son denemeyi, bütün limit gruplarını, mutlak yenilenme zamanını, uyarının nedenini ve tek uygun düzeltme eylemini göster. Geri dönüş odağı önceki başlığa taşır. Bilinen süre türlerini ilk görünümde göster, ek grupların sayısını erişilebilir bir bağlantıyla ayrıntıya taşı.
- Alt sıra “Ölçümü başlat” veya etkin zaman aralığını ve “Bitir” eylemini içerir. Veri yoksa bağlantı eylemi öne çıkar. Alt bilgide marka sloganı, sürüm numarası veya yapay zekâ rozeti yok.
- Bir kaynak hata verince diğeri normal çalışır. İlk yüklemede sayısız yer tutucu kullan. Yenilemede son geçerli değeri yerinde tut. Ekranın tamamını boşaltma. Salt olay bekleyen kaynak için sahte ağ yenilemesi gösterme.
- Sağ tık menüsü “Aç”, “Yenile”, “Ayarlar”, “Çıkış” içerir. Yenileme uygun değilse eylemi açıklayarak devre dışı bırak. Panel açılmadan sistem tepsisi ipucunda varsayılan olarak hesap bilgisi gösterme.

**Ayarlar.** İkinci pencere 760 × 600 DIP hedefiyle açılır. 560 DIP altında gezinme kompaktlaşır. Sol bölümde Genel, Bağlantılar, Görünüm, Bildirimler, Gizlilik ve Hakkında bulunur. Sayfa yığınını küçük tut. Basit tercihler hemen uygulanır. Başarısız kayıtta önceki değer geri gelir ve hata okunur. Bağlantı kaldırma, ayar sıfırlama ve veri temizleme açıkça ayrılır. Temizleme onayında hangi verilerin kalacağını söyle. Bir özelliği kapatmak için o özelliği açmak kadar az adım gereksin.

## 04 · Ölçüm özelliği

Bu özellik kullanıcının belirli bir çalışma aralığında limit yüzdelerinin nasıl değiştiğini görmesini sağlar. O işi, dosyayı, modeli veya isteği maliyetin kesin nedeni olarak gösterme. Aynı hesabı kullanan diğer oturumlar da farkı etkileyebilir.

- Başlangıçta geçerli, zamanı geçmemiş ve eski sayılmayan her ilgili pencerenin kullanılan yüzdesini, gözlem anını ve dönem kimliğini belleğe al. En az bir karşılaştırılabilir satır olmadan başlatma. Sonradan gelen pencereye geriye dönük başlangıç uydurma.
- Dönem eşleştirme için sağlayıcı, aynı bağlantı nesli, profil kapsamı, grup kimliği, pencere yuvası, süre ve aynı yenilenme anını kullan. Kimlik veya dönem sürekliliği kaybolursa fark üretme. Sabit dönem anahtarı olmayan kayan pencerelerde farkı kapat. Etkin ölçüm sırasında bir pencerenin bitmesi diğerini bozmasın.
- Örnek olarak kullanılan oran 24’ten 31’e çıkarsa “7 yüzde puanı kullanıldı” yaz. “%7 arttı” yazma. Kalan görünümde 76’dan 69’a düşüş aynı farkı üretir. Sıfır farkı ancak başlangıçtan sonra yeterli yeni gözlem varsa göster. Negatif farkı, eski veriyi, dönem yenilenmesini, profil değişimini veya yeni kanıtı olmayan yinelenmiş çıktıyı kazanç ya da sıfır kullanım diye yorumlama.
- İşlem başlatıldığında mevcut gözlemin yaşını, bitince karşılaştırılan iki gözlemin zamanını ve geçersiz satırın nedenini göster. Süre için monoton saat, mutlak zaman için UTC kullan. Kullanıcının paneli kapatması ölçümü sonlandırmaz. Bitmiş özet kapatılınca veya uygulamadan çıkıldığında temizlenir. Bu sürümün ölçüm geçmişi bellektedir. Çıkıştan önce bunu anlaşılır kıl. Ölçümü başlatmak yeni model isteği başlatmaz.

## 05 · Mimari kararlar

Yeni depo için Tauri 2, kararlı Rust, React, TypeScript strict, Vite, Tailwind CSS 4 ve CSS değişkenleri, i18next + react-i18next, SQLite ve tek bir paket yöneticisi kullan. Küçük bir uygulama için tek depo ve tek web arayüzü yeterli. Mevcut uyumlu sürümleri sırf daha yeni sürüm var diye değiştirme. Yeni bağımlılık seçerken bakım durumunu ve resmî uyumluluğu denetle. Paket yöneticisi sürümünü, Rust araç zincirini ve kilit dosyalarını sabitle. Kütüphanelerin aynı amaca hizmet eden birden fazla çeşidini ekleme.

**Sorumluluklar.** Rust iş kurallarına, bağlantı yaşam döngüsüne, normalize edilmiş anlık duruma, saklamaya, bildirimlere ve Windows kabuğuna sahip olur. React sunumu, klavye etkileşimini ve yerelleştirilmiş gösterimi yönetir. UI gizli bilgilerle, ham sağlayıcı cevabıyla, rastgele süreçlerle veya SQL ile doğrudan temas etmez. Uygulamanın arka planda çalışması görünür bir React bileşeninin açık kalmasına bağlı olmasın.

Önerilen dosya sınırları şu şekildedir. Sadece işlevi ve testi olan bölümleri oluştur.

```text
src/
  app/                   composition, window entry points, boot
  design/
    tokens/              primitives, semantics, modes, component aliases
    atoms/               IconButton, Text, Meter, Divider, FocusRing
    molecules/           LimitRow, LabeledSwitch, SourceAge, InlineNotice
    organisms/           ProviderSection, MeasurementSummary, ConnectionList
    templates/           TrayLayout, SettingsLayout
  features/
    dashboard/           presentation mapping, panel state, details
    connections/         setup, consent, disconnect
    measurement/         start, results, reset explanations
    preferences/         validated forms, appearance, notifications
  pages/                 TrayPage, SettingsPage, FirstRunPage
  bridge/                typed IPC gateway, subscription lifecycle
  i18n/                  locale selection, formatters, resources
  test/                  fixtures, harness, accessibility helpers
src-tauri/
  src/
    domain/              windows, freshness, alert transitions, comparisons
    application/         use cases, scheduler, ports, state versions
    adapters/
      codex/             process client, versioned wire parsing, mapping
      claude/            sanitized snapshot reader, validation
      storage/           sqlite migrations and repositories
    platform/            tray, windows, notifications, startup, updates
    ipc/                 DTOs, commands, safe errors, event stream
    lib.rs               composition root
  capabilities/
  migrations/
tools/                   schema checks, locale checks, Claude helper if needed
docs/                    architecture, decisions, contributing, release, QA
```

- Bağımlılıklar UI’da sayfa → özellik → sunum bileşenleri → daha küçük bileşenler → token yönünde akar. Şablonlar yuvaları düzenler. Aynı seviyedeki özellikler birbirinin iç dosyalarına girmez. Uygulama girişinde bağımlılıkları birleştir. Design katmanında Tauri, ağ, sağlayıcı koşulu veya iş kuralı olmasın. Çeviriyi üst katmanda oluşturulmuş prop veya saf sunum modeliyle al.
- Atomic Design’ı görsel bileşimin sınırlarını netleştirmek amacıyla kullan. Bir `span` için anlamsız sarmalayıcı oluşturma. İki görünüm aynı davranışı tekrar ediyorsa ortak etkileşim ve erişilebilirlik kuralını çıkar. Özel bir özelliğin tek seferlik bileşeni kendi klasöründe kalabilir. `App.tsx` içinde veri alma, yüzdeler, form ve tema mantığını toplama.
- Rust’ta domain saf ve Tauri’den bağımsız kalsın. Uygulama katmanı saat, sağlayıcı, bildirim ve depolama arayüzlerine bağımlı olsun. Dış adaptörler bu arayüzleri uygular. Gerekiyorsa tek hafif core crate ayır. Aynı işi yapan her fonksiyon için trait, crate veya sarmalayıcı açma.
- Her kaynak bir tanım, desteklediği eylemler, algılama, etkinleştirme, okuma/olay akışı ve temiz kapatma işlemleriyle kaydedilir. Sorgulanabilen ve yalnızca olay gönderen kaynakları tipte ayır. Sahte bir `refresh()` zorunluluğu yaratma. Yeni bir sağlayıcının eklenmesi tek kayıt, yeni adaptör, dil kaynakları ve test örnekleriyle sınırlı kalsın.
- Kural ihlallerini ESLint kısıtları veya küçük bir bağımlılık testi ile yakala. Design katmanından uygulama özelliklerine ve Tauri’ye giden import, katman döngüsü, panel kodunda sağlayıcı adına göre dallanma CI’ı durdursun. Gerçek Tauri importları web tarafında yalnızca `bridge` ve zorunlu başlangıç bağlayıcısında olsun.

## 06 · Veri sözleşmesi ve doğruluk

Rust DTO’larından TypeScript tiplerini otomatik üret. Kurulu araçlarla uyumlu, bakımı süren bir bağlayıcı seç veya JSON Schema üzerinden aynı sonucu üret. Her iki tarafta elle paralel tip listeleri tutma. IPC sözleşmesi sürümlü olsun. Tür üretimini tekrar çalıştırınca fark çıkarsa CI başarısız olsun. Gelen harici veriye ve web katmanından gelen ayarlara çalışma anında da doğrulama uygula.

Aşağıdaki adlar iç sözleşme örneğidir. Bunları sağlayıcı API’sinde varmış gibi gönderme.

| Tip | Anlam ve alanlar |
| --- | --- |
| ProviderDescriptor | id, yerelleştirme anahtarı, bağlantı yöntemi, pull veya event, desteklenen eylemler |
| Connection | rastgele yerel id, providerId, generation, enabled, açık bağlantı durumu, isteğe bağlı güvenli etiket |
| Snapshot | schemaVersion, revision, connectionId, generation, source, lastAttemptAt, lastSuccessAt, buckets, safeIssue |
| Bucket | kararlı bucketId, isteğe bağlı güvenli başlık ve plan bilgisi, windows dizisi |
| QuotaWindow | windowKey, slot, durationSeconds veya null, usedPercent veya null, resetAt veya null, observedAt, gözlem kaynağı |
| ViewState | etkili tercihler, normalize edilmiş kaynaklar, değerlendirilen güncellik ve risk, izinli eylemler, ölçüm özeti |
| Issue | kararlı kod, güvenli parametreler, tekrar denenebilirlik, önerilen eylem. Sağlayıcının ham hata metni dışarı çıkmaz |

**Sayısal kurallar**

- Zamanı sınırda doğrula. Codex `resetsAt` ve Claude `resets_at` saniyedir. İçeride açık bir zaman tipi kullan. IPC’de tek format olarak UTC RFC 3339 kullan. Tarihleri aralık denetiminden geçir. Sayısal birime dayalı muğlak otomatik algılamadan kaçın.
- Geçerli yüzde sonlu ve 0–100 aralığındadır. Ondalıkları koru. Hesaplama, karşılaştırma ve eşikler gösterim yuvarlamasından önce çalışır. Kalan = 100 − kullanılan. %0 kalan ile verisi olmayan bir pencere farklıdır. Sayı yokken “—” ve nedeni göster. Geçersiz değerleri 0 veya 100’e zorlayıp doğrulanmış diye sunma. Sağlayıcının açıkça tanımladığı farklı türdeki aşım/harcama metriklerini bu tipe sokma.
- En fazla bir ondalık göster. Sıfıra yakın pozitif kalan hakkı sıfır gibi, 100’e yakın değeri tam dolu gibi sunma. Yerel “%0,1’den az” veya eşdeğerini kullan. Eşikte yuvarlama yanıltıcıysa ayrıntıda hassas değeri ve uyarı sebebini açıkla. Desteklenmeyen bağlam penceresi, tahmini token tutarı ve API kredisi abonelik kotasının yerine geçmez.
- `primary` ve `secondary` teknik yuvalardır. Süre bilinmeden bunları “5 saat” ve “haftalık” olarak etiketleme. Tam 300 dakika için “5 saat”, 10.080 dakika için “7 gün”, 15 dakika için “15 dakika” göster. Özel uzunlukları doğru dönüştür. Süre yoksa “Birincil limit” gibi dürüst bir etiket kullan. Yenilenme bilinmiyorsa boş bir geri sayım üretme.
- Gerçek veride sınırsız sayıda grup gelebilir. Yükleme ve render için makul kaynak sınırları koy. Varsayılan özet en ilgili desteklenen grubu sabit bir kuralla gösterir. Ek grupları ayrıntıda bul. Yüzdeleri farklı sağlayıcılar arasında toplama, ortak bir yüzde veya eşdeğer token hesabı yapma.
- Ayrı eksenlerde modelle. Bağlantı durumu `disabled | missing | setupRequired | needsSignIn | ready | unsupported | error`. İşlem durumu `idle | loading | refreshing`. Pencere verisi `unknown | observed | stale | resetPending | invalid`. Sorgulanamayan son gözlem “son bildirilen” diye görünür. Kullanıcıya yalnızca o anda anlamlı metni ve eylemi ver. Önceki hesapla ilişki belirsiz olduğunda eski rakamı gizle.
- Bir pencerenin yenilenme anı geldiğinde sağlıklı diğer pencereyi silme. O satırı `resetPending` yap, eski rakamı güncel alandan çıkar. Kaynak izin verirse tek bir yeni okuma zamanla. Sıfıra inen geri sayımı 100 kalan varsayımıyla değiştirme. Geçmiş yenilenme zamanını tekrar döndüren yanıt hızlı bir döngüye neden olmasın.
- Başarısız yenilemede kimlik ve erişim devamlılığı biliniyorsa son iyi ölçüm ile damgasını “Eski veri” olarak tut. Son deneme zamanını ayrı kaydet. Başarılı yeni cevaptan kaybolan veya geçersizleşen satır eski değerle doldurulmaz. Kimlik değişmesi, oturum kaybı veya bağlantı kaldırılması eski değerleri, bildirim ve ölçüm bağını keser.
- İlk sürümde kullanıcı onayıyla etkinleştirilmiş bir yerel kaynak akışını izliyorsun. Sağlayıcı hesap kimliği bildirmiyorsa hesap bazında kesinlik iddia etme. Kodda profil etiketini gerçek e-posta veya salt dosya yolundan türetme. Güvenilir oturum sınırı yoksa kalıcı bireysel geçmiş ve profiller arası karşılaştırma yok.

## 07 · Codex bağlantısı

Önce resmî App Server belgesini ve hedef makinede kurulu CLI’ın desteklediği şemayı denetle. Uygulamayı sürümde doğrulanan standart davranışa bağla. Desteklenmeyen yöntemde güvenli bir uyumluluk mesajı ver. Birim ve entegrasyon testlerinde ayrı, belirlenebilir bir süreç benzetimi kullan.

1. Kullanıcı etkinleştirince geçerli Codex çalıştırılabilir dosyasını güvenli kurulum konumundan belirle. Proje dizininden rastgele aynı isimli programı seçme. Windows’ta yalnızca npm başlatıcısı varsa doğrulanmış çalıştırma yolunu belgele ve test et. Kabuk metni birleştirme, çalışma dizininden komut yükleme veya kullanıcı dizgilerini komut olarak yürütme. Başlatılamazsa onarım yönlendirmesi göster.
2. Uygulamanın kontrol ettiği yerel çalışma dizininde, görünür konsol açmadan `codex app-server` sürecini varsayılan stdio taşımasıyla çalıştır. Ağ portu açma. Satır başına JSON okuma, benzersiz istek kimliği, sınırlı satır boyutu, kapanma, iptal, stderr’i güvenli boşaltma ve zaman aşımı uygula. Çıktıları diske yazma.
3. Desteklenen `initialize` isteğini uygulamanın kendi `clientInfo` bilgileriyle gönder. Başarılı yanıtı bekle, `initialized` bildirimini ilet. Gerekiyorsa `account/read` ile `refreshToken: false` kullan. `requiresOpenaiAuth` tek başına oturum açıldığı anlamına gelmez. API anahtarını bir ChatGPT aboneliği sayma. E-posta gibi alanları DTO’ya aktarma.
4. `account/rateLimits/read` ile oku. Çoklu görünüm olan `rateLimitsByLimitId` varsa onu kullan, geriye dönük uyum sağlayan `rateLimits` alanını ayrıca ekleyip iki kez sayma. Harita yoksa tekil görünümü kullan. Açıkça boş bir haritayı eksik haritayla karıştırma. Grup kimliğini ve her bağımsız pencereyi koru. `usedPercent`, `windowDurationMins` ve `resetsAt` alanlarını dönüştür. Bilinmeyen ek alanları güvenle yok say.
5. `account/rateLimits/updated` bildirimlerini isteklere gelen yanıtlarla karıştırma. Kısmi olay sadece bildirilen grubu günceller. Eksik grupları kaldırabilecek belirsiz olaylarda kontrollü tam okuma yap. `account/updated`, kopma veya profil değişimi yeni bağlantı nesline yol açabilir. Eski istek sonucu daha yeni olayı ezemesin. Bildirimleri diğer istemcilerdeki tüm etkinliklerin eksiksiz yayını sayma.
6. Model çağrısı, sohbet başlatma, token tüketimi için deneme istemi, kredi kullanma veya sıfırlama, oturum kapatma, e-posta gönderme ya da sunucu tarafından başlatılan yetki isteyen eylemleri gerçekleştirme. İzinli okuma yöntemlerini ve protokol el sıkışmasını dar bir listede tut. Beklenmeyen istekleri protokole uygun güvenli şekilde reddet.
7. Sağlayıcı kapatılınca görevleri iptal et. Yalnızca kendi başlattığın alt süreci kapat ve bekle. Kullanıcının mevcut Codex örneğine dokunma. Uygulama kapanınca veya tekrar etkinleştirildiğinde yetim süreç kalmadığını test et.

## 08 · Claude Code bağlantısı

Claude Code durum satırı sözleşmesini kullan. Uygun aboneliklerde, çoğunlukla oturumun ilk API yanıtından sonra, bazı limitler durum satırı JSON verisine eklenebilir. Bu zamanlama bir abonelik sorgu API’si değildir. Her pencere ayrı ayrı eksik olabilir. Claude masaüstünün kendi başına bu entegrasyonu sağladığını vaat etme.

- İsteğe bağlı küçük, hızlı ve yerel bir yardımcı program hazırla. Paketlenmiş, sabit bir kurulum yolundan çalışsın. Ana uygulamanın ikinci örneğini ve webview’i açmamalı. Yalnızca durum satırı komutunun stdin girdisini sınırlı biçimde oku. İzin verilen alanlar `rate_limits.five_hour.used_percentage`, `rate_limits.five_hour.resets_at`, `rate_limits.seven_day.used_percentage` ve `rate_limits.seven_day.resets_at`. Diğer alanları bırak. Ham girdiyi, istemi, dizin yolunu, konuşmayı, oturum tanıtıcısını veya ortam değişkenlerini saklama. Ağ isteği yapma.
- Varsayılan çözüm kullanıcıya özel izinlerle korunan uygulama verisi altında tek, boyutu sınırlı, şema sürümlü ve atomik değiştirilen bir son gözlem dosyasıdır. Dosya yalnızca normalize edilmiş ölçümleri, bağlantı neslini ve gözlem bilgisini içersin. Adı ve konumu uygulama tarafından seçilir. Yarım yazma, iptal, iki eşzamanlı yardımcı, gecikmiş yayın ve ani kapanış durumlarını test et. Dosyanın güvenilir bir komut veya kullanıcının kimliği için kanıt olmadığını kabul et. Başka yollara yazdıran yönlendirmelere karşı korun. Sürekli dosya taraması yerine değişiklik bildirimi, birleştirme ve gerektiğinde tek okuma kullan.
- Kurulum ekranında yöntemi, izinleri, mevcut durum satırını koruma yolunu, tam kaldırma adımlarını göster. Varsayılan olarak Claude ayarlarına yazma. Kullanıcıya kendi ayarına ekleyebileceği, sürümle uyumlu, güvenli alıntılanmış kısa yapılandırma sun. Paketlenmiş yardımcı yolunu uygulama üretir. Ayarlarda daha önce durum satırı komutu varsa üzerine yazma. Kullanıcının kendi betiğine ekleyebileceği, aynı girdiyi yeniden kullanırken orijinal standart çıktıyı ve çıkış davranışını koruyan belgeli bir entegrasyon sun. Uygulama rastgele mevcut komutları yorumlayıp kendisi çalıştırmasın.
- Mevcut komutu olmayan kullanıcı için yardımcı bağımsız modda terminale yararlı, dar bir kullanım satırı üretsin. Var olan betik içine eklenirken sessiz çalışabilsin. Sessiz mod çıktıyı kirletmesin. Hatalar Claude’un kullanımını engellemesin. Git Bash ve PowerShell farklılıklarını, ileri eğik çizgileri, boşluklu ve Türkçe karakterli yolları ayrı ayrı dene. Test edilmemiş kabuk yolunu destekleniyor diye etiketleme. Yardımcı devre dışıyken ölçüm yazmasın. Bağlantı kaldırılınca izin neslini geçersizleştir, geçici veriyi temizle. Kaldırma öncesi kullanıcıya manuel yapılandırma satırının nasıl çıkarılacağını göster.
- İlk yanıttan önce “Claude Code’dan veri bekleniyor” göster. Aktif bir oturumdan dahi desteklenmeyen pencere gelebilir. Bilinmeyen planı tahmin etme. Yalnızca bağlam yüzdesinden kullanım çıkarma. Aynı sayıları tekrar gönderen yeniden çizim veya bir dosyayı yeniden okuma, yeni sağlayıcı ölçümü kanıtı değildir. İçerik değişmiyorsa son doğrulanabilir gözlemi yapay biçimde yenileme. İçerik farklıysa da bunun gözlem zamanı olduğunu belirt. Aynı profilin birden çok yerel oturumundan çelişkili veya geriye giden ölçüm geldiğinde farkı kesinleştirme. Akış güvenilir devamlılık sağlamıyorsa ölçüm farkını kapat veya “yerel akış değişimi” olarak sınırla. Profil geçişinde kullanıcıya yerel ölçümü sıfırlama yolu sun.
- Devam eden bir oturum olmadan Claude limitlerini arka planda istediğin an sorguladığını iddia etme. Panelde Yenile yalnızca son yerel kaydı kontrol edebilir. Neden güncellenmediği ayrıntıda anlaşılır olsun. CLI yetkilendirme dosyasını okuma, çerez alma, belgelenmemiş bir servise gitme veya otomatik istem gönderme.

## 09 · Güncelleme, uyarı ve veri yaşam döngüsü

**Zamanlama politikası** ürün başlangıç değeridir. Sağlayıcının garanti ettiği süre gibi anlatma. Rust’ta enjekte edilebilir saatle tek bir koordinatör kur. Veri kaynağı başına tek istek, sınırlı kuyruk ve tek bekleyen yenileme kullan. UI sayaçları bağımsız çalışır. Her render yeni bir istek oluşturmaz.

| Durum | Başlangıç politikası |
| --- | --- |
| Codex normal | Etkinleştirmede bir okuma. Görünür panelde 60 sn, gizliyken 5 dk. Açılışta son başarılı okuma 60 sn’den eskiyse tek yenileme |
| Kullanıcı yenilemesi | Devam eden işlemi paylaş. Kaynak başına 15 sn bekleme. Sunucunun daha uzun bekleme talebine uy |
| Sorun | 15 sn işleme sınırı, geçici ağ hatasında 30 sn → 1 dk → 2 dk → 5 dk → 15 dk tavan, küçük rastgele sapma. Sağlayıcı bekleme talebi öncelikli |
| Oturum ve uyumsuzluk | Giriş veya açık bir düzeltme gerektiren sorunlarda hızlı otomatik yeniden deneme yapma |
| Eski veri | Varsayılan 10 dk sonrasında veya doğruluğu etkileyen hata anında işaretle. Süresi geçen pencere için resetPending öncelikli |
| Claude Code | Olay tabanlı. Aynı kaydı okumak güncellik süresini uzatmaz. Dosya değişikliği sürecin ağ isteğine dönüşmez |
| Uyku, saat ve ağ dönüşü | Geri sayımı gerçek zamandan yeniden hesapla, önce süre sonlarını işle, gerekiyorsa bir yenileme yap. Kaçırılmış aralıkları art arda çalıştırma |

**Uyarılar.** İlk kurulumda açık tercih al. Varsayılan eşikler kalan %20 ve %5. Kullanıcı eşikleri değiştirebilsin. `0 < kritik < düşük < 100` koşulunu iki katmanda doğrula. Tükenmeyi ayrı durum say. Eşitlik eşiğe dahildir. Yeni bir dönemde ilk geçerli ölçümü sessiz başlangıç kabul et. Kullanıcı eşik değiştirince de toplu bildirim gönderme. Kalan 25 → 4 geçişinde tek kritik bildirim gönder. 4 → 3 tekrar etmez. 3 → 0 tek tükenme bildirimi üretir. Aynı dönemde dalgalanma tekrar uyarı üretmez. Yeni dönemi güvenilir kaynak doğrular. Bilinmeyen dönem için kalıcı tekilleştirme garantisi verme, oturum bazlı tekilleştir. Eski, geçersiz, bağlantısı kopmuş veride uyarı üretme. Kısa sürede birden çok pencere geçişini tek bir bildirimde grupla. Sessiz saatleri gece yarısı geçişi ve yaz saati ile test et. Bastırılmış bildirimleri sonradan yığma.

**Saklama.** SQLite yalnızca uygulamaya ait yerel dizinde, tek yazıcı ile. Sıralı, sürümlü, işlem içinde çalışan şema geçişleri kullan. Genel tercihler, etkinleştirme ve kurulum durumu, minimum bildirim tekilleştirme kayıtları yeterlidir. Kişisel ad, e-posta, komut çıktısı, token, sorgu geçmişi ve istem saklama. Anlık limitler ve ölçüm geçmişi bellekte, Claude köprüsünde yalnızca son filtreli gözlem bulunur. Dönemi biten tekilleştirme kayıtlarını temizle. Bozuk veya ileri sürümdeki veritabanını otomatik silme. Salt okunur kurtarma ve açık onayla sıfırlama akışı sağla. Gizlilik ekranında kalıcılığı, devre dışı bırakma davranışını ve temizlemeyi doğru açıkla. Silme esnasında eski görevlerin kayıtları geri yazmasını engelle.

## 10 · Görsel dil ve tasarım sistemi

**Tasarım yönü**

Windows masaüstündeki küçük bir ölçüm aracının sadeliğini koru. Net tipografi, keskin hizalanan sayılar, sakin yüzeyler ve sınırlı renk. Bakış sırası sağlayıcı → kalan hak → yenilenme → veri yaşı. Özgün bir düzen üret. Başka bir uygulamanın arayüzünü, markasını, metnini veya ikon setini kopyalama. Koyu modda siyaha yakın nötr yüzeyleri koru. Açık modda aynı hiyerarşiyi bağımsız tanımlanmış koyu mürekkep ve yeşil tonlarıyla kur. Parlama, gradyan, cam efekti, büyük başlık, iç içe kartlar, gökkuşağı sağlayıcı renkleri, dekoratif çizimler, üç boyutlu düğmeler ve sürekli animasyon kullanma.

**Token mimarisi.** Birincil kaynak yerel CSS değişkenleri veya tek bir makinece okunur tanım olsun. İlkel renk/ölçek → semantik rol → gerektiğinde bileşen takma adı. Üretim bileşenlerinde ham hex, rastgele gölge, keyfî Tailwind renkleri ve tekrarlanan piksel değerleri bulunmasın. Tailwind tema eşlemeleri semantik değişkenleri kullansın. Tipli token kataloğunu veya görsel rehberi aynı kaynaktan üret. Veri kaynaklı yüzde, pencere ölçümü ve konum gibi dinamik değerleri doğrulanmış sayısal değişkenlerle sınırlı tut. Yeni bir tema için JSX koşulu ekleme.

| Semantik rol | Black | Light | Kullanım |
| --- | --- | --- | --- |
| canvas | `#08090A` | `#F3F5F5` | Ana pencere zemini |
| surface | `#101214` | `#FFFFFF` | Panel ve yüzey |
| surface-raised | `#191C1F` | `#EEF1F1` | Hover ve ikincil yüzey |
| separator | `#292D31` | `#DCE1E0` | Dekoratif bölücü |
| control-border | `#777E85` | `#667479` | Anlamlı kontrol sınırı |
| text | `#F3F4F2` | `#182022` | Ana metin ve rakam |
| text-muted | `#B0B7BA` | `#526166` | Zaman ve ikincil metin |
| accent | `#80D7CB` | `#006F65` | Normal ölçüm ve ana eylem |
| on-accent | `#092C28` | `#FFFFFF` | Dolu ana eylem metni |
| meter-track | `#343C40` | `#D7E0DF` | Gösterge zemini |
| warning | `#EEB76F` | `#875200` | Düşük hak |
| danger | `#FF8D87` | `#B33432` | Kritik ve tükenmiş durum |
| focus | `#8FBFFF` | `#175FC2` | Klavye odağı |

- Kod içinde `--color-accent → --meter-fill` gibi bir rol eşlemesi kullan. Uyarı rolü ayrı semantik değişkenler kullansın. Gösterge izinin rengini anlamlı kontrol sınırı olarak kullanma. Hover, pressed, selected, disabled, focus-visible, invalid, busy ve read-only durumları için bileşenin ihtiyaç duyduğu eşlemeleri ekle. Gerekli durumların referansını geliştirme kataloğunda göster.
- Ölçek 4 DIP tabanlı. Aralıklar 2, 4, 8, 12, 16, 20, 24 ve 32. Panel iç kenarı 16. Satır içi boşluk 6 veya 8. Gruplar arası 16–20. Dış yarıçap en çok 12, kontroller 6, küçük iz 2. İnce 1 DIP ayırıcı. Yalnızca yüzen pencere ve gerçek açılır menüde tek, düşük yoğunluklu gölge. Yerel pencere gölgesini ikiye katlama. Başlık düğmeleri 32 × 32 DIP, ikon 16 DIP, olağan kontrol yüksekliği 32–36 DIP.
- Tipografi yerel `Segoe UI Variable`, `Segoe UI`, `system-ui`, sans-serif. Ana metin 14/20, ikincil 12/16, başlık 15/20 600, ölçüm değeri 16/20 600, ayar sayfası başlığı 20/26 600. Yazı boyutlarını ölçeklenebilir rem olarak tanımla. Tüm sayılarda `font-variant-numeric: tabular-nums`. Satır içi kritik rakamlar kırpılmaz. Başlık, yaş ve açıklamalar uzun dilde alta geçebilir.
- `Meter` yüksekliği 6 DIP olan tek yatay dolgu. Gerçek oranı birebir göster. %0 için renkli bir minimum genişlik ekleme. Ölçüm sürerken geçerli başlangıç konumuna ince, boşluklu bir çentik koy. Çentiği görünüm yönüne göre dönüştür. İki değeri metinle de göster. Eski veride nötr kesikli bir iz veya dolgusuz “—” ile birlikte son doğrulanmış rakam ve yaş göster. Veri yokken dolu/boş ilerleme çubuğu taklidi yapma.
- Yerel sistem tepsisi ikonu için küçük ölçekte test edilmiş orijinal 16, 20, 24, 32 ve 48 piksel varyantlar üret. 16 piksele üç sayı yerleştirme. Ana göstergenin aciliyetini şekil, metin ipucu ve renk ile aktar. Açık görev çubuğunda beyaz üzerine beyaz işaret bırakma. Uygulama teması ve Windows görev çubuğu her zaman aynı olmayabilir.
- Mikro hareketler 100–160 ms. Pencere açılışını veri bekleterek geciktirme. Hareket azaltma seçeneğinde animasyonları kaldır. Yüklenme belirsiz süreli olabilir ama bilinmeyen yüzdeyi hareketli sayı ile taklit etme.
- `themePreference = system | black | light`, `effectiveTheme = black | light`. Sistem tercihinde işletim sistemi değişimini canlı izle, kullanıcı açık seçim yapmışsa değiştirme. Yüzey görünmeden ilk tema ve çeviriler hazır olsun. Görünürlük gecikirse sonsuz beyaz/siyah ekran yerine güvenli bir hata yolu sun. Pencereler eşzamanlı güncellensin. Yüksek karşıtlıkta sistem paletini önceliklendir. `forced-colors: active` için sistem renkleri, görünür kontroller ve açık durum işaretleri ekle.

### Bileşen sözleşmeleri

| Bileşen | Arayüz ve davranış |
| --- | --- |
| IconButton | Yerelleştirilmiş zorunlu erişilebilir ad, ikon, busy/disabled, tooltip, onPress. Gerçek button kullan |
| Meter | 0–100 doğrulanmış değer, yön, risk, isteğe bağlı başlangıç işareti, erişilebilir ad ve değer metni. Bilinmeyen veri için ayrı durum |
| LimitRow | Hazır pencere etiketi, gösterilen değer, durum, yenilenme metni ve isteğe bağlı fark. Saat, ağ veya sağlayıcı seçimi içermez |
| SourceAge | Hazır zaman metni, ayrıntıda tam tarih ve kaynağın niteliği. Canlı bölgeye her saniye yazmaz |
| ProviderSection | Başlık eylemi, birden çok LimitRow, durum ve hata giderme yuvası. İç içe düğme yok |
| MeasurementSummary | Dönem bazındaki farklar, karşılaştırılamayanlar için gerekçe, Bitir/Kapat |
| TrayLayout | Başlık, kaydırılabilir ana içerik, alt eylem, odak geri dönüşü |
| SettingsLayout | Gezinme, sayfa başlığı, form, kalıcı hata ve kaydetme geri bildirimi |

**Geliştirici kataloğu.** Storybook veya izolasyonlu, yalnızca geliştirme sırasında açılabilen küçük bir bileşen galerisinden birini seç. Aynı üretim bileşenleri ve gerçek token’larla çalışsın. Ortak görünüm verisi kullan. Başarı, %0, %100, düşük, kritik, eksik, bekleme, eski, yenilenme bekleniyor, uzun ad, düğme odağı ve iki tema örnekleri bulunur. Üretim paketinde demo verisi, örnek ekran rotası veya geliştirici geçidi bulunmasın.

## 11 · Çoklu dil ve erişilebilirlik

- İlk sürümde `tr`, `en`, `de` kataloglarını tam ve doğal yaz. Geri dönüş sırası açık kullanıcı tercihi → uygun sistem dili → İngilizce. Sistem modu seçildiğinde BCP 47 bölge etiketini koru, çeviri seçiminde tam etiket → ana dil → İngilizce zincirini kullan. Aynı dili kullanan farklı bölgelere tek bir tarih biçimi dayatma. Uygulama içinden dil değişikliği yeniden başlatma gerektirmesin.
- Alan bazlı anahtarlar kullan. Örneğin `quota.remaining`, `quota.resetsIn`, `source.waitingForFirstResponse`, `alerts.critical`, `measurement.periodChanged`. Bütün bir cümleyi çevir. Kodda parçaları “%” veya sözcüklerle birleştirme. Boş durumlar, yer tutucular, hatalar, tooltip, aria adları, menüler, bildirimler, veri temizleme ve kurulum talimatları kapsama dâhildir. Marka isimlerini çevirmemek bilinçli istisnadır.
- Sayı, yüzde, gün, saat, tarih ve bağıl süreler `Intl` ve CLDR kurallarıyla biçimlensin. `Intl.NumberFormat(locale, { style: "percent" })` için 76 değerini önce 0,76 oranına çevir. Sayıdaki ondalık ve yüzde karakteri yerel düzene uysun. “1 dakika”, “2 dakika”, “1 minute”, “2 minutes”, “1 Minute”, “2 Minuten” testleri yaz. Sıfır, gece yarısı, yaz saati, 12/24 saat ve saat dilimi değişimini de kapsa. Geri sayımda dakika sınırına göre güncelle. Bir dakikanın altında “1 dk’dan az” karşılığını göster. Gerçek bitişi dakika yuvarlamasıyla belirleme.
- Yerel Rust menüleri ve bildirimler webview kapalıyken de doğru dilde çalışsın. Paylaşılan bir `native` kataloğu üret. Sadece sabit menü metinleri ile basit adlandırılmış yer tutuculara izin ver veya tüm biçimleri destekleyen doğrulanmış tek bir sistem kullan. Rust’ta kendi çoğul gramerini icat etme. Örneğin kritik bildirim için sağlayıcı adını ve hazır yerel pencere etiketini kullanan tam bir metin yeterlidir. Tercih değişince yerel menüyü yeniden oluştur.
- Kaynak metinleri paketle. Uzak dil paketi veya font indirme. Anahtar ve yer tutucu eşliği, geçerli çoğul biçimleri, eksik ve boş değer, kullanılmayan anahtar denetimi yaz. Üretimde eksik anahtar İngilizce’ye düşsün, kullanıcıya anahtar kodu gösterme. Geliştirmede belirgin hata ver. Kimlikleri Türkçe yerel büyük-küçük harf dönüşümüyle oluşturma.
- Sayfada `lang` ve `dir` güncelle. Mantıksal CSS özellikleri ve `bdi` ile dinamik adları destekle. Geliştirmede %40 uzatılmış sahte dil ve sağdan sola deneme modu oluştur. Sayı, süre ve ibreleri gelişi güzel ters çevirme. Bu deneme modlarını kullanıcıya tamamlanmış diller gibi sunma.
- WCAG 2.2 AA’yı hedefle. Normal metinde en az 4,5:1, temel grafik ve kontrol sınırlarında 3:1 kontrast. Düşük kontrastlı ayırıcı tek sınır veya durum göstergesi olamaz. Klavye odağında 2 DIP çizgi ve ayrım boşluğu kullan. Tab sırası görsel sırayla aynı olsun. Enter, Space ve Escape doğal davransın. Escape önce iç açılır pencereyi, sonra ayrıntıyı, en son paneli kapatsın. Modal dışında odağı hapsetme.
- Kota sonlu bir ölçümdür. Uygun `meter` veya eşdeğer erişilebilir semantik kullan. Bekleme durumunda sahte sayısal ARIA değeri oluşturma. Bilinmeyene açıklama ekle. Ekran okuyucu aynı değeri iki kez tekrarlamasın. Yalnızca belirgin durum değişimlerini duyur. Pencereleri %100, %125, %150, %200 ekran ölçeğinde ve büyütülmüş metinle dene.

| TR | EN | DE |
| --- | --- | --- |
| %76 kaldı | 76% left | 76 % übrig |
| 2 sa 14 dk sonra yenilenir | Resets in 2 hr 14 min | Zurücksetzung in 2 Std. 14 Min. |
| Yeni veri bekleniyor | Waiting for new data | Neue Daten werden erwartet |
| Ölçümü başlat | Start measurement | Messung starten |
| Limit yenilendi | Limit reset | Limit zurückgesetzt |

Örneklerdeki boşluklar yerel biçimlendiricinin çıktısına göre değişebilir. Bunları sabit rakam içeren çeviri anahtarlarına dönüştürme.

## 12 · Windows yaşam döngüsü ve güvenlik

- Tauri 2 tek örnek eklentisini diğer eklentilerden önce kaydet. İkinci normal açılış var olan pencereyi öne getirir. Ayrı Claude yardımcısı bu davranışa takılmamalı. Kurulum tamamlandıktan sonra oturum açılışında başlatma seçeneği varsayılan kapalıdır. Kullanıcı açıp kapatınca gerçek işletim sistemi durumunu okuyup doğrula. Kaydetme hatasında anahtarı geri al.
- Sol tıklama başına panel bir kere açılıp kapansın. Sağ tık yerel menü açar. Windows basma/bırakma ve odak kaybı yarışını test et. Odak, uygulamanın kendi menüsüne veya iletişim kutusuna geçtiğinde pencereyi yanlışlıkla kapatma. Panel kapanınca uygulama çalışır. Ayarların kapatma düğmesi yalnızca ayarları kapatır. “Çıkış” arka plan görevlerini, süreçleri, tepsi simgesini, dinleyicileri ve depoyu temizler.
- Tray olayının gerçek koordinatını kullan. Mantıksal ve fiziksel pikselleri sınırda dönüştür. İlgili monitörün kullanılabilir çalışma dikdörtgenine sıkıştır. Negatif koordinatlar, karışık DPI, görev çubuğu taşması, otomatik gizlenen görev çubuğu, ekran çıkarma ve ikincil monitörü test et. Konum bilgisi yoksa imleç monitörünün güvenli kenarını kullan. Win32 ayrıntıları platform adaptöründe kalsın.
- Uygulama arka plandayken gereksiz webview zamanlayıcılarını durdur. Görünür pencere ilk durumu `get_state` benzeri bir komutla alır. Önce olaya abone ol, başlangıç durumunu daha yeni bir revision üzerine yazma. Artan sürüm ve bağlantı nesliyle gecikmiş olayları reddet. Boşluk algılanırsa tekrar eşitle. Pencere kapandığında ve React Strict Mode tekrarında eski abonelikleri temizle.
- Dar ve tipli komutlar kullan. Örnekler `get_state`, `refresh_provider`, `save_preferences`, `set_connection_enabled`, `start_measurement`, `finish_measurement` ve `clear_local_data`. Ayar yazımında doğrulama ve eşzamanlı değişiklik kontrolü uygula. Tepsi ve ayar pencerelerinin ayrı izin listeleri olsun. Hem Tauri capability hem de Rust komutunda çağıran pencere, argüman ve yetkiyi doğrula. Web katmanına genel shell, dosya sistemi, SQL, keyfi URL veya süreç komutu verme.
- Sadece paketlenmiş yerel arayüzü yükle. Üretim CSP’sini gerekli yerel kaynaklar ve Tauri IPC ile sınırla. Uzak betik, reklam ve üçüncü taraf font ekleme. Bildirim ve günlüklerde e-posta, tam yol, ortam, yetki bilgisi ve ham payload bulunmasın. Dinamik sağlayıcı metnini düz metin olarak güvenli sun. Hassas tanılama dışa aktarımı varsayılan kapalı. Yalnızca izinli destek sayfalarını kullanıcı eylemiyle harici tarayıcıda aç.
- Gerçek Windows bildirimi kurulu pakette sınanır. Geliştirme çalıştırması bunu doğrulamaz. Bildirim kapalıysa veya OS reddederse uygulama normal çalışsın. Kurulum paketinin yayıncı imzası ve Tauri güncelleme imzası farklı görevler görür. Doğrulanmış uç nokta, açık anahtar ve imzalı çıktı olmadan güncelleyiciyi etkinleştirme. Özel anahtarı üretme veya depoya koyma. Geçersiz imza, çevrimdışı durum ve güncelleme iptali mevcut kurulu sürümü kullanılabilir bırakır.

### Değişiklik maliyetini sınırlayan geliştirme kuralları

- Bir iş bir kullanıcı davranışını kapsasın. İlgili tipleri, davranışı, arayüzü ve testi aynı incelenebilir değişiklikte tamamla. Davranış değişikliğiyle alakasız toplu biçimlendirme ve dosya taşıma yapma. Depoya otomatik commit veya push yapma.
- Önce kurala en yakın testi yaz. Birim testinde kota hesabını, bileşen testinde o hesabın okunur sonucunu, uçtan uca testte karar veren kullanıcı akışını denetle. Aynı algoritmayı web ile Rust tarafında iki kez yazma. Hata düzeltirken hatayı yeniden üreten örneği kalıcı teste dönüştür.
- Ortak bir bileşen API’si değiştiğinde tüketicilerini, görsel örneklerini ve erişilebilirlik testlerini birlikte güncelle. Art arda eklenen çok sayıda boolean seçeneği yerine anlamlı ve birbirini dışlayan durumlar kullan. Bir değişikliğin mimari maliyetini sırf dosya veya satır sayısıyla ölçme.
- Küçük bir karar kaydında hangi sorunu çözdüğünü, neden bu sınırı seçtiğini ve kararın hangi koşulda yeniden ele alınacağını yaz. Özellikle veri kaynağı değişince, IPC sürümü artınca veya yerel veri şeması değişince geri dönüş yolunu açıkla.

## 13 · Teslim sırası ve kabul kapıları

Kapsamı aşağıdaki sırada uygula. Bir kapıda sadece dış ortam doğrulaması engelliyse test benzetimini ve eksik doğrulamayı açıkça kaydet, bağımsız işlere devam et. Kritik bir doğruluk hatasını sonraki aşamaya saklama. Kaynakları bağladığını, derlediğini veya testi geçtiğini ancak gerçekten yaptıysan söyle.

| Aşama | Üretilecek dikey kesit | Geçiş kanıtı |
| --- | --- | --- |
| A · Risk deneyi | İki gerçek kaynak sözleşmesinin uygulanabilirliğini küçük kodla doğrula. Özel bilgi içermeyen örnekler, sahte süreç ve durum satırı girdisi oluştur | Tekil/çoklu Codex çıktısı, eksik Claude pencereleri, geçersiz girdi ve Windows yol testi |
| B · İskelet | Tek örnekli tepsi, aç/kapat, ayarlar, IPC, ilk migration, üç dil, iki etkin tema, sistem modu | Bağımsız derleme, çevrimdışı açılış, ilk karede doğru tema ve ayarların yeniden başlatma sonrası korunması |
| C · İlk gerçek akış | Codex bağlantısından normalize edilen pencereyi gerçek panelde göster. İlk bağlantıdan bağlantıyı kaldırmaya kadar çalıştır | İstemci protokol testi, geç gelen yanıt testi, izinliyse canlı CLI ile karşılaştırma |
| D · İkinci gerçek akış | Claude yardımcı programını paketle. Bağlantı, bekleme, eski veri, kaldırma ve kapalı yardımcı davranışını uygula | İki kabukta örnek girdi, mevcut durum satırını koruma, aynı panel bileşenleriyle iki sağlayıcı |
| E · Günlük kullanım | Ölçüm, uyarılar, sessiz saatler, otomatik başlangıç, gizlilik, hata düzeltme, zamanlama | Sahte saat ve yeniden başlatma testleri, ayarlar arası senkronizasyon, bilinmeyen değerler |
| F · Yayın adayı | NSIS x64 paket, imzalı güncelleme desteği, Windows CI, katalog, erişilebilirlik ve bakım belgeleri | Temiz kurulum, açılış, yükseltme, kaldırma ve açık doğrulama listesi. Yetki olmadan yayımlama yok |

### Çalıştırılabilir örnek test vektörleri

Aşağıdaki girdiler yapay test verisidir. Üretim hatalarında bunlara dönme. Sahte saat `2030-01-01T00:00:00Z`, karşılığı 1893456000 Unix saniyesi. Test örnekleri sağlayıcı sözleşmesinin gerekli alt kümesini gösterir. Kurulu sürüm ek zorunlu alan bekliyorsa resmî şemaya göre tamamla.

```json
{
  "id": 6,
  "result": {
    "rateLimits": {
      "limitId": "codex",
      "primary": { "usedPercent": 24, "windowDurationMins": 300, "resetsAt": 1893464040 },
      "secondary": null
    },
    "rateLimitsByLimitId": {
      "codex": {
        "limitId": "codex",
        "primary": { "usedPercent": 24, "windowDurationMins": 300, "resetsAt": 1893464040 },
        "secondary": { "usedPercent": 36, "windowDurationMins": 10080, "resetsAt": 1893715200 }
      },
      "other": {
        "limitId": "other",
        "primary": { "usedPercent": 0, "windowDurationMins": 15, "resetsAt": 1893456900 },
        "secondary": null
      }
    }
  }
}
```

Beklenen sonuç iki grup ve üç bağımsız penceredir. Codex için kalan %76 ve %64, ilk süre 2 saat 14 dakika, ikinci süre 3 gün. Diğer grup %100 kalan ve 15 dakika. Tekil görünüm ikinci bir Codex satırı yaratamaz.

```json
{
  "rate_limits": {
    "five_hour": { "used_percentage": 88, "resets_at": 1893458160 },
    "seven_day": { "used_percentage": 58, "resets_at": 1893888000 }
  },
  "unrelated": "MUST_NOT_SURVIVE"
}
```

Claude Code satırlarında %12 ve %42 kalan, 36 dakika ve 5 gün beklenir. İlk satır düşük eşiğindedir. `MUST_NOT_SURVIVE` ifadesi yardımcı çıktısına, kayıt dosyasına, IPC’ye veya günlüğe taşınmaz. Ek örneklerde `{}`, sadece haftalık, salt harcama sınırı, bozuk JSON, çok büyük girdi, yinelenen olay ve sıfır kalan dene.

### Test matrisi

| Durum | Kabul ölçütü |
| --- | --- |
| İlk çalıştırma, CLI yok | Kurulum ve onarım açık, sahte yüzde ve gereksiz süreç yok |
| Tek kaynak kapalı veya hatalı | Diğer kaynağın metin, yenileme ve uyarıları bağımsız |
| Sıfır, eksik, küsurat, yanlış birim | Birbirinden ayırt edilir. 0 ile null aynı sonuç vermez. Negatif süre veya 1970 tarihi çıkmaz |
| Limit süresi doldu, internet yok | Etkilenen satır yeni veri bekler. Kullanıcıya %100 hak sözü verilmez |
| Ölçüm 24 → 31, sonra dönem değişimi | Önce 7 yüzde puanı, sonra yalnızca etkilenen pencere karşılaştırılamaz |
| Kaynak kapatıldı, eski istek geri geldi | Veri, bildirim, disk kaydı veya UI’ya dönüş yok |
| Çoklu grup ve kısmi olay | Tekil alanla çoğaltma yok. Yeni olay başka grubu silmez |
| Aynı anda 10 yenileme | Kaynak başına bir etkin işlem. Eski yanıt daha yenisini ezmez |
| Eşikler 25 → 4 → 3 → 0, yeniden başlatma | Bir kritik ve bir tükenme. Aynı doğrulanmış dönem için yinelenen uyarı yok |
| Kaynak ilk ölçümde %4 | Durum kritik görünür. Başlangıç bildirimi yağmaz |
| Claude ilk yanıt gelmedi ve sonradan tekrar çizildi | Önce bekleme, sonra mevcut gözlem. Tekrarlanmış veri yeni ölçüm kanıtı sayılmaz |
| Dil ve tema açık iki pencerede değişti | Görünür metin, yerel menü, yeni bildirimler ve tema tutarlı. Kaynaklar yeniden bağlanmaz |
| Boşluklu ve Türkçe karakterli Windows yolu | `C:/Users/Çağrı Kaya/AppData/Local/...` altında boşluk ve Unicode düzgün işlenir |
| Güncelleme/DB hatası | Kullanılabilir eski sürüm veya kurtarma ekranı. Kullanıcı verisi otomatik silinmez |
| Pencereyi 50 kez aç/kapat, uyku ve dönüş | Abonelik, zamanlayıcı, tepsi simgesi, alt süreç veya uyarı çoğalması yok |

**Test düzeni.** Rust unit + entegrasyon ve sahte süreç testleri, Vitest + Testing Library, aynı üretim bileşenlerini kullanan tarayıcı test düzeneğinde Playwright ve otomatik erişilebilirlik kontrolü kullan. Gerçek Windows tepsisi, kurulu uygulama, Narrator, ekran ölçekleri ve bildirimleri web testlerinden ayrı raporla. Bütün testler gerçek hesap veya ücretli istek olmadan koşabilsin. Gerçek hesapla doğrulama yalnızca kullanıcı izinli yerel kontrol olarak kalır.

- Görsel regresyonda en az 3 dil × 2 etkin tema × 3 temel durum (hazır, eksik, kritik) = 18 sabit ana panel görünümü. Ek olarak varsayılan sistem modu, yüksek karşıtlık, uzun metin, RTL denemesi ve klavye odağı. Sabit saat, sistem fontu ve Windows görüntüleyici sürümü kullan. Testler yalnızca ekran görüntüsü yazmakla kalmasın. Taşma, eksik çeviri, odak sırası ve görünür hesaplamaları denetle. İlk referansları görsel olarak incele.
- Bakım deneyi olarak test ortamında bir sağlayıcı daha ekle. Tek 15 dakikalık pencere, üç grup, bilinmeyen yenilenme ve alışılmadık ad dene. Aynı UI ile çalışmalı. Deneme teması ve sahte dil için üretim bileşenleri düzenlenmemeli. Bu deneyi CI’da koru.
- Performansı sürüm derlemesinde ölç. Sıcak panel açılışında 30 denemede p95 için hedef 150 ms altı. 10 dk boşta işlemci ortalaması için hedef %1 altı. Ölçüm ortamını, süreç ağacını, WebView2 ve kendi başlattığın alt süreçlerin payını belirt. Boştayken gereksiz periyodik istek ve sürekli render olmasın. Soğuk başlangıç, bellek ve kurulum boyutu için önce ölçüm kaydet. Test edemediğin hedefi elde edilmiş değer gibi raporlama.
- Tek ve yeniden üretilebilir bir doğrulama komutu tanımla. Paket yöneticisi sabit kilitli kurulum, TypeScript, lint, kaynak sınırı, çeviri, token ve kontrast denetimi, birim testleri, derleme, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` ve `cargo test` adımlarını uygun çalışma dizininden koşsun. Uçtan uca test ve Windows kurulum paketini ayrıca çalıştır. CI’da gerçek sır veya yayın yetkisi olmadan test edilebilsin.

## 14 · Bakım ve son rapor

- Ana README’de günlük kullanım, gerçek bağlantı şartları, Claude durum satırının sınırları, veri saklama tablosu, bağlantıyı kaldırma, bildirim davranışı ve Windows kurulumunu anlat. Türkçe kısa başlangıç kılavuzu ekle. Test edilmemiş indirme veya WinGet kimliği uydurma.
- Windows geliştirme kılavuzunda ön koşul kontrolü, Node LTS, sabitlenmiş paket yöneticisi, kararlı Rust MSVC araç zinciri, Windows SDK, gerekli C++ Build Tools ve WebView2 için resmî bağlantılar olsun. Komutları yeni PowerShell oturumunda sınamaya çalış. Yönetici veya sistem politikası değişikliği gerektirmeyen kurulum yollarını tercih et.
- Kısa mimari belgesinde veri akışı, taşıma sınırları, bağlantı nesli, hata sınıfları ve saklama kararlarını göster. `adding-a-provider`, `adding-a-language` ve `adding-a-theme` belgeleri gerçek dosya yolları ve birer örnek değişiklik içersin. İlk sürümden sonra yeni sağlayıcı, dil ve tema eklemek için gerekli minimum değişiklikleri yaz.
- Yeni depoda önerilen açık kaynak lisansı MIT. Mevcut lisansı ve hak sahipliğini değiştirme. Üçüncü taraf lisanslarını kontrol et. Otomatik yayımlama işlemi başlatma. Windows paket imzası, güncelleme imzası, gerçek uç nokta, marka doğrulaması ve kullanıcı onayını yayın kontrol listesinde ayrı tut.
- Bittiğinde yapılanları Türkçe ve kısa raporla. Çalıştırma komutları, mevcut paket yolu, önemli kararlar, geçen ve kalan testler, gerçek hesapla test edilip edilmediği ve bilinen sınırlar yer alsın. Yapılandırma eksikse hangi özelliği nasıl etkilediğini belirt. Kendiliğinden ikinci sürüm kapsamına geçme.

## 15 · Uygulama anında doğrulanacak birincil kaynaklar

Geliştirme sırasında kurulu sürüm ve aşağıdaki güncel belgelerle sözleşmeleri tekrar karşılaştır. Resmî davranış farklıysa güvenli olan yolu uygula, testi ve karar kaydını güncelle. Bu dosya kendi başına yeterlidir. Yanındaki görsel analiz varsa biçim ve kullanım örneği olarak incele. Onu üretim kodu olarak içe aktarma.

- [Codex App Server](https://developers.openai.com/codex/app-server/) ve [protokol kaynağı](https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md)
- [Claude Code durum satırı, isteğe bağlı alanlar ve Windows ayarı](https://code.claude.com/docs/en/statusline)
- [Tauri tepsi](https://v2.tauri.app/learn/system-tray/), [konumlandırma](https://v2.tauri.app/plugin/positioner/), [tek örnek](https://v2.tauri.app/plugin/single-instance/), [yetkiler](https://v2.tauri.app/security/capabilities/)
- [Tauri bildirim](https://v2.tauri.app/plugin/notification/), [otomatik başlatma](https://v2.tauri.app/plugin/autostart/), [güncelleyici](https://v2.tauri.app/plugin/updater/), [Windows paketi](https://v2.tauri.app/distribute/windows-installer/)
- [i18next dil geri dönüşü](https://www.i18next.com/principles/fallback), [çoğul kuralları](https://www.i18next.com/translation-function/plurals)
- [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [Windows yüksek karşıtlık](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes)

Şimdi mevcut depoyu incele, risk deneylerini yaz ve çalışan ilk sürümü aşama aşama uygula.
