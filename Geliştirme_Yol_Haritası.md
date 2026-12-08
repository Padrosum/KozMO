# KozMO — Faz 2.2 ve 2.3 Geliştirme Yol Haritası ve Tasarım Taslağı (`Geliştirme_Yol_Haritası.md`)

> **Durum:** `Faz 2.1–2.6, Faz 3.1–3.6, Faz 4–10 tamamlandı` (Faz 3.6 denge ayarı Faz 9–10'da tamamlandı)
> **Kapsam:** **Adım 2.1 (Tüm Markdown Belgelerinin ve Lisans Kayıtlarının KozMO v0.2 ile Senkronizasyonu)**, **Faz 2.2 (Derinleştirilmiş Uygarlık Doktrinleri, Rakip Kültler ve Mezhep Savaşları)**, **Faz 2.3 (Başlangıç Arkeolojisi, Harita Görünüm Katmanları `M` ve Başkent Mühür Geometrisi)** ve **Faz 2.4 (Prosedürel Kozmik Ses / Sentezleyici Geri Bildirimi `V` / `♪ Ses`)** simülasyon çekirdeğine ve arayüze eksiksiz uygulanmış ve birim testleriyle doğrulanmıştır.

---

## Faz 2.2 — Derinleştirilmiş Uygarlık Doktrinleri, Rakip Kültler ve Mezhep Çatışmaları

[`taslak.md` Bölüm 2 & 3](file:///home/padros/AppImages/KozMO/taslak.md#L51-L184) içerisinde vurgulanan *"Bir teknoloji evreninde çok güçlü dinler, bir inanç evreninde ise tanrılara karşı çıkan gelişmiş uygarlıklar bulunabilir"* ve *"İnanç yayılımı, kültler, ayrılıklar ve mezhep savaşları"* vizyonunu simülasyon çekirdeğine (`dominion-sim`) taşımak için planlanan yapı:

### 2.2.1. Veri Modeli (`crates/dominion-sim/src/civilization.rs`)
Her ölümlü uygarlığa (`Civilization`), bulunduğu evren türünden bağımsız olarak sürprizli bir kimlik kazandıran **`CivilizationDoctrine` (Uygarlık Doktrini)** ve **Aktif Kült Durumu** eklenecektir:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CivilizationDoctrine {
    #[default]
    HarmoniousPhilosophers, // Uyumcu Filozoflar: +İstikrar direnci, dengeli ibadet ve bilim
    ZealousTemplars,        // Bağnaz Tapınakçılar: +%25 İbadet Ruhu/Nüfuzu, rakip kültlere sert tepki
    ScientificSkeptics,     // Bilimsel Şüpheciler: +%30 Teknoloji hızı, erken Bilimsel İlahi Kalkan
    WarriorDynasty,         // Savaşçı Hanedan: +%25 Savaş/Ölüm Ruhu, yüksek militarizm
    VoidMystics,            // Hiçlik Mistikleri: Kaos ve Çöküş evrenlerinde istikrar kaybına bağışık, +Öz rezonansı
}
```

### 2.2.2. Rakip Kültler ve Mezhep Savaşları (`crates/dominion-sim/src/simulation.rs`)
1. **Çift Kutuplu İnanç Çatışması:**
   - Bir evrende hem baskın ilahın (`dominant_deity`) hem de ikinci sıradaki rakip ilahın nüfuzu **`%25` eşiğini** aşarsa, o evrendeki uygarlıklar iki farklı ilahın kültüne bölünür (`patron_deity` rekabeti).
2. **Mezhep Savaşı (`ReligiousSchism`):**
    - Farklı `patron_deity`'ye tapan iki uygarlık aynı evrende bulunduğunda evren/tur eşleşmesine göre her 12 turda bir çatışma çözülür.
    - Çatışma çıktığında evrenin **Ruh Havuzu (`soul_reservoir`)** `+18` artar; kazanan ilah `+6` nüfuz, kaybeden ilah `-5` nüfuz alır ve olay evren tarihçesine kaydedilir.
3. **Yeni Oyuncu Etkileşimi / Stratejik Karar:**
   - Sağ denetçide (`Evren` sekmesi) her uygarlığın doktrini (`[Bağnaz Tapınakçılar]`, `[Bilimsel Şüpheciler]` vb.) ve hangi ilahın kültüne bağlı olduğu açıkça gösterilir.
   - `☀ Uygarlığı Aydınlat` ve `Mucize Bahşet` emirleri, rakip külte kapılmış uygarlıkları barışçıl yolla kendi inancınıza döndürür (`patron_deity = Some(PLAYER_DEITY_ID)`).

---

## Faz 2.3 — Zenginleştirilmiş Evren Arkeolojisi, Harita Görünüm Katmanları (`M`) ve SVG Mühürleri

[`taslak.md` Bölüm 3](file:///home/padros/AppImages/KozMO/taslak.md#L177-L184) (*"Oyuncu bir evrene ilk kez girdiğinde bile onun geçmişine dair bir şeyler keşfedebilir"*) ve [`TASARIM.md` Bölüm 5 & 6](file:///home/padros/AppImages/KozMO/TASARIM.md#L140-L170) (*"Haritada tanrısal etkinin kapsamını gösteren görsel katman"*) hedefleri için planlanan yapı:

### 2.3.1. Prosedürel Başlangıç Arkeolojisi (`UniverseHistoryEntry`)
- Evren havuzu oluşturulurken (`SimulationState::generate_universes`), her evrene yalnızca tek satırlık `"Evren kozmik havuzda belirdi"` yerine, **Tur 0 öncesi Kadim Çağ Arkeolojisi** (2–3 geçmiş olay kaydı) üretilir:
  - *Örn:* `"[Kadim Çağ] Solinvictus ile Nyxarion arasında İlk Kırılma Savaşı yaşandı; eski tapınaklar harabeye döndü."`
  - *Örn:* `"[Kadim Çağ] Ölümlü bilginler boyutsal geçidi mühürleyerek Hiçlik sızıntısını durdurdu."`
- Böylece oyuncu yeni keşfettiği bir evrene tıkladığında, o evrenin neden yüksek ruh havuzuna veya neden düşük istikrara sahip olduğunu tarihçesinden okuyabilir.

### 2.3.2. Dörtlü Harita Görünüm Katmanı (`MapOverlayMode` — Kısayol: `M`)
Üst çubuğa ve `M` kısayol tuşuna, 60 evrenlik haritayı stratejik açıdan okumayı kolaylaştıran **4 Harita Görünüm Katmanı** eklenecektir:

| Katman | Kısayol / Buton | Harita Üzerindeki Görsel Davranış |
| :--- | :--- | :--- |
| **1. Standart Kozmos** | `M` (Varsayılan) | Evren türleri, `★ Tam Aidiyet` taçları, uygarlık uyduları ve geçit akışları. |
| **2. İlahi Hâkimiyet & Bloklar** | `M` -> Katman 2 | Her evren düğümü, baskın olan ilahın (Oyuncu veya `#1..#8` Rakip) mühür renginde kalın dış halka ile boyanır; aynı ilaha ait komşu evrenler arasındaki sınır bağları belirginleşir. |
| **3. Ekonomi & Ruh Havuzu** | `M` -> Katman 3 | Evrenlerin etrafında biriken `Ruh Havuzu` (`soul_reservoir`) ve `Öz Zenginliği` (`essence_richness`) büyüklüğüne göre parlayan altın/mor bolluk halkaları gösterilir (Hasat hedeflerini tek bakışta bulmayı sağlar). |
| **4. İstikrar & Tehlike Isı Haritası** | `M` -> Katman 4 | İstikrarı yüksek (`>=%75`) evrenler zümrüt yeşili, tehlikesi yüksek veya çökmekte olan evrenler titreşen kızıl alarm halkalarıyla vurgulanır. |

### 2.3.3. Tanrısal Mühür Geometrisi (`DeitySeal` Harita & Denetçi Entegrasyonu)
- `Tanrılar` sekmesinde seçili rakip ilahın (`#1 Vaelkor` .. `#8 Vespera`) ve oyuncunun kendine özgü geometrik mühür sembolü ([`TASARIM.md` Bölüm 5](file:///home/padros/AppImages/KozMO/TASARIM.md#L140-L155) ve `assets/art/deities/`), o ilahın başkent evreni (en yüksek nüfuzlu kalesi) üzerinde özel bir **Başkent Mühür Tacı** olarak çizilecektir.

---

## Faz 2.4 — Prosedürel Kozmik Ses ve Sentezleyici Geri Bildirimi (`crates/dominion-game/src/audio/mod.rs`)

Harici ses dosyalarına bağımlı olmadan doğrudan Bevy'nin ses altyapısı (`bevy_audio::Decodable`) üzerinde çalışan bellek içi **Prosedürel Çok-Harmonikli Sentezleyici (`CosmicAudioPlugin`)**:
- **9 Prosedürel Kozmik Ses Kategorisi (`CosmicSfxKind`):**
  1. `UiClick`: Obsidyen/kehribar arayüz tıklama tınısı (`528 Hz + 792 Hz`).
  2. `UniverseSelect`: Evren düğümü seçildiğinde çalan sıcak beşli/oktav akoru (`432 Hz + 648 Hz + 864 Hz`).
  3. `ProphecyChime`: Kehanet yayma, aydınlatma ve pakt tekliflerinde yükselen pentatonik arpej (`440 Hz -> 880 Hz`).
  4. `SoulHarvest`: Ruh hasadı ve kozmik öz çıkarımında derin frekans süzülmesi (`396 Hz -> 220 Hz`).
  5. `MiracleChord`: Mucize, yaşam tohumlama, gerçeklik onarımı ve ilahi güç açılışında 5 sesli majör-9 koro akoru.
  6. `DivineStrike`: Rakip vurma, kutsal savaş ve mühürlemede düşük frekanslı kozmik gök gürültüsü darbesi (`185 Hz -> 65 Hz`).
  7. `GatewayPulse`: Kozmik geçit açma/kapatma ve keşifte boyutsal yukarı yönlü frekans dalgası.
  8. `CosmicEventAlert`: Rastgele kozmik olaylar, ikilemler ve eğitici görev tamamlanmalarında çift tonlu astral tapınak çanı.
  9. `VictoryFanfare`: Üç zafer yolundan birine ulaşıldığında çalan 5 notalı yükseliş fanfarı.
- **Kontrol:** Üst çubuktaki **`♪ Ses`** butonu, Ana Menü Ayarları veya **`[V]`** klavye kısayolu ile anında açılıp kapatılabilir.

---

## Uygulama ve Doğrulama Planı (`AGENTS.md` Kuralları)

1. **Kayıt Uyumluluğu (`#[serde(default)]`):** Yeni eklenen tüm alanlar (`CivilizationDoctrine` vb.) `#[serde(default)]` ile işaretlenerek mevcut `v1` ve `v2` kayıt dosyalarının sorunsuz yüklenmesi korunmuştur.
2. **Determinizm ve Testler:** `dominion-sim` Bevy'den tamamen bağımsız kalmış; yeni doktrin, mezhep çatışması, arkeoloji ve prosedürel ses sentezleyici mekanikleri için birim/entegrasyon testleri eklenmiştir.
3. **Kalite Kontrolü:** Son doğrulamada `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` ve `cargo test --workspace` başarıyla tamamlanmıştır (14 test).

---

## Faz 2.5 — Simülasyon sorumluluklarını modüllere ayırma (Faz 3.2'de tamamlandı)

- Tur fazlarının sırası sözleşme olarak belgelenmiştir: evren/uygarlık evrimi → ekonomi → kozmik olaylar → rakip kararları → diplomasi → sonuç değerlendirmesi.
- Diplomasi süresi güncellemesi ve zafer/yenilgi değerlendirmesi `crates/dominion-sim/src/simulation/endgame.rs` alt modülüne taşınmıştır.
- Pakt ve mühür haraç gelirinin saf hesabı `crates/dominion-sim/src/simulation/economy.rs` alt modülüne ayrılmıştır. Faz 3.2 ile kalan fazlar ve eylemler de ayrıldı (bkz. `TASARIM.md` Bölüm 14).
- Bu düzenleme oyun kuralı veya kayıt biçimi değiştirmez. Modüllere ayırırken deterministik tekrar oynatma ve kayıt/yükleme testleri korunur.

## Faz 2.6 — Harita görsel cilası

- Sabit ve deterministik yıldız alanı, yumuşak parıltı varyasyonu ve seyrek parlak yıldız işaretleri eklendi.
- Siyah boşluk hissini azaltan şeffaf nebula arka planı eklendi; tema zemin rengi saydam alanlardan görünmeye devam eder. Kaynak SVG ve üretilmiş PNG lisans envanterine kaydedildi.
- Keşfedilmiş evrenlere düşük yoğunluklu tür/hâkimiyet aurası; uygarlık uydularına ince yörünge izleri eklendi. Seçili düğüm artık pusula işaretli çift halkayla vurgulanır.
- Açık geçitlerdeki akış parçacıkları kısa bir dizi halinde çizilir ve simülasyon duraklatıldığında hareket etmez.
- Bu görsel güncelleme simülasyon kurallarını, kayıt şemasını veya keşif bilgisinin gizliliğini değiştirmez.

---

## Faz 3 — Mühendislik sağlamlaştırması ve denge verisi (5 Aralık 2026)

| Adım | İş | Durum |
| :--- | :--- | :--- |
| 3.1 | `tests/golden_replay_tests.rs`: üç senaryolu 150 turluk oturumun parmak izi, kayıt ortasında yeniden oynatma ve kaynak/istikrar değişmezleri | ✅ |
| 3.2 | `simulation.rs` faz ve sorumluluk modüllerine; `execute_action` eylem ailelerine bölündü (parmak izleri değişmedi) | ✅ |
| 3.3 | `ui/mod.rs` tema, bileşen, yerleşim, eylem, HUD, denetçi, katman ve ipucu modüllerine bölündü | ✅ |
| 3.4 | Platform kayıt dizini (`KOZMO_SAVE_DIR` ile geçersiz kılınabilir), 10 turda bir otomatik kayıt (`Shift+F9`), v0.2 `./saves` okuma desteği; kayıt biçimi aynı | ✅ |
| 3.5 | `cargo run --release -p dominion-sim --example balance` başsız denge aracı | ✅ |
| 3.6 | Denge ayarı | ✅ Faz 9'da yapıldı (A, B ve C birlikte) |

### 3.5 Denge raporu (100 seed, en çok 600 tur, senaryo modu)

```text
KozMO balance: 100 seeds x 600 max turns, scenario mode, 3 actions/turn for bot
difficulty   policy     dom% trans% creat% defeat% ongoing% med.turn   act/t    dom   full  rival  us/turn     runs
story        passive     0.0    0.0    0.0   100.0      0.0       83    0.00    0.0    0.0   16.4     22.4      100
story        bot        22.0   70.0    3.0     5.0      0.0       65    2.07   31.9   29.9    9.6     22.3      100
balanced     passive     0.0    0.0    0.0   100.0      0.0       85    0.00    0.0    0.0   16.3     22.5      100
balanced     bot        46.0   53.0    1.0     0.0      0.0       43    2.73   39.9   34.6    7.0     21.2      100
grandmaster  passive     0.0    0.0    0.0   100.0      0.0       83    0.00    0.0    0.0   16.3     22.6      100
grandmaster  bot        16.0   75.0    2.0     7.0      0.0       64    2.07   32.9   30.7    8.8     22.8      100

dom/full = player's dominated / full-allegiance universes at the end; rival = strongest rival's dominated universes; us/turn = step_tick cost only.
```

`passive` oyuncu hiç eylem yapmaz; `bot` öncelik listesiyle tur başına en çok 3 eylem yapan basit, açgözlü bir sezgisel oyuncudur. 1x hızda bir tur 1 saniyedir.

**Bulgular**
1. **Zorluk kazanma oranını değiştirmiyor.** Zorluk yalnızca başlangıç kaynaklarını etkiliyor (oyuncu 420/300/220 Ruh, rakipler ×0,85/1,0/1,35). Tek seferlik bu fark birkaç turda eriyor: basit bot üç seviyede de %93–100 kazanıyor. Story ile Balanced arasındaki tur farkı botun öncelik sırasından kaynaklanıyor; fazla başlangıç kaynağı botu erken güç açmaya ve Aşkınlık yoluna itiyor.
2. **Oyun çok kısa.** Basit bot medyan 43–65 turda kazanıyor; bu 1x hızda yaklaşık bir dakika oyun saati demek. Hiçbir şey yapmayan oyuncu ise yaklaşık 85. turda yenilgiye düşüyor.
3. **Yaratım yolu neredeyse hiç kazanılmıyor (%1–3).** Bot bu yolu bilinçli kovalamadığı için bu henüz bir denge kanıtı değil; önce Yaratım odaklı bir bot politikasıyla ölçülmeli.
4. **Simülasyon maliyeti düşük:** `step_tick` başına ~22 µs (60 evren, 9 tanrı).

**3.6 için öneriler (her biri oyun kuralını değiştirir; onay ve yeni golden parmak izi gerektirir)**
- **A — Kalıcı zorluk:** Zorluk, başlangıç bağışı yerine rakiplerin tur başı gelirine ve karar sıklığına kalıcı çarpan olarak uygulansın.
- **B — Zafer eşiklerini/tempoyu yükseltmek:** Botun medyan zafer turu hedef aralığa (ör. Normal'de 150–250 tur) çekilsin.
- **C — Yaratım yolunu ölçmek:** Denge aracına Yaratım odaklı bir politika eklenip yolun ulaşılabilirliği doğrulansın (kural değiştirmez).

---

## Faz 4 — Panteon ve görsel kimlik (5 Aralık 2026)

| Adım | İş | Durum |
| :--- | :--- | :--- |
| 4.1 | `dominion-content::pantheon` dokuz tanrının efsanesi (unvan, alan, mizaç, köken, kutsal söz) ve mühür geometrisi; `dominion-sim::signature` arketipe özgü İmza Mucizeleri (bedel, hedef türü, bekleme). Rakip yapay zekâ mucizesini arketipine uygun hedefe uygular. | ✅ |
| 4.2 | `dominion-game::art`: SDF tabanlı yazılımsal çizici; mühürler, mucize ikonları ve domain-warp fBm nebula açılışta koddan üretilir. Başkent mühürleri haritada sprite olarak süzülür. | ✅ |
| 4.3 | "Obsidyen Cam" arayüzü: yarı saydam yüzen paneller, yuvarlak köşeler, hap kaynak kartları; Panteon kartı, mühürlü tanrı çipleri, üst çubukta oyuncu mührü, `✧ İmza Mucizesi` düğmesi. | ✅ |

**Bilinçli kural değişikliği:** İmza mucizeleri yeni bir eylem ve rakip davranışıdır; golden parmak izleri yeniden kaydedildi ve senaryolu oturum oyuncunun mucizesini de kullanıyor. `Deity::signature_ready_tick` `#[serde(default)]` ile eklendi; v2 kayıtları yüklenmeye devam eder (`tests/pantheon_tests.rs`).

**Denge (100 seed, bot artık imza mucizesini de kullanıyor):**

```text
KozMO balance: 100 seeds x 600 max turns, scenario mode, 3 actions/turn for bot
difficulty   policy     dom% trans% creat% defeat% ongoing% med.turn   act/t    dom   full  rival  us/turn     runs
story        passive     0.0    0.0    0.0   100.0      0.0       81    0.00    0.0    0.0   16.7     22.3      100
story        bot        21.0   71.0    0.0     8.0      0.0       63    2.08   32.1   29.6    9.6     22.6      100
balanced     passive     0.0    0.0    0.0   100.0      0.0       80    0.00    0.0    0.0   16.2     22.5      100
balanced     bot        56.0   42.0    2.0     0.0      0.0       42    2.73   40.0   34.3    6.8     21.1      100
grandmaster  passive     0.0    0.0    0.0   100.0      0.0       81    0.00    0.0    0.0   16.6     22.7      100
grandmaster  bot        20.0   65.0    4.0    11.0      0.0       64    2.09   31.7   29.5    9.2     22.8      100

dom/full = player's dominated / full-allegiance universes at the end; rival = strongest rival's dominated universes; us/turn = step_tick cost only.
```

Rakiplerin Zor seviyede oyuncuyu yenme oranı %7'den %11'e çıktı; Faz 3 bulguları (zorluk etkisiz, oyun kısa) sürüyor ve 3.6 önerileri hâlâ onay bekliyor.

**Geliştirici seçenekleri:** `KOZMO_SKIP_MENU=1`, `KOZMO_TAB=deities`, `KOZMO_TICKS=N`, `KOZMO_UI_SCALE=0.85`; `KOZMO_ART_PREVIEW=dizin cargo test -p dominion-game art_preview` üretilen görsellerin PNG önizlemesini yazar.

---

## Faz 5 — "Usturlap" arayüzü ve yerel çözünürlük (5 Aralık 2026)

Alihan'ın isteği: arayüzü tamamen yenile ve farklı bir tasarım diline geç; Wiki ve açıklama yazıları okunmayacak kadar küçük; genel kalite artışı; yerel 1080p, 2K ve 4K desteği.

| Adım | İş | Durum |
| :--- | :--- | :--- |
| 5.1 | `display.rs`: 1080p tasarım tuvali (`resolution_scale` = min(yükseklik/1080, genişlik/1600)); `UiScale` ve harita kamerası (`ScalingMode::AutoMin`) aynı kuralla ölçeklenir. Kenarsız tam ekran varsayılan; Pencere / Kenarsız / Özel tam ekran (`F11`), yazı boyutu %90–150, harita ışıması (HDR + Bloom); `settings.json` ile kalıcı. | ✅ |
| 5.2 | "Usturlap" tasarım dili: yeni palet, tip ölçeği (gövde 14,5 px; eskisi 9–11 px), gradyanlı ve gölgeli yüzen paneller, harf aralıklı kazınmış bölüm başlıkları, kaynak kutucukları, segmentli hız ve sekme denetimleri, esnek düğme ızgarası (`BtnW`). Ana menü, olay günlüğü, Panteon kartı ve sonuç penceresi yeniden çizildi. | ✅ |
| 5.3 | Okuma kalitesi: kaydırılabilir okuma alanı (Panteon kartı dahil), panel üstünde tekerlek harita zoom'unu engeller, imleci izleyen 0,55 sn ipucu kutusu, eski `=== BAŞLIK ===` satırları ◆ başlığa dönüşür, sayfa başına 10 evren, ikilem düğmeleri yalnız ikilem varken görünür. | ✅ |
| 5.4 | Kalite: harita yazıları 2× süper örneklemeyle keskin, gizmo çizgileri çözünürlükle kalınlaşır, mühür/ikon/nebula dokuları 256/128/1024 px. | ✅ |

Oyun kuralı ve kayıt biçimi değişmedi. Geliştirici seçenekleri: `KOZMO_WINDOW=windowed|borderless|fullscreen`, `KOZMO_UI_SCALE`, `KOZMO_OVERLAY=N`, `KOZMO_THEME=N`.

---

## Faz 6 — Tanrı toprakları ve sınır belirteçleri (7 Aralık 2026)

Alihan'ın isteği: bizim evrenler için özel bir harita belirteci ve genel olarak tanrılara ait evrenler için sınır belirteci.

* `art::territory`: Her baskın evren 82 birimlik bir alan talep eder; aynı tanrının alanları birleşir, farklı tanrılar arasında sınır en yakın evrenlere eşit uzaklık çizgisinden geçer. Sınıra doğru koyulaşan dolgu ve kenar çizgisi 1400 px dokuya çizilir; yalnız sahiplik değişince yeniden çizilir.
* Oyuncu toprağı ayrı katmanda: altın tonlu çift sınır, yavaş nabız. Başkent dışındaki her oyuncu evreninde küçük mühür rozeti (Tam Aidiyet'te büyük).
* Keşfedilmemiş rakip toprakları gizli kalır. Oyun kuralı ve kayıt biçimi değişmedi.
* Geliştirme derlemesinde `KOZMO_GRANT=N` oyuncuya en yakın N keşfedilmiş evreni verir (sınırları önizlemek için).

---

### Onay Durumu
- [x] **Faz 2.1, 2.2, 2.3 & 2.4 Onayı:** `ONAYLANDI VE OYUN İÇİNE TAMAMEN UYGULANDI`

## Faz 7 — "Taş Oyma" tasarım dili ve tanrı renkleri (7 Aralık 2026)

- Alihan'ın isteği: sınır renkleri her tanrı için özel ve uyumlu olsun; sınırlar çok soluk; uzaklaşınca kare haritanın arkasında siyahlık görünüyor; tasarım dili "AI slop" duruyor, internetten bir anti-slop reposu bulunup en baştan uygulansın.
- Kural seti: [miqdadbadjuber/anti-slop](https://github.com/miqdadbadjuber/anti-slop) (`antislop.md`, R-01..R-40). Yön: `DESIGN.md` ("Taş Oyma", dial ENERGY 2 / RHYTHM 2 / MOTION 1).
- Arayüz: düz opak bazalt paneller; gradyan, bulanıklık ve panel gölgesi kaldırıldı (gölge yalnız ipucu, sonuç penceresi ve ana menüde). Köşe yarıçapı 2 px. Tek vurgu okru; anlam renkleri yosun (kazanç) ve tuğla (tehlike). Başlıklar normal yazım, harf aralığı yok; çift oyma çizgi kimlik motifi. Süs ikonları (★ ✦ ✧ ⚡, düğme okları) ve metindeki uzun tireler kaldırıldı; büyük harfli ipucu başlıkları cümle düzenine çevrildi. Temalar: Bazalt, Obsidyen, Kil, Kireçtaşı.
- Tanrı renkleri: `art::DEITY_PALETTE`, mineral boyaları; harita, mühürler ve topraklar tek kaynaktan okur (eski kayıtlardaki renk kodları yok sayılır).
- Sınırlar: dolgu %12 ile %30 arası, kenara doğru koyulaşır; sınır çizgisi tam opak ve tanrının kendi renginde; oyuncuya ikinci iç çizgi.
- Gökyüzü: bulutsu kenarı yuvarlak ve yumuşak sönüyor; arkasında 14 000 birimlik uzak gök katmanı ve uzak yıldızlar; en uzak yakınlaştırma 2.2.
- Altın kayıt parmak izleri yenilendi: yalnız kayıt çıktısı (renk kodları, bir mesajın noktalaması) değişti; bu iki dosya geri alınınca eski değerler geçiyor, yani oyun kuralları aynı.
- Geliştirici: `KOZMO_ZOOM=F` (açılıştan kısa süre sonra kamerayı o yakınlaştırmaya getirir).

## Faz 8: v0.3.0 sürümü, videolar ve README (7 Aralık 2026)

- v0.3.0 Linux, Windows ve macOS paketleri CI ile yayınlandı; sürüm notları `docs/surum-notlari/v0.3.0.md`. Paketler `assets/` klasörünü çalıştırılabilir dosyanın yanında da arar.
- Kayıt modu `KOZMO_DEMO=trailer|gameplay` (`ui/demo.rs`): görünür halka imleç gerçek düğmelere `Activate` gönderir, açıklama kartları gösterir, uyarlanabilir bir oyuncu evren kazanmaya ve savunmaya çalışır. Sonsuz Havuz senaryosunda başlar ki bir yenilgi kaydı kesmesin; işletim sistemi imleci gizlenir.
- README videoları: 4 dakikalık oynanış kaydı (yalnız oyun sesi, gpu-screen-recorder) ve bu kayıttan kesilmiş 70 saniyelik fragman; ikisi de v0.3.0 sürüm sayfasında. README baştan yazıldı (indirme tablosu, oyun döngüsü, videolar, geliştirici seçenekleri).
- Gözlem: oynanış kaydında rakipler oyuncunun evrenlerini hızla geri alıyor; Faz 3.6 denge önerileriyle birlikte değerlendirilecek.

## Faz 9: Denge ve oyuncu geri bildirimi (7 Aralık 2026)

Alihan'ın isteği: "Denge getir oyuna, tüm denge mekaniklerini araştır ve çöz. Geri bildirim ekle." Faz 3.6 önerileri A (kalıcı zorluk), B (tempo) ve C (Yaratım yolunu ölçmek) birlikte uygulandı.

### Ölçüm yöntemi

Denge aracı (`crates/dominion-sim/examples/balance.rs`) genişletildi:
- Her zafer yoluna odaklı botlar: `--policy dom|trans|creat|paths|all`.
- Botlar kaynakları biriktirir: tur başına ilk `--reserve-after` eylemden sonra yalnız bir sonraki hedefin (güç, ritüel) karşılayabileceği kadar harcar. Oyunda tur başına eylem sınırı yok; usta oyuncuyu `--actions 6 --reserve-after 2` temsil eder.
- Yenilgi nedeni (rakip aşkınlığı / rakip hâkimiyeti / yok olma), ilk rakip ritüelinin turu ve `--trace SEED` ile tur tur ekonomi izi.

### Bulunan sorunlar (eski kurallar)

1. Zorluk yalnız başlangıç bağışıydı; Kolay, Normal'den zordu (bot Kolay'da 62., Normal'de 43. turda kazanıyordu).
2. Tempo çok hızlı: 15 gücün hepsi 45–60 turda açılıyordu; Aşkınlık 44, Yaratım 51–61. turda bitiyordu.
3. Büyüme sınırsızdı: her yeni evren bir sonrakini kolaylaştırıyordu (Normal'de 68 turda 40 evren, tur başı 1500 ruh).
4. Hâkimiyet yolu takılıyordu (botların %30'u 600 turda bitiremiyordu), Yaratım'ın düşük oranı ise kurala değil eski botun önceliklerine bağlıydı.
5. Pasif oyuncu her zorlukta aynı turda (~81) aynı nedenle kaybediyordu: bir rakip ritüeli 28 turda tamamlıyordu.

### Yeni kurallar

| Kural | Değer | Etki |
| :--- | :--- | :--- |
| Güç fiyatı artışı (`POWER_COST_GROWTH_PERCENT`) | Açılan her güç için %20 | 15 güç bir açılış koşusu değil, uzun vadeli hedef |
| Ritüel beklemesi (`TRANSCENDENCE_STEP_COOLDOWN`) | Aşamalar arası 12 tur | Ritüel en az 108 tur sürer; sabotaja zaman kalır (oyuncu ve rakipler için aynı) |
| Ritüel öz maliyeti | 60 + 8 × aşama (eskiden 100 + 12 × aşama) | Bekleme eklendiği için öz darboğazı gevşetildi |
| Yayılma bedeli (`EXPANSION_COST_PERCENT_PER_UNIVERSE`) | Hâkim olunan her evren için +%25 | Yalnız hâkim olunmayan evrene uzanan Kehanet, Rakip Vur, İsyan, Aydınlatma |
| Dağılma (`overextension_yield_mult`) | İlk 10 evren tam verim; fazlası `x / (1 + x/4)` evren sayılır | Toplam gelir her evrenle artar ama yavaşlar (ilk sürümde 11. evren geliri düşürüyordu; testle yakalandı ve düzeltildi) |
| Mühürleme maliyeti | 600 Ruh, 280 Nüfuz, 150 Öz (eskiden 320/150/80) | Hâkimiyet'in 5 mühürü gerçek yatırım |
| Zafer eşikleri | Hâkimiyet 38 evren (eskiden 35), Yaratım 17 evren (eskiden 15) | |
| Kalıcı zorluk | Rakip geliri ×0,7 / ×1,0 / ×1,3; her 6 turda 2 / 3 / 4 karar; bilinçli hedef seçme olasılığı %30 / %55 / %80 | Kolay, Normal, Zor |
| Rakip hedeflemesi | Bilinçli seçimde önce tehlikedeki kendi evrenini savunur, yoksa en çok nüfuzu olduğu yabancı evrene yönelir | Rastgele draw çekmez |

### Sonuç (100 tohum, en çok 600 tur, usta bot: `--actions 6 --reserve-after 2`)

| Zorluk | Pasif oyuncu yenilgi turu | Hâkimiyet botu | Aşkınlık botu | Yaratım botu | Genel bot |
| :--- | ---: | :--- | :--- | :--- | :--- |
| Kolay | 195 | %100, 112. tur | %100, 149. tur | %52, 96. tur (%48 bitmedi) | %100, 119. tur |
| Normal | 175 | %100, 128. tur | %100, 159. tur | %61, 129. tur (%38 bitmedi) | %100, 136. tur |
| Zor | 170 | %64 (%35 yenilgi) | %43 (%41 yenilgi) | %29 (%28 yenilgi) | %44 (%38 yenilgi) |

Eski kurallarla Normal'de genel bot 43. turda kazanıyor, pasif oyuncu 80. turda kaybediyordu. Yaratım botunun bitiremediği oyunlar botun yeterince yayılmamasından kaynaklanıyor (oyunun sonunda ~17 evreni var); gerçek oyuncu için alt sınır olarak okunmalı.

### Oyuncu geri bildirimi

- **"Bu tur" sütunu** (olay günlüğünün sağı): turun evren sayısı, kazanılan evrenler, kaybedilen evrenler ve kime geçtikleri, tur geliri, dağılma verimi, yayılma bedeli ve en acil tehdit. Kayıp ya da acil tehdit (tehlikedeki evren, %50'yi geçmiş rakip ritüeli) varsa kırmızı.
- **Zafer sekmesi:** "Tehditler" (rakip ritüelleri ve en erken bitiş turu, tehlikedeki evrenler) ve "Büyümenin bedeli" (verim, yayılma bedeli, sonraki güç fiyatı) bölümleri; ritüel satırında bekleme süresi.
- **Olaylar:** evren kaybında "Evren Kaybedildi" (yeni sahibiyle), bir evren tehlikeye girdiğinde bir kez "Evren Tehlikede".
- **Maliyetler:** düğme ipuçları ve kaynak kontrolü yayılma bedelini, Güçler sekmesi artan güç fiyatını gösterir.
- Simülasyonda `SimulationState::player_threats()` ve `last_turn_report`; rastgele sayı çekmezler (denge ölçümü geri bildirim eklenmeden önceki sonuçlarla birebir aynı çıktı).

### Doğrulama

- `tests/balance_rules_tests.rs` (6 yeni test): güç fiyatı artışı, ritüel beklemesi, yayılma bedeli, dağılmanın toplam geliri hiç düşürmemesi, zorluğun sıralı ve kalıcı olması, tur raporunun 150 turluk pasif oyunda her kazanç ve kaybı doğru yazması.
- Altın parmak izleri bilinçli kural değişikliği nedeniyle yeniden kaydedildi; toplam 49 test, clippy temiz.
- Arayüz, kullanıcının ekranında açılmadan görünmez bir Weston oturumunda (`--backend=headless`) `KOZMO_SCREENSHOT` ve `KOZMO_MUTE` geliştirici seçenekleriyle görüntülenip denetlendi.

### Açık kalanlar

- Ruh geç oyunda birikip değersizleşiyor (yüz binler), nüfuz kıt kalıyor. Bir ruh→nüfuz dönüşümü bunu çözer ama yayılma frenini delmemesi için kendi ayarını ister. → **Faz 10'da `ConsecrateSouls` (Ruh Sunusu) ile çözüldü.**
- Zor seviyede kayıpların neredeyse tamamı rakip aşkınlığından geliyor; rakip hâkimiyetiyle yenilgi pratikte yok. → **Faz 10'da fetihçi rakip stratejisi ve `Threat::RivalDominion` ile çözüldü.**

---

## Faz 10: Ruh Sunusu, rakip hâkimiyeti ve modül bölünmesi (7 Aralık 2026)

Faz 9'dan kalan iki denge açığı çözüldü ve en büyük iki sunum modülü (`map/mod.rs`, `ui/layout.rs`) odaklı alt modüllere bölündü.

### Denge ve yeni kurallar

| Kural | Değer | Etki |
| :--- | :--- | :--- |
| Ruh Sunusu (`DivineAction::ConsecrateSouls`) | Bedel `(500 + 150 × evren) × (1 + 0,25 × kullanım)` Ruh; kazanç `45 + 6 × ilk 10 evren + 3 × fazlası` Nüfuz; bekleme 5 tur | Geç oyunda biriken ruh fazlasını anlamlı Nüfuza dönüştürür, yayılma frenini delmez (`Deity::consecrate_ready_tick` ve `consecrate_count` `#[serde(default)]` ile v2 uyumlu) |
| Fetihçi rakip stratejisi (`DeityArchetype::prefers_dominion`) | Vaelkor (`Conqueror`) ve Solinvictus (`Zealot`) Aşkınlık yerine Hâkimiyet odaklı oynar; 8 güçten sonra fethe odaklanır, geçit komşularına genişler | Haritada organik, bütünleşik rakip imparatorluklar oluşur |
| Rakipler arası mühürleme ve sabotaj | 40. turdan sonra güçlü rakipler zayıflayan diğer rakipleri mühürleyebilir (oyuncu asla doğrudan mühürlenmez); `Schemer` Normal/Zor'da %80+ rakip ritüelini seyrek (36 turda bir) sabote eder | Yalnız Aşkınlık değil, rakip Hâkimiyeti de gerçek bir yenilgi tehdidi olur |
| Yükselen hegemon temposu | `prefers_dominion` rakipler büyüyünce karar turunda tam bedelini ödeyerek ek emir verebilir (Zor: 12+ evrende 2, 18+ evrende 3; Normal: 14+ evrende 2; Kolay: 18+ evrende 2) | Elinde birikmiş on binlerce nüfuzla 20 evrende takılmayı önler |
| Rakip hâkimiyeti tehdidi (`Threat::RivalDominion`) | 18+ evrende Zafer/Tehditler ve "Bu tur" sütununda uyarı; 26+ evrende kırmızı acil uyarı | Oyuncu büyüyen hegemonu zamanında görüp karşılık verebilir |

### Denge sonucu (100 tohum, en çok 600 tur, usta bot: `--actions 6 --reserve-after 2`)

| Zorluk | Pasif yenilgi (Aşkınlık / Hâkimiyet) | Hâkimiyet botu | Aşkınlık botu | Genel bot |
| :--- | :--- | :--- | :--- | :--- |
| Kolay | %90, 214. tur (58 / 32) | %100, 92. tur | %100 (%80 Aşk., %20 Hâk.), 136. tur | %100, 109. tur |
| Normal | %95, 202. tur (70 / 25) | %100, 129. tur | %98 (%80 Aşk., %18 Hâk.), 145. tur | %99, 143. tur |
| Zor | %100, 172. tur (60 / 40) | %63 zafer / %35 yenilgi (19 / 16) | %21 zafer / %60 yenilgi (28 / 32) | %23 zafer / %57 yenilgi (29 / 28) |

Eski kurallarda Zor seviyede rakip hâkimiyeti yenilgileri `0/100` iken artık tüm zorluk ve politikalarda Aşkınlık ile Hâkimiyet dengeli çift tehdit oluşturuyor; Normal'de yayılma hızı korunuyor (Hâkimiyet 128 → 129 tur).

### Arayüz, modül temizliği ve doğrulama

- **Arayüz ve rehber:** Zafer sekmesine "Ruh Sunusu (Ruh -> Nüfuz)" düğmesi ve "Büyümenin bedeli" satırı eklendi; mühürleme düğme/ipucu/Wiki etiketlerindeki eski `320R 150N 80Ö` metni güncel `600R 280N 150Ö` ile eşitlendi; `Threat::RivalDominion` "Bu tur" ve "Zafer → Tehditler" alanlarına bağlandı.
- **Modül bölünmesi:** `map/mod.rs` (1723 → 88 satır; `camera`, `gizmos`, `labels`, `territories`, `vfx`) ve `ui/layout.rs` (1349 satır → `ui/layout/{mod,inspector_tabs,main_menu,widgets}.rs`) davranış korunarak bölündü.
- **Doğrulama:** 3 yeni denge testi (`consecrate_souls`, `rival_dominion_threat`, `rivals_never_seal_the_player`), güncellenmiş golden parmak izleri (52 test), `cargo fmt` ve `cargo clippy --workspace --all-targets -- -D warnings` temiz.

## Faz 11: Ekonomi analizi, defter düzeltmeleri ve denge ayarı (8 Aralık 2026)

Kaynak: [`docs/denge/ekonomi-denge-analizi-2026-12-08.md`](docs/denge/ekonomi-denge-analizi-2026-12-08.md). Analiz ikinci bir yapay zekâ tarafından denetlendi ve öneri sırası onaylandı. Ölçümler: `docs/denge/olcum-2026-12-08-faz11/`.

| Değişiklik | Tür | Etki |
|---|---|---|
| Ruh Sunusu nüfuzu kendi defter kaynağında (`SoulConsecration`); keşif harcaması `Exploration` kaleminde | Defter | Önceden "Tanrısal Hasat" ve "Geçit İşlemleri" şişiyordu |
| Defter oyuncuya ait toplamları ayrıca tutar (`player_by_*`) | Arayüz hatası | Kaynak Defteri paneli bütün tanrıların toplamını oyuncununmuş gibi gösteriyordu |
| Denge botu keşfi, keşfedilmemiş komşusu olan evrenden yapar | Ölçüm aracı | Yaratım "tıkanması" bottan kaynaklanıyordu: Dengeli %40 → %100 |
| Ruh Sunusu: bedel `max(500 + 150 × evren, ruhun %40'ı)`, kazanç `taban × √(bedel / taban bedel)`; kullanım sayısı artık bedeli etkilemiyor | Kural | Kur ~70 → ~31 ruh/nüfuz; Sunu nüfuzu 1,5 bin → 2,8 bin |
| Zor: rakip gelir çarpanı 1,3 → 1,15 | Kural | Zor genel bot %32 → %44 zafer, yenilgi %40 → %28 |

### Denge sonucu (100 tohum, `--actions 6 --reserve-after 2`)

| Zorluk | Genel bot | Hâkimiyet | Aşkınlık | Yaratım | Pasif yenilgi |
|---|---|---|---|---|---|
| Hikâye | %100 (102. tur) | %100 (85) | %100 (130) | %100 (88) | %90 |
| Dengeli | %95 (136) | %100 (121) | %96 (141) | %100 (95) | %98 |
| Zor | %44 (234) | %76 (199) | %43 (240) | %79 (169) | %100 |

### Sonradan çözülenler (aynı gün)

- **Yaratım eşiği 17 → 27:** 17 evrene 60–90. turda ulaşılıyordu, zaferi ağacın üç gücü belirliyordu. 27'de iki koşul da bağlayıcı: Dengeli medyanı 95 → 118 tur (Hâkimiyet 121), Zor 169 → 195 (Hâkimiyet 199), kazanma oranları korunuyor.
- **"Nüfuz 100'de doyuyor" yanlıştı:** Toplam 160'ı aşınca nüfuz normalize ediliyor. Test: kehanet, 100'deki bir rakibi en çok 5 seferde geçiyor.
- **Hikâye bilinçli olarak değişmedi:** Rakip gelirini 1,0'a çıkarmak dahil hiçbir kaldıraç usta botların %100'ünü değiştirmedi. Usta oyuncunun Hikâye'de kazanması bu düzeyin amacına uygun; pasif oyuncu yine %90 kaybediyor.
- **Hamle kullanımı sayacı:** Oyuncunun başarılı hamleleri Türkçe adlarıyla sayılıyor, kayıtta saklanıyor (yalnız yerel) ve Zafer sekmesinde en sık 8 hamle gösteriliyor. Hamle çeşitliliği kararı gerçek oyun verisiyle verilecek.
- **Arka plan müziği "Kozmik Sükûnet":** `audio/music.rs`. Kodun içinde bestelenmiş 128 saniyelik kesintisiz döngü: Re minör/Dor akor dizisi, nefes alan pad, bas, FM çan melodisi, kozmik rüzgâr ve stereo yankı. Açılışta ayrı bir iş parçacığında render ediliyor (release'te ~2,4 sn), 4 sn'de yükseliyor, efektlerin altında duruyor. `B` ya da menüden açılıp kapanıyor. Telifsiz: örnek ses ya da kayıt yok. Dışa aktarma: `KOZMO_MUSIC_WAV=yol.wav cargo test -p dominion-game --release music_export -- --ignored`.

### Açık kalanlar

- **Hamle çeşitliliği:** Sayaçtan gelecek gerçek oyun verisi bekleniyor.
- **Ruh yine birikiyor:** Sunu birikimi her seferinde eritse de stok gelirle orantılı bir dengede kalıyor (Dengeli'de 150. turda ~27 bin).
