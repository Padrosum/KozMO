# KozMO ekonomi ve denge analizi (8 Aralık 2026, Faz 10)

Bu belge iki okur için yazıldı: Alihan (Padros) ve bu analizi **bağımsız olarak denetleyecek başka bir yapay zekâ**. Amaç kural değiştirmek değil, oyunun ekonomisinin ve zorluk eğrisinin bugün nasıl davrandığını ölçmek. Ardından neyin sorun olduğu, neyin bilinçli tasarım olabileceği konusunda ikinci bir görüş almak istiyoruz. Bu belgedeki hiçbir öneri koda uygulanmadı.

- Kod durumu: `main` üzerindeki Faz 10 (Ruh Sunusu, fetihçi rakipler, `Threat::RivalDominion`). Ölçüm aracı aynı commit'te.
- Ölçüm: `crates/dominion-sim/examples/balance.rs`, deterministik tohumlar (`seed = 1000 + i * 7919`), senaryo kipi, en çok 600 tur, botlar turda en çok 6 hamle yapıyor, hedef için birikim 2 serbest hamleden sonra başlıyor.
- Ham çıktılar: [`olcum-2026-12-08/ozet-tablo.txt`](olcum-2026-12-08/ozet-tablo.txt) ve [`olcum-2026-12-08/ekonomi.txt`](olcum-2026-12-08/ekonomi.txt).

Yeniden üretmek için:

```sh
cargo run --release -p dominion-sim --example balance -- --seeds 100 --policy all --actions 6 --reserve-after 2
cargo run --release -p dominion-sim --example balance -- --econ --seeds 100 --policy all --actions 6 --reserve-after 2
```

## 1. Oyunun ekonomisi kısaca

Üç kaynak var: **Ruh** (souls), **Nüfuz** (influence) ve **Kozmik Öz** (essence). Oyuncu bunları ilahi hamlelere, güç açmaya, yükseliş ritüeline, geçit ve keşif işlemlerine harcıyor. Kaynak defteri (`ResourceLedger`) her girdiyi dört işlemden biri olarak kaydediyor: kaynak, harcama, aktarım, kayıp.

Zafer yolları:

| Yol | Koşul (sabitler `simulation.rs`) |
|---|---|
| Hâkimiyet | 38 hâkim evren, 18 tam bağlılık, 5 mühürlü rakip |
| Aşkınlık | Yükseliş ritüelini tamamlamak (aşamalar arası 12 tur) |
| Yaratım | 17 biçimlendirilmiş evren, istikrar ≥ 75 |

Faz 9 ve 10 ile gelen denge kuralları:

- Güç fiyatı her güç için +%20 artıyor.
- Kendi evreni dışına uzanan hamleler, hâkim evren başına +%25 yayılma bedeli ödüyor.
- 10 evrenden sonra dağılma başlıyor.
- **Ruh Sunusu (Faz 10):** ruhu nüfuza çeviriyor. Bedeli `(500 + 150 × hâkim evren) × (1 + 0,25 × kullanım sayısı)` ruh, kazancı `45 + 6 × min(hâkim, 10) + 3 × max(hâkim − 10, 0)` nüfuz, bekleme süresi 5 tur.
- Zorluk düzeyleri:

| Kaldıraç | Hikâye | Dengeli | Zor |
|---|---|---|---|
| Rakip gelir çarpanı | 0,7 | 1,0 | 1,3 |
| Rakip karar sıklığı (6 turda) | 2 | 3 | 4 |
| Rakibin hedefli seçim olasılığı | 0,3 | 0,55 | 0,8 |
| Rakip yapay zekâ çarpanı (`setup.rs`) | 0,85 | 1,0 | 1,35 |
| Oyuncunun başlangıç kaynağı (ruh/nüfuz/öz) | 420/180/60 | 300/130/40 | 220/95/25 |

Zor düzeyde, hâkimiyete odaklı rakipler büyüdükçe bir karar turunda 3 bölgesel emre kadar çıkabiliyor (`rivals.rs`).

## 2. Botlar (politikalar)

| Ad | Davranış |
|---|---|
| `passive` | Hiçbir şey yapmaz. Dünyanın baskısını ölçer. |
| `bot` | Genel, yetkin oyuncu. Yola bağlı kalmaz. |
| `dom` / `trans` / `creat` | Sırasıyla Hâkimiyet, Aşkınlık ve Yaratım yoluna odaklı. |

**Önemli sınır:** Bunlar insan değil. Sonuçlar, botun karar kurallarının da bir ölçüsü. Bir hamlenin hiç kullanılmaması hamlenin işe yaramadığını değil, botun onu seçmediğini gösterebilir. Bunu her bulguda ayrıca belirttim.

## 3. Kazanma tablosu (100 tohum)

| Zorluk | Politika | Hâk.% | Aşk.% | Yar.% | Yenilgi% | Sürüyor% | Medyan tur |
|---|---|---|---|---|---|---|---|
| Hikâye | passive | 0 | 0 | 0 | 90 | 10 | 214 |
| Hikâye | bot | 99 | 1 | 0 | 0 | 0 | 109 |
| Hikâye | creat | 0 | 0 | 47 | 0 | 53 | 91 |
| Dengeli | passive | 0 | 0 | 0 | 95 | 5 | 202 |
| Dengeli | bot | 50 | 48 | 1 | 1 | 0 | 143 |
| Dengeli | dom | 100 | 0 | 0 | 0 | 0 | 129 |
| Dengeli | trans | 18 | 80 | 0 | 2 | 0 | 145 |
| Dengeli | creat | 0 | 0 | 40 | 0 | 60 | 277 |
| Zor | passive | 0 | 0 | 0 | 100 | 0 | 172 |
| Zor | bot | 5 | 18 | 0 | 57 | 20 | 226 |
| Zor | dom | 63 | 0 | 0 | 35 | 2 | 221 |
| Zor | trans | 0 | 21 | 0 | 60 | 19 | 242 |
| Zor | creat | 0 | 0 | 9 | 24 | 67 | 201 |

Tablonun tamamı ve yenilgi nedenleri `ozet-tablo.txt` dosyasında. "Sürüyor": 600 turda karar çıkmadı.

## 4. Bulgular

Her bulgu için: ne ölçüldü, nasıl yorumluyorum, ne kadar eminim.

### B1. Ruh bir kısıt değil; enflasyonda (yüksek güven)

- Dengeli düzeyde genel botun ruh stoğu 50. turda 4,9 bin, 150. turda 30 bin, 200. turda 55 bin.
- Yaratım botunda 200. turda 175 bin.
- Ruhun bir koşudaki toplam girdisi yaklaşık 169 bin (Dengeli, genel bot; aktarımlar hariç). Ruh Sunusu dışındaki bütün ruh harcaması bunun yaklaşık %16'sı (~27 bin).
- Sıradan hamleler onlarca ruh tutuyor. Örneğin `SpreadProphecy` ortalama 64 ruh.

**Yorum:** Ruh, oyuncunun karar verirken hesaba kattığı bir kaynak olmaktan çıkıyor. Arayüzde büyüyen bir sayı olarak kalıyor. Asıl kısıt nüfuz (B3).

### B2. Ruh Sunusu bir dönüştürücüden çok bir çöplük gibi çalışıyor (yüksek güven)

- Dengeli genel bot: koşu başına 12,7 kullanım, kullanım başına ortalama 8.153 ruh, toplam ~103 bin ruh. Bu, "ilahi hamle" kalemindeki ruh harcamasının %87'si.
- Karşılığında gelen nüfuz **en fazla ~1,5 bin** (aşağıdaki etiket hatası yüzünden "hasat" kalemiyle birlikte sayılıyor). Kur kabaca **70 ruh = 1 nüfuz** ve her kullanımda kötüleşiyor.
- Bedel kullanım sayısıyla doğrusal artıyor, kazanç ise yalnız evren sayısına bağlı. Uzun oyunda kur sürekli kötüleşiyor.

**Yorum:** Ruh fazlasını yutma işini görüyor ama oyuncuya "dönüştürme" olarak sunuluyor. Asıl soru tasarımla ilgili: amaç bir çöplük mü, gerçek bir kur mu? Kur isteniyorsa bedel, kullanım sayısına değil stoğun bir oranına bağlanabilir.

**Hata (kesin):** Ruh Sunusunun verdiği nüfuz defterde `ResourceSource::DivineHarvest` ("hasat") olarak kaydediliyor (`simulation/actions/ascension.rs`, `act_consecrate_souls`). Kaynak dökümünü ve arayüzdeki gelir sütununu yanıltıyor. Kendi kaynak türü olmalı.

### B3. Nüfuz asıl para birimi; hamle çeşitliliği dar (orta güven)

- Botların nüfuz stoğu ilk 50 tur boyunca 25–150 arasında: her tur neredeyse tamamı harcanıyor.
- `SpreadProphecy` Dengeli genel botun hamlelerinin yaklaşık %60'ı ve nüfuz harcamasının yaklaşık %72'si (206,7 × 80 ≈ 16,5 bin / 23,1 bin).
- Kullanılmayan hamleler iki gruba ayrılıyor:
  - **Bot hiç aday göstermiyor, kanıt değil:** `DeclareHolyWar`, `OfferDiplomaticPact`, `SendDivineGift`, `DemandTribute`, `InciteRebellion`, `ChannelAmbientEnergy`, `CloseGateway`, `FocusUniverse`, `ExtractCosmicEssence`. Bunlar `bot_candidates` içinde yok; bu ölçüm onlar hakkında hiçbir şey söylemiyor.
  - **Bot aday gösteriyor ama hiç seçmiyor:** `SeedLifeAndOrder`, `EnlightenCivilizations`, `SmiteRivalInfluence`. Koşulları hiç oluşmuyor ya da öncelikleri hep geride kalıyor. `BestowMiracle` yalnız Yaratım botunda, koşu başına 2–5 kez kullanılıyor.

**Yorum:** Kısmen botun karar kurallarından kaynaklanıyor olabilir, bu yüzden güvenim orta. Ama nüfuzun tek darboğaz olması ve en ucuz yayılma hamlesinin her şeyi ezmesi, insan oyuncuda da "tek düğmeye basma" eğilimi doğurabilir.

### B4. Kayıp mekanikleri ekonomide neredeyse hiç hissedilmiyor (yüksek güven)

- Evren çöküşü, isyan/mezhep bölünmesi ve kozmik aşınma birlikte, ilk 25 turda ruh gelirinin ~%2'si, 100. turdan sonra ~%0,2'si.

**Yorum:** Oyunun anlattığı tehditler (çöküş, isyan, aşınma) kaynak düzeyinde iz bırakmıyor. Faz 9'daki "10 evrenden sonra dağılma" kuralının etkisi kaynakta değil bağlılıkta görünüyor olabilir; bu ölçüm onu yakalamıyor.

### B5. Yaratım yolu tıkanıyor; büyük olasılıkla botun keşif döngüsü (orta güven)

- Dengeli Yaratım botu: %40 zafer, %60 sürüyor (600 turda bitmiyor). Zor düzeyde %9.
- Bu bot koşu başına **1.658 kez** `ScoutRegion` kullanıyor (turda ~3). Her biri 20 ruh + 20 nüfuz. Toplam ~33 bin nüfuz, bu botun nüfuz harcamasının ~%45'i.
- Keşif harcaması defterde "geçit işlemleri" (`GatewayOperation`) kaleminde sayılıyor (`simulation/actions/gateways.rs`). Bu yüzden ilk bakışta geçit masrafı gibi görünüyor.

**Yorum:** Bot, yeni bir şey bulamadığı halde keşfe devam ediyor olabilir. Önce bunun bot hatası mı, yoksa Yaratım yolunun oyuncuya net bir "sıradaki adım" sunmamasından mı kaynaklandığı ayrılmalı. Yaratım kuralları ondan sonra değiştirilmeli.

### B6. Zorluk eğrisinde Dengeli ile Zor arasında uçurum var (yüksek güven)

- Genel bot: Hikâye %100, Dengeli %98, Zor %23 zafer (%57 yenilgi, %20 karar çıkmıyor).
- Zor düzeyde oyuncunun geliri Dengeli düzeydekinin yaklaşık %40'ı. 75–99. turlar arasında ruh 9,7 bin / 25,1 bin, nüfuz 1,8 bin / 4,5 bin.
- Bu farkın kaynağı oyuncunun çarpanı değil; rakiplerin evrenleri daha hızlı alması. Beş kaldıraç aynı anda sertleşiyor (tablo bölüm 1'de).
- Hikâye düzeyi botlar için fazla kolay: genel bot %100, odaklı botlar 91–136 turda kazanıyor.

**Yorum:** Kaldıraçlar üst üste biniyor. Hangisinin ne kadar etkilediği tek tek ölçülmedi. Hedef olarak genel botun Zor düzeyde %40–50 kazanmasını öneriyorum; yetkin bir insan bottan iyi oynar.

### B7. Mühürleme sonrası kartopu (orta güven)

- Zor Hâkimiyet botu, mühürlediği rakiplerden aktarımla koşu başına ~320 bin ruh ve ~24 bin nüfuz alıyor.

**Yorum:** İlk mühürden sonra oyun hızla kapanıyor ve B1'deki ruh enflasyonunu büyütüyor. Bu bilinçli bir "kazanan hissi" olabilir; denetçinin görüşü istenir.

### B8. Dünya baskısı çalışıyor (yüksek güven)

- Pasif oyuncu her zorlukta yaklaşık 170–214. turda kaybediyor. Rakipler ilk ritüellerini 30. (Zor), 38. (Dengeli) ve 48. (Hikâye) turda başlatıyor.

**Yorum:** Oyun beklemeyi cezalandırıyor. Bu iyi.

## 5. Önerilen sıra (uygulanmadı)

1. **Etiket hatası:** Ruh Sunusu nüfuzu için ayrı bir `ResourceSource`. Küçük, riski düşük.
2. **Yaratım botu:** Keşif döngüsünü incele. Sorun botta mı, kuralda mı, ayır.
3. **Ruhun rolü:** Ya ruh harcamaları anlamlı hale gelsin (stoğa bağlı bakım ya da yüzdesel aşınma), ya da Ruh Sunusunun kuru stoğa bağlansın. İkisini birlikte yapma; önce birini ölç.
4. **Zor düzey:** Beş kaldıracı tek tek gevşeterek ölç. Hedef: genel bot %40–50.
5. **Hamle çeşitliliği:** Gerçek oyundan hamle kullanım verisi topla. Botun seçmediği hamlelerin insan oyuncuda da ölü olup olmadığına bak.

## 6. Ölçümün sınırları

- Botlar insan değil (bölüm 2).
- 600 tur sınırı var. "Sürüyor" oranları bu sınıra bağlı.
- Defter işaretli fark (delta) tutuyor. Rapor bileşenlerin mutlak değerini topluyor.
- Aktarımlar (`Transfer`) gelir sayılmadı; ayrı satırda gösterildi.
- Pencere ortalamaları "o pencerede hâlâ süren koşular" üzerinden alındı. Erken biten koşular sonraki pencereleri etkilemiyor, bu yüzden geç turlar daha uzun süren (çoğu zaman daha zor) oyunları temsil ediyor.
- Ölçüm aracı, defterin `recent_entries` listesini her tur boşaltarak okuyor. Simülasyon bu listeyi okumuyor (yalnız arayüz uzunluğunu gösteriyor), bu yüzden sonuçlar etkilenmiyor. Denetçi bunu doğrulayabilir.

## 7. Denetçi yapay zekâ için yönerge

Lütfen şunları yap ve her madde için "katılıyorum / katılmıyorum / emin değilim" ile gerekçe yaz:

1. **Sayıları doğrula.** `ekonomi.txt` ve `ozet-tablo.txt` dosyalarından bu belgedeki türetilmiş oranları (%87, %72, %16, ~70 ruh/nüfuz, %40) yeniden hesapla. Yanlış olanı söyle.
2. **Kodla karşılaştır.** `simulation/actions.rs` (`consecrate_souls_terms`, `action_cost`), `simulation/actions/ascension.rs`, `simulation/economy.rs`, `simulation/rivals.rs` ve `simulation/setup.rs` dosyalarında, bölüm 1'deki kural özetlerinin doğru olup olmadığına bak.
3. **Bot mu, kural mı?** B3 ve B5 için `examples/balance.rs` içindeki `bot_candidates` ve `savings_goal` fonksiyonlarını oku. Bulgu botun karar kurallarından mı, oyun kuralından mı kaynaklanıyor?
4. **Tasarım sorusu.** B2 ve B7 bilinçli tasarım olabilir mi? Bir tanrı strateji oyununda geç oyunda kaynak enflasyonu ve kartopu kabul edilebilir mi? Benzer türdeki oyunlardaki genel yaklaşımlarla karşılaştır (belirli bir oyunu kopyalamayı önermeden).
5. **Eksik ölçüm.** Bu analizin kaçırdığı, ama ekonomiyi anlamak için gerekli olan ölçüm nedir? (Örnek: bağlılık ve dağılma, rakiplerin kendi ekonomileri, tek tek zorluk kaldıraçları.)
6. **Öneri sırası.** Bölüm 5'teki sırayı değiştirir miydin? Neden?

Cevabını aynı başlıklarla, Türkçe ve kısa yaz. Bilmediğin şeyi tahminle doldurma; "kodda göremedim" demek kabul edilir.

## 8. Sonuç: denetim ve uygulama (8 Aralık 2026, Faz 11)

Denetçi yapay zekâ bulgulara ve öneri sırasına katıldı. Uygulananlar ve ölçümler:

1. **Etiket hatası düzeltildi.** Ruh Sunusu nüfuzu artık `SoulConsecration`, keşif harcaması `Exploration`. Düzeltme sırasında ikinci bir hata bulundu: arayüzdeki Kaynak Defteri bütün tanrıların toplamını gösteriyordu. Defter artık oyuncuya ait toplamları ayrıca tutuyor. Kural değişmediği için denge tablosu önce ve sonra birebir aynı.
2. **B5 yanlış çıktı: Yaratım yolu zayıf değil.** Bot keşfi hep ruh rezervi en yüksek evrenden yapıyordu. O evrenin komşuları keşfedilince sonraki keşifler hiçbir şey bulmuyor, harita büyümüyordu. Düzeltilmiş botla Yaratım Dengeli'de %100 (medyan 95 tur), Zor'da %79 kazanıyor; şimdi en hızlı yol. Yan bulgu: rakibin 99–100 nüfuzla tuttuğu evren yalnız kehanetle geri alınamıyor.
3. **B1/B2: Ruh Sunusu birikime bağlandı.** Sabit kur denendi; Sunu ruh yakmayı bırakınca ruh stoğu 150. turda 23 binden 57 bine çıktı. Bu yüzden reddedildi. Uygulanan kural: bedel `max(taban, ruhun %40'ı)`, kazanç `taban kazanç × √(bedel / taban bedel)`. Kur ~70 → ~31 ruh/nüfuz.
4. **B6: Zor düzeyi.** Kaldıraçlar tek tek ölçüldü (yol haritası, Faz 11). Rakip gelir çarpanı 1,3 → 1,15 seçildi. Genel bot %32 → %44 zafer.
5. **Hamle çeşitliliği** ertelendi; gerçek oyundan veri gerekiyor.

Güncel ölçümler: [`olcum-2026-12-08-faz11/`](olcum-2026-12-08-faz11/). Yukarıdaki bölümler, analizin ilk hâlini korumak için değiştirilmedi.
