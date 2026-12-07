# KozMO tasarım yönü: "Taş Oyma"

Bu dosya arayüzün yönünü tanımlar. Arayüz işi önce bunu okur, sonra
[anti-slop](https://github.com/miqdadbadjuber/anti-slop) kurallarını süzgeç olarak uygular.

> Yön, proje sahibinin verdiği serbestlikle Asya (yapay zekâ) tarafından yazıldı. Yapay zekânın kendi
> zevki varsayılan "AI slop"a kayabilir; sahip bu dosyayı değiştirdiğinde onun sözü geçerlidir.

**Tasarım okuması:** Tek ekranlı tanrı/strateji oyunu arayüzü; Türkçe oynayan, uzun metin okuyan
oyuncu için; neolitik taş oyma diliyle. Dial: ENERGY 2 / RHYTHM 2 / MOTION 1.

## Kimlik

Oyuncu, evrenlerin üstünde ilk kez uyanan bir tanrı. Arayüz bu tanrının "taş tableti": tarih
öncesi dikilitaşlara kazınmış hayvan kabartmaları ve gök işaretleri gibi, kalıcı, sade, elle
oyulmuş hissi vermeli. Parlak teknoloji paneli değil.

## Kararlar ve gerekçeleri

| Karar | Gerekçe (tek satır) |
| :--- | :--- |
| Koyu zemin | Harita bir gece göğü; açık arayüz yıldızları ve evren renklerini öldürür. |
| Bazalt yüzeyler `#17140F` / `#201B15` / `#2B241C` | Sıcak, mor olmayan koyu taş; haritadaki soğuk gökten ayrışır. |
| Kemik yazı `#ECE3D2`, ikincil `#B9AD97` | Kazınmış taşta açık kemik rengi; bazalt üstünde WCAG AA'yı geçer. |
| Tek vurgu: aşı boyası okru `#D49A45` | Seçili durum, aktif sekme ve oyuncunun kendisi için; başka yerde kullanılmaz. |
| Anlam renkleri: tuğla `#C9533F` (tehlike/kilit), yosun `#8FAE74` (kazanç) | Durum bildirir, süsleme yapmaz. |
| Düz, opak paneller; gradyan, bulanıklık, gölge yok | Taş tablet düzdür; panel hiyerarşisi kenar çizgisi ve aralıkla kurulur. |
| Gölge yalnız üstte açılan katmanlarda (ipucu, sonuç penceresi, ana menü) | Bunlar gerçekten haritanın ve panellerin üstünde durur: yükseklik bilgisi. |
| Köşe yarıçapı 2 px (paneller, düğmeler, çipler) | Yontulmuş taş kenarı; hap biçimi yok. Yuvarlaklık yalnız haritadaki evren düğümlerinde. |
| Yazı tipi DejaVu Sans Condensed (normal + kalın) | Türkçe karakterlerin tamamı var; dar biçim yoğun strateji verisine yer açar. |
| Başlıklar: normal yazım, harf aralığı yok, kalın | Büyük harf + geniş aralık "AI etiketi" gibi durur; okunurluk önce. |
| Kimlik motifi: çift oyma çizgi | Bölüm başlığının altında 2 px aralıklı iki ince çizgi; taşa kazınmış bölme. Her bölümde aynı. |
| Süs ikonu yok | ✦ ✧ ⚡ gibi parıltı ikonları anlam taşımıyor. Yalnız anlamı olan durum işaretleri kalır (◆ bizim, ★ tam aidiyet, ▲ tehlike, ⊗ kilitli) ve tanrı mühürleri. |
| Düğmede ok yok | Düğmenin ne yaptığı yazısında söyleniyor. |
| Harita ışıması (bloom) varsayılan kapalı | Işıma her yerde olursa vurgu kalmaz; isteyen ayarlardan açar. |
| Hareket: yalnız üzerine gelme geçişleri ve oyuncu sınırının yavaş nabzı | Nabız, oyuncunun toprağını tek odak noktası yapar; başka arayüz animasyonu yok. |
| Uzun tire (—) yok | Metinde virgül, iki nokta veya parantez. |

## Tanrı renkleri (yalnız haritada ve mühürlerde)

Tanrı renkleri veridir, arayüz paleti değil. Mineral boyalarından seçildi; aynı parlaklıkta, ton
çemberine yayılmış ve birbirinden ayırt edilebilir:

| Tanrı | Renk | Mineral |
| :--- | :--- | :--- |
| Oyuncu (Yükselen İlah) | `#D9A441` | aşı boyası altını |
| Vaelkor | `#C8503E` | zincifre |
| Morgeth | `#A39A88` | kemik külü |
| Sylvara | `#5FA062` | malahit |
| Aurelion | `#5578C8` | lapis lazuli |
| Solinvictus | `#3FA9A0` | firuze |
| Nyxarion | `#8466C6` | ametist |
| Mechanon | `#7F98A8` | bakır pası |
| Vespera | `#C86A8E` | kök boya pembesi |
