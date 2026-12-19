# Brix Browser

Tauri 2 + Rust ile Mac, Windows ve Linux için sade tarayıcı prototipi. Chromium veya Node çalışma zamanı paketlenmez; macOS'te WebKit, Windows'ta WebView2, Linux'ta WebKitGTK kullanılır.

## Lisans ve güvenlik bildirimleri

Projenin kendi kaynak kodu [MIT lisansı](../LICENSE) ile sunulur. Üçüncü taraf bileşenler kendi lisanslarını korur; Sparkle bildirimleri [licenses/Sparkle.txt](../licenses/Sparkle.txt) dosyasındadır. Güvenlik açığı bildirmek ve desteklenen sürümleri görmek için [güvenlik politikasını](../SECURITY.md) kullanın; henüz düzeltilmemiş açıkları herkese açık issue olarak paylaşmayın.

## Özel istatistikler

Yayıncının istatistik paneli ayrı özel sunucu projesindedir. Bu masaüstü deposunda sunucu, veritabanı migrationı veya Cloudflare yayın yetkisi bulunmaz. Kullanım bildirimi aşağıda açıklanan izin tercihine bağlıdır.

Worker/D1, paket indirme başlangıçlarını ve otomatik güncelleme indirmelerini ayrı toplar. HEAD, devam Range istekleri ve yayın doğrulaması sayılmaz. Bu sayılar kişi, tamamlanmış indirme veya tamamlanmış kurulum sayısı değildir; tekrarlar ve botlar sayıları etkileyebilir. İndirme toplamları 365 gün tutulur.

Uygulamada Ayarlar → Güvenlik → **Kullanım istatistiklerine katkı sağla** isteğe bağlıdır ve başlangıçta kapalıdır. İzin verilirse, uygulama ön plandayken UTC gününde bir kez (veya sürüm değiştiğinde) sabit HTTPS adresine yalnız `installationId`, `version`, `platform`, `arch`, `channel` alanları gönderilir. Rastgele UUID yalnız uygulamanın kapsayıcısındaki `usage.json` dosyasındadır; cihaz donanımından üretilmez. Şifre, geçmiş, ziyaret adresi, başlık, sayfa içeriği, form, çerez ve dosya adı bu payload içinde bulunmaz. IPC ve arayüz kurulum kodunu okuyamaz. Kapatınca gönderim durur ve cihazdaki kod silinir; yeniden izin verilmesi yeni bir kod oluşturur. Geliştirme derlemeleri bildirim göndermez.

D1 kurulum bildirimlerini 90 gün saklar. Günlük/7 günlük/30 günlük aktif kurulumlar benzersiz kodlarla hesaplanır. Sürüm dağılımında son 30 günde her kodun son bildirdiği sürüm kullanılır. Bunlar takma adlı kurulum ölçüleridir; kişi sayısı veya tüm kullanıcıların dağılımı değildir. Eski sürümler, izin vermeyenler ve çevrimdışı kurulumlar görünmez. Geçmiş dönemler geriye dönük doldurulmaz. IP, User-Agent ve Referer istatistik veritabanına yazılmaz; Cloudflare ağ hizmeti bağlantı metaverisini görebilir. İstek gövdeleri veya kimlikler uygulama günlüklerine yazılmaz.

Bağlantı hatalarında bildirim yeniden denenebilir; sunucu aynı kurulum kodunu bir UTC gününde yine tek kayıt olarak tutar. Uygulama arka plandaysa rapor göndermez; kısa kullanımlarda veya çevrimdışıyken aktif sayılarına girmeyebilir.

Günlük cron eski satırları temizler. Alıcı şeması ek alanları, 512 bayttan büyük payloadları, yayımlanmamış sürümleri ve web sayfalarından gelen bildirimleri reddeder. İstatistikler istemci beyanıdır; kimlik/kurulum kanıtı veya faturalama ölçüsü olarak kullanılmamalıdır. İstemci kontrolleri bu deponun `npm test` ve Rust testlerinde; sunucu ve D1 kontrolleri özel sunucu deposunun `npm test` ve `npm run test:runtime` komutlarındadır.

## Kullanım

Adres çubuğuna bir URL veya arama yazın. Yeni sekme için `⌘/Ctrl+T`, adres için `⌘/Ctrl+L`, kapatmak için `⌘/Ctrl+W`, yenilemek için `⌘/Ctrl+R`, sekmeler arasında geçmek için `Ctrl+Tab` kullanın. Geri/ileri: `Alt+←` / `Alt+→`.

Arayüz Türkçe ve İngilizce çalışır. İlk açılışta Mac’in uygulama için seçtiği dil kullanılır. Ayarlar → Genel → Uygulama dili altında Türkçe, English veya Sistem dili seçilebilir. Tercih bu Mac’te saklanır.

Adres çubuğunun yanındaki yıldız veya `⌘/Ctrl+D`, açık sayfayı sık kullanılanlara ekler/kaldırır. Sık kullanılanlar düğmesi ve Ayarlar → Sık kullanılanlar bölümünde arama, yeni sekmede açma ve tek tek silme bulunur. Yeni sekme ilk altı kaydı kısayol olarak gösterir. Ayarlar → Sık kullanılanlar bölümündeki **Sık kullanılanlar çubuğunu göster** tercihi adres çubuğunun altındaki çubuğu açar/kapatır. Sığmayan kayıtlar sağdaki » düğmesinin dikey listesinde açılır; tercih cihazda saklanır. En fazla 500 kayıt, geçmiş ve sekme geri yükleme tercihlerinden bağımsız olarak uygulamanın yerel `session.json` dosyasında saklanır. Yalnız HTTPS adresleri kabul edilir; adresin sorgusu ve fragment bölümü kaydedilmez.

Varsayılan olarak iki normal sekme yüklü kalır. Sınır aşıldığında en eski arka plan sekmesi kapatılır. Arka planda beş dakika kalan sekmeler de kapatılır. Yeniden seçilen sekme son URL'sinden açılır. Ayarlardan sınır ve süre değiştirilebilir.

Ayarların Uygulama bölümünde çalışan sürüm, işlemci ve otomatik güncelleme durumu görünür. Mac sürümünde Sparkle 2.10.1, [Cloudflare Worker](https://brix-browser-updates.devfox.workers.dev/health) üzerinden 12 saatte bir güncelleme denetler. Worker, D1 sürüm kaydına göre özel R2 deposundaki imzalı paketi sunar. Sparkle paketin Ed25519 imzasını doğrular, arka planda indirir ve uygulama kapanırken Installer XPC yardımcısıyla kurar. Yardımcı yalnızca Brix Browser’ın kendi paketini günceller.

Doğrudan dağıtılan Mac sürümünün otomatik güncelleyicisi Apple Developer ID imzası gerektirir. İmzalı sürümde Ayarlar’daki **Güncellemeleri denetle** düğmesi Sparkle’ın yerel güncelleme penceresini açar. İmzasız kurulumdan geçerken imzalı DMG bir kez kurulmalıdır.

Uygulama tek örnek olarak çalışır. İkinci kez açılırsa mevcut pencere öne getirilir. Mac'te `/Applications/Brix Browser.app` kuruluysa DMG veya derleme kopyasından yapılan açılış kurulu uygulamaya yönlendirilir.

**Uyutma sayfadaki kaydedilmemiş form içeriğini, kaydırma konumunu ve geri/ileri geçmişini kaybedebilir.** Müzik, görüşme ve düzenleme açıkken `☾` düğmesiyle o sekmeyi uyanık tutun. Uyanık tutulan sekmeler bellek sınırının dışındadır; toplam tüketimi artırabilir. Aktif sekme otomatik uyutulmaz. Tarayıcı boşta iken arka plan kontrolü 15 saniyede bir yapılır.

Varsayılan olarak uygulama boş sekmeyle açılır. Ayarlardaki **Önceki sekmeleri geri yükle** seçeneği açılırsa sekmeler kaydedilir ve yeniden açılışta yalnızca seçili sekme yüklenir. **Geçmiş** bölümünde arama, yeniden açma ve tüm geçmişi silme bulunur. Geçmiş en fazla 500 kayıt ve 30 gün saklar; kapatılabilir. Sekme ve geçmiş URL'lerinin sorgu/fragment bölümleri diske yazılmaz; bu nedenle bazı adresler geri yüklenince aynı görünümü açmayabilir. Başlık ve adres yolu yine hassas bilgi içerebilir. `session.json` uygulama veri klasöründe yereldir; Unix'te klasör 0700, dosya 0600 izinleriyle yazılır. Disk şifrelemesi değildir. Çerezler sistem WebView profiline aittir; çıkış, çerezleri silmez. Bu sürüm özel gezinme veya parola yöneticisi sunmaz. Uygulama parola/form alanlarını okumaz ve sunucuya göndermez. Siteye girilen parola, sitenin HTTPS isteği içinde gönderilir; bunu tarayıcıda hashlemek sitenin kimlik doğrulamasını bozar.

## Geliştirme

macOS uygulaması App Sandbox ile imzalanır. Oturum, geçmiş ve WebKit site verileri `~/Library/Containers/com.brix.browser/Data/` kapsayıcısında tutulur. İndirmeler önce kapsayıcıda hazırlanır ve tamamlanınca macOS İndirilenler klasörüne aktarılır. Araç çubuğundaki İndirmeler düğmesi bu oturumdaki indirmeleri gösterir ve başka bir klasör seçmeyi sağlar. macOS, seçilen klasörün erişimini sonraki açılışlar için saklar. Daha eski sürümlerin indirmeleri kapsayıcının `Library/Application Support/com.brix.browser/downloads/` klasöründe kalır.

Mac'te kapsayıcı dışında başlayan bir ikili dosya yazmak yerine başlangıcı durdurur. Bu nedenle yerel masaüstü testi, imzalı debug `.app` üzerinden yapılır:

```sh
npm run app:build -- --debug --bundles app --config tests/fixtures/tauri.config.json -- --locked
open 'src-tauri/target/debug/bundle/macos/Brix Browser Test.app'
```

Test sürümü `com.brix.browser.regression` kimliğiyle ayrı bir kapsayıcı kullanır. Yalnız arayüz çalışması için `npm run dev` kullanılabilir.

Gezinme sırasında mevcut belgenin adresi, WebKit yeni belgeyi kabul edene kadar korunur. İndirme yanıtları veya başarısız gezinmeler önceki belgenin adresini değiştirmez. İndirmeler uygulama genelinde en fazla 4, sekme başına 2 eşzamanlı aktarım ve dakikada 10 başlangıçla sınırlıdır. Dosya sınırı 2 GiB'dir: etkin indirmeler saniyede bir denetlenir; aşımda kaynak sekme kapatılarak uyutulur ve geçici aktarım temizlenir. Bu örneklemeli sınır, son denetime kadar ağ hızına bağlı olarak aşılabilir; tamamlanan dosya da dışarı aktarılmadan boyut açısından yeniden denetlenir.

Mac sürümünde her dosya için yerel onay penceresi açılır; varsayılan işlem Vazgeç'tir. Onaydan önce indirme klasörü veya dosya hedefi oluşturulmaz. Arka plandaki/gizli sekmeler, uygulama etkin değilken gelen istekler ve açık onay penceresi sırasında gelen ek istekler reddedilir. Onay pencereleri de uygulama genelinde dakikada 10 ile sınırlıdır. Sekme kapatılırken bekleyen onay iptal edilir. İndirmenin her HTTP yönlendirmesi native WKDownload katmanında yeniden HTTPS ve URL kimlik bilgileri açısından denetlenir; önceki delegate'in reddetme kararı korunur.

`sh scripts/test-macos-downloads.sh` üretim delegate'inin çevrimdışı native kontrollerini çalıştırır. Gerçek WebKit kontrolü için aynı komuta yalnızca size ait, küçük `tiny.txt` dosyası ve bu dosyaya HTTPS `/redirect` yönlendirmesi sunan test origin'i verilebilir. Test ayrı `com.brix.browser.downloadcheck` kapsayıcısını kullanır; gerçek profil veya İndirilenler'e yazmaz. Test uygulaması için yerel `APPLE_SIGNING_IDENTITY` kullanılabilir. Ağ/TLS istisnası eklenmez.

`tests/fixtures/runtime-worker.mjs`, bağımsız ve geçici bir HTTPS Worker'da normal gezinme, 204 yanıtı, engellenen HTTP yönlendirmesi ve küçük indirmeleri elle denemek içindir. Bağlama veya kimlik bilgisi gerektirmez ve otomatik indirme başlatmaz. Test bittiğinde geçici Worker kaldırılmalıdır. Yerel üçüncü taraf bakım yamaları ve kaldırılma koşulları [vendor/README.md](../vendor/README.md) içindedir.

Node.js 22 LTS, Rust stable ve [Tauri platform gereksinimleri](https://tauri.app/start/prerequisites/) gerekir. macOS için Xcode Command Line Tools yeterlidir.

```sh
npm ci
npm run macos:updater:prepare
# macOS için yukarıdaki imzalı debug app akışını kullanın.
# Windows/Linux geliştirmesi:
npm run app:dev
```

Yalnızca arayüz önizlemesi: `npm run dev`. Normal tarayıcıdaki önizleme uzak siteleri açmaz; gerçek gezinme masaüstü uygulamasındadır.

```sh
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run app:build -- -- --locked
```

Mac paketleri `src-tauri/target/release/bundle/` altında oluşur. İndiren kullanıcının Rust veya Node kurması gerekmez.

Web sitesinden Mac kurulumu için DMG’yi açın ve Brix Browser’ı Uygulamalar’a sürükleyin. Önceki sürüm açıksa önce kapatın. Uygulama ilk kurulumdan sonra Sparkle üzerinden imzalı güncelleme ZIP’lerini kullanır. `scripts/package-macos.sh` disk imajını oluşturur ve `APPLE_SIGNING_IDENTITY` ayarlıysa imzalar.

## Dağıtım

Mac App Store için `BRIX_APPSTORE_PROFILE=/profil/yolu npm run app:build:store` kullanılır. Apple Silicon paketi Türkçe ve İngilizceyi bildirir. Komut uygulama imzasını ve profili doğrular, Apple’ın Mac Installer Distribution sertifikasıyla `.pkg` üretir. Mağaza sürümü güncellemeleri Apple üzerinden alır.

`.github/workflows/release.yml`, `v*` etiketi gönderildiğinde veya GitHub Actions üzerinden elle başlatıldığında şunları üretir:

| Sistem | Paket |
| --- | --- |
| macOS Apple Silicon | `.app`, `.dmg`, güncelleme ZIP’i |
| macOS Intel | `.app`, `.dmg`, güncelleme ZIP’i |
| Windows x64 | NSIS `setup.exe` |
| Linux x64 | `.deb`, `.AppImage` |

Paketler **taslak sürüm** olarak GitHub Releases'a eklenir. Workflow dosyasının yerelde bulunması, GitHub üzerinde çalıştırıldığı anlamına gelmez. Repo için Actions ve `contents: write` yetkisi gerekir. Sürüm yükseltirken `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` ve kilit dosyalarını birlikte güncelleyin.

### Güncelleme istemcisi ve ayrı sunucu

Bu depo yalnızca masaüstü uygulamasını ve paketleme kontrollerini içerir. Güncelleme/istatistik sunucusu, D1 migrationları ve R2 yayın araçları ayrı özel `brix-browser-updates` deposundadır. Buradaki GitHub Actions yalnız uygulama paketlerini ve taslak GitHub sürümünü üretir; Cloudflare'a deploy veya R2'ye yayın yapmaz. Sunucunun taşınması mevcut kurulumların güncelleme adresini değiştirmez.

Bu deponun geçmişi yalnızca masaüstü kaynak ağacını içeren bağımsız bir başlangıç commitinden oluşturuldu. Önceki özel geliştirme geçmişi ayrı özel `brix-browser-private-history` deposunda korunur. Güncelleme sunucusunun kaynakları ve yayınlama yetkileri bu geçmişe dahil edilmez.

Uygulamanın açık HTTPS servis adresi ve imza doğrulama açık anahtarı `src/update-service.json` içinde belgelenir. Mac uygulaması aynı anahtarı `src-tauri/Info-Direct.plist` içinden kullanır. Bunlar gizli kimlik bilgileri değildir. Apple kod imzası, noter onayı ve Sparkle imza denetimleri korunur. Yayınlama yetkisi ve özel anahtarlar uygulamaya eklenmez.

Ana uygulamanın dosya yetkileri dar tutulur. Yalnız `com.brix.browser-spks` ve `com.brix.browser-spki` güncelleyici IPC adlarına bağlantı istisnası vardır. Kurulum yardımcısı Sparkle'ın resmi Sandbox mimarisine göre ayrı imzalanır; main uygulamanın Sandbox entitlements'ı yardımcıya kopyalanmaz. `scripts/build-desktop.mjs` ve `scripts/finalize-macos-app.sh` bu imza sırasını uygular. `scripts/verify-macos-sandbox.py`, çalışan tarayıcının kendi oturum dosyasına yazabildiğini, genel İndirilenler klasörüne yazabildiğini ve klasör izni verilmeden Masaüstü, Belgeler, ev dizini, paylaşılan tmp ve kendi .app paketine yazamadığını dosya oluşturmadan sorgular.

Mac imzalama/noter onayı için repo secrets: `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`. Sertifika ve hesap yokken paketler yerel önizleme içindir; Gatekeeper uyarısı çıkabilir. Windows kod imzalama henüz yapılandırılmadı. [Tauri dağıtım belgeleri](https://tauri.app/distribute/pipelines/github/).

## Kapsam ve sınırlar

- Uzak siteler iframe yerine ayrı yerel WebView'larda açılır. Yalnızca HTTPS adreslerine gezinilir; HTTP, dosya, JavaScript ve diğer dış şemalar reddedilir. TLS hataları atlanmaz. macOS'te uzak sayfa yüklenmeden önce WebKit içerik filtresi düz HTTP/WS/FTP/dosya kaynaklarını engeller; App Transport Security istisnaları kapalıdır. Filtre kurulamazsa sayfa açılmaz. Güvenli WSS bağlantıları desteklenir. Uygulama kabuğunun dahili `about:blank` ve Tauri adresleri internete HTTP izni vermez.
- Windows/Linux paketleme akışı vardır; bu sürümde eşdeğer ağ filtresi henüz uygulanmadığından bu platformlarda gezinme güvenlik için kapalıdır. Bu paketler günlük kullanım için hazır değildir.
- Yerel arayüz yetkileri yalnızca `main` WebView'ına verilir. Rust komutları ayrıca çağıran WebView etiketi ve tam yerel kökenini kontrol eder. Uzak sitelere dosya, kabuk veya uygulama komutu izni verilmez.
- Yeni pencere hedefli HTTPS bağlantısına normal tıklamak sayfayı mevcut sekmede açar. Sayfaların betikle yaptığı açılır pencere istekleri otomatik sekme açmaz veya odağı değiştirmez. Adres çubuğundaki engellenen pencere düğmesiyle son istek kullanıcı tarafından yeni sekmede açılabilir. Pencere referansı gerektiren OAuth/popup akışları bu sürümde sınırlı olabilir.
- Sık kullanılanlar, oturumluk indirme listesi ve doğrudan Mac dağıtımında otomatik güncelleme bulunur. Parola yöneticisi, uzantılar ve varsayılan tarayıcı kaydı henüz uygulanmadı.
- Sekmelerin uyutulması WebView'ı kapatır. Web motorunun paylaşılan süreçleri ve önbellekleri hemen kapanmayabilir. Gerçek RAM/CPU ve pil tüketimi henüz karşılaştırmalı ölçülmedi; düşük kaynak tüketimi bir hedeftir.
- Tauri'nin çoklu WebView API'si `unstable` özelliği gerektirir; sürümler `Cargo.lock` ve `package-lock.json` ile sabitlenir. Windows/Linux çalışma zamanı doğrulaması ayrıca gerekir.

Adres seçimi regresyonunun eski HTTP fixture'ı `tests/fixtures/address-server.mjs` altında korunur; sıkı HTTPS sürümünde bu adrese gezinme reddedilir. Test uğruna güvenlik istisnası eklenmez. Yeni yerel fixture gerekiyorsa güvenilir sertifikalı HTTPS sunulmalıdır.
