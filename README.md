# KozMO

**Eternal Dominion.** Altmış evrenlik bir havuzda uyanan genç bir tanrısın. Sekiz eski tanrı aynı havuzu istiyor.

[![CI](https://github.com/Padrosum/KozMO/actions/workflows/ci.yml/badge.svg)](https://github.com/Padrosum/KozMO/actions/workflows/ci.yml)
[![Sürüm](https://img.shields.io/github/v/release/Padrosum/KozMO?label=s%C3%BCr%C3%BCm)](https://github.com/Padrosum/KozMO/releases/latest)
[![Lisans: GPL-3.0-or-later](https://img.shields.io/badge/lisans-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Bevy](https://img.shields.io/badge/bevy-0.20-informational.svg)](https://bevyengine.org)

[![KozMO oynanış önizlemesi: tanrı toprakları haritada büyüyor](docs/media/kozmo-onizleme.gif)](https://github.com/Padrosum/KozMO/releases/download/v0.3.0/KozMO-fragman.mp4)

**[Fragmanı izle (77 sn, sesli)](https://github.com/Padrosum/KozMO/releases/download/v0.3.0/KozMO-fragman.mp4)** · **[Oynanış turu (4 dk, sesli)](https://github.com/Padrosum/KozMO/releases/download/v0.3.0/KozMO-oynanis.mp4)** · **[İndir: v0.3.0](https://github.com/Padrosum/KozMO/releases/tag/v0.3.0)**

## Bir tanrı uyanıyor

Gözünü açtığında altmış evren seni bekliyor: kimi yaşamla dolu, kimi yorgun, kimi çökmenin eşiğinde. Her birinde ölümlü uygarlıklar yaşıyor. Onlar adını henüz bilmiyor, ama sekiz eski tanrı seni çoktan fark etti. Her birinin kendi efsanesi, huyu ve yalnız ona ait bir mucizesi var. Hiçbiri havuzu paylaşmaya niyetli değil.

KozMO'da bir kahraman yönetmezsin, kılıç da sallamazsın. Bir tanrının yapabileceği şeyleri yaparsın: kehanet gönderirsin, mucize bahşedersin, ruh hasat edersin, uygarlıklar arasına isyan tohumu ekersin. Tanrılık da bir kez kazanılıp sonsuza dek sürmez. İnancını yitiren bir halk sırtını döner, ihmal ettiğin bir evren başka bir tanrıya kayar, yüz çevirdiğin rakip sessizce yükseliş ritüelini ilerletir. Dünya sen beklerken de döner: uygarlıklar doğar, bölünür, savaşır, unutur.

Zafere üç yol çıkar. Evrenleri birer birer kendine bağlayıp rakiplerini mühürleyebilirsin (**Hâkimiyet**). On aşamalı ritüelle saf bilince yükselebilirsin (**Aşkınlık**). Ya da yirmi yedi evreni kendi düzeninle yeniden biçimlendirip kusursuz bir kozmos kurabilirsin (**Yaratım**). Hangi yolu seçersen seç, her hamlenin bir bedeli var: büyüdükçe tutunmak zorlaşır, güçler pahalılaşır, biriken ruhlar ancak bir sunuyla anlam kazanır.

Oyunun her parçası Türkçe düşünülerek yazıldı. Tanrı mühürlerinden gökyüzüne, ses efektlerinden arka plan müziği **"Kozmik Sükûnet"**e kadar her şey oyun açılırken kodun içinden üretilir; hiçbir hazır görsel, kayıt ya da örnek ses yoktur. KozMO, Rust ve Bevy ile yazılmış açık kaynaklı bir tanrı strateji oyunudur.

## İndir ve oyna

**Linux, tek komut** (gerekli paketleri ve Rust'ı kurar, oyunu derler, menüye ekler):

```bash
curl -fsSL https://raw.githubusercontent.com/Padrosum/KozMO/main/kur.sh | bash
```

Sonra oyunu uygulama menüsünden ya da terminalde `kozmo` yazarak aç. Ubuntu/Debian, Fedora, Arch ve openSUSE paket yöneticilerini tanır; paketler zaten kuruluysa sudo istemez. Oyun `~/.local` altına kurulur, kaynak ve derleme önbelleği `~/.cache/kozmo/src` klasöründe kalır (birkaç GB; silinebilir). Aynı komut oyunu günceller. Masaüstü kısayolu için `| bash -s -- --desktop-shortcut`, belirli bir sürüm için `KOZMO_REF=v0.3.0` ekle. Kaldırmak için `~/.cache/kozmo/src/install.sh --uninstall`.

Derlemeden oynamak istersen hazır paketler. Bunlar **v0.3.0** paketleridir; arka plan müziği ve son denge ayarları (Faz 11) şimdilik yalnız tek komut kurulumda ve kaynaktan derlemede var, bir sonraki sürümle paketlere de girecek.

| Platform | Paket | Nasıl açılır |
| :--- | :--- | :--- |
| Linux x86_64 | [KozMO-linux-x86_64.tar.gz](https://github.com/Padrosum/KozMO/releases/download/v0.3.0/KozMO-linux-x86_64.tar.gz) | Arşivi aç, `dominion-game` dosyasını çalıştır. |
| Windows x86_64 | [KozMO-windows-x86_64.zip](https://github.com/Padrosum/KozMO/releases/download/v0.3.0/KozMO-windows-x86_64.zip) | Klasöre çıkar, `dominion-game.exe` dosyasını çalıştır. İmzasız olduğu için SmartScreen uyarırsa "Ek bilgi", ardından "Yine de çalıştır". |
| macOS (Apple Silicon) | [KozMO-macos-arm64.tar.gz](https://github.com/Padrosum/KozMO/releases/download/v0.3.0/KozMO-macos-arm64.tar.gz) | CI tarafından derlenir, henüz denenmedi. |

Oyun monitörün kendi çözünürlüğünde kenarsız tam ekran açılır; `F11` pencereye geçirir. Kayıtlar Linux'ta `~/.local/share/kozmo/saves`, Windows'ta `%APPDATA%\kozmo\saves` klasöründedir.

## Oyunda ne yaparsın

**Kehanet yay, inanç topla, evrene hâkim ol, gücünü aç, rakibi mühürle.**

1. **Nüfuz kur.** Keşfettiğin her evrende kehanet yayabilir, isyan çıkarabilir, rakip tanrıyı vurabilirsin. Bir evrende en güçlü tanrı olunca o evren senindir.
2. **Hâkim olduğun evreni kullan.** Ruh hasadı, mucize, öz damıtma, yaşam tohumlama ve evreni başka bir türe dönüştürme yalnız senin evrenlerinde açılır. %65 aidiyete ulaşınca evren tam olarak sana bağlanır.
3. **Güçlerini aç.** Beş güç ağacında on beş ilahi güç; her biri yeni emirler ve kalıcı bonuslar getirir.
4. **Panteonla uğraş.** Sekiz rakip tanrının her birinin efsanesi, kişiliği ve yalnız ona ait bir imza mucizesi var. Armağan gönder, ateşkes öner, haraç iste, kutsal savaş ilan et ya da zayıflayanı mühürle.
5. **Kararlarını ver.** Kozmik olaylar ve ikilemler birkaç turda bir gelir; her seçimin bir bedeli var.

Üç yoldan kazanılır:

| Zafer | Şart |
| :--- | :--- |
| Hâkimiyet | 38 evrende baskın ol, 18 evrende tam aidiyet kur, 5 rakip tanrıyı mühürle. |
| Aşkınlık | Aşkınlık ritüelini %100'e çıkar, 10 güç aç, 10 evrende tam aidiyet kur. |
| Yaratım | Yaratım ağacını bitir; 27 evrende tam aidiyet, %75 üstü istikrar ve yaşayan uygarlıklar. |

İki mod var: senaryolu **Kozmik Yükseliş** (Gözlemci, Kozmik Denge ve Ebedî Kaos zorlukları) ve bitiş koşulu olmayan **Sonsuz Havuz**.

## Görüntüler

| Harita ve tanrı toprakları | Ana menü |
| :---: | :---: |
| ![Harita: tanrı toprakları ve Tanrılar sekmesi](docs/screenshots/02-standart-kozmos.png) | ![Ana menü](docs/screenshots/01-ana-menu.png) |
| **İlahi hâkimiyet katmanı (`M`)** | **Ekonomi katmanı, Kil teması, Zafer sekmesi** |
| ![İlahi hâkimiyet katmanı](docs/screenshots/03-ilahi-hakimiyet.png) | ![Ekonomi katmanı ve Kil teması](docs/screenshots/04-ekonomi-tema.png) |

[![Oynanış turundan bir kare: panteon ve tanrı toprakları](docs/media/oynanis-kapak.jpg)](https://github.com/Padrosum/KozMO/releases/download/v0.3.0/KozMO-oynanis.mp4)

*Oynanış turunu izlemek için görsele tıkla (4 dk, sesli).*

**Videolar hakkında:** Fragman Türkçe seslendirmeli tanıtım kurgusudur ve gerçek oyun içi kayıtlar içerir. Dört dakikalık oynanış videosu oyunun içindeki kayıt modu (`KOZMO_DEMO`) ile çekilmiştir: görünen halka imleç gerçek düğmelere basar, alttaki açıklamalar o an olanı anlatır ve ses yalnız oyunun kendi sentezlediği seslerden alınmıştır.

## Öne çıkanlar

- **Yaşayan harita.** Her tanrının toprağı haritada kendi mineral renginde boyanır; komşu topraklar arasında ortak sınır çizilir. Senin toprağın altın çift çizgiyle nabız atar, hâkim olduğun evrenlerde mührün durur.
- **Okunur arayüz.** "Taş Oyma" tasarım dili: düz taş paneller, kemik rengi yazı, tek bir vurgu rengi. Kararlar ve gerekçeleri [`DESIGN.md`](DESIGN.md) dosyasında.
- **1080p, 2K ve 4K.** Arayüz ve harita 1080p tasarım tuvalinden ekrana ölçeklenir; yazı boyutu ayarlardan büyütülebilir.
- **Koddan üretilen görsel, ses ve müzik.** Tanrı mühürleri, mucize ikonları, gökyüzü, tüm ses efektleri ve arka plan müziği "Kozmik Sükûnet" oyun açılırken koddan üretilir. Müzik kodun içinde bestelenmiş özgün bir parçadır; kayıt ya da örnek ses kullanmaz.
- **Deterministik simülasyon.** Aynı tohum aynı evreni üretir; simülasyon Bevy'den bağımsız bir kütüphanede çalışır ve kayıt testleriyle kilitlenmiştir.
- **Güvenli kayıt.** Sürümlü kayıt biçimi, eski kayıtların otomatik dönüştürülmesi, atomik yazma ve 10 turda bir otomatik kayıt.
- **Oyun içi Wiki.** Sekiz bölümlük ansiklopedi ve adım adım eğitici görevler (`F1`).

## Kontroller

| Tuş | İşlev |
| :--- | :--- |
| `Space` | Duraklat / devam |
| `1` `2` `3` | 1x, 2x, 5x hız |
| `N` | Bir tur ilerlet |
| `Tab` | Sağ paneldeki sekmeler arasında geç |
| `W A S D`, ok tuşları, sağ fare tuşuyla sürükle | Haritayı kaydır |
| Fare tekerleği, `+` `-` | Yakınlaş / uzaklaş |
| `F` | Seçili evrene ilahi odak |
| `E` | Son olayın evrenine git |
| `M` | Harita katmanı |
| `T` | Taş teması (Bazalt, Obsidyen, Kil, Kireçtaşı) |
| `V` | Ses aç / kapat |
| `B` | Arka plan müziği aç / kapat |
| `F1` veya `H` | Wiki ve eğitici |
| `F5` / `F9` | Hızlı kaydet / yükle |
| `Shift+F9` | Otomatik kaydı yükle |
| `F11` | Pencere / tam ekran |
| `Esc` | Menü |

## Kaynaktan derleme

Güncel kararlı Rust ([rustup](https://rustup.rs/)) ve Linux'ta Bevy'nin sistem kitaplıkları gerekir:

```bash
# Ubuntu / Debian
sudo apt-get install -y pkg-config libx11-dev libxi-dev libxtst-dev libxkbcommon-dev libwayland-dev libasound2-dev libudev-dev
# Fedora
sudo dnf install -y pkgconf-pkg-config libX11-devel libXi-devel libxkbcommon-devel wayland-devel alsa-lib-devel systemd-devel
# Arch
sudo pacman -S --needed pkgconf libx11 libxi libxkbcommon wayland alsa-lib systemd-libs
```

```bash
git clone https://github.com/Padrosum/KozMO.git
cd KozMO
cargo run --release -p dominion-game
```

Klonladığın depodan sisteme kurmak ve uygulama menüsüne eklemek için `./install.sh` (`--user` ile sudo gerekmez, `--uninstall` ile kaldırılır). Yukarıdaki tek komut da aynı betiği kullanır. Kurulumdan sonra oyun menüde **Oyunlar → KozMO** altında ya da terminalde `kozmo` komutuyla açılır.

### Geliştirici seçenekleri

| Ortam değişkeni | Etkisi |
| :--- | :--- |
| `KOZMO_DEMO=trailer` / `gameplay` | Kayıt modu: oyun kendi kendine oynar (README videoları bununla kaydedildi). |
| `KOZMO_SKIP_MENU=1` | Doğrudan haritada başla. |
| `KOZMO_TAB=universe\|powers\|deities\|victory\|guide` | Sağ panelde bir sekmeyle aç. |
| `KOZMO_TICKS=N` | Açılışta N tur ilerlet. |
| `KOZMO_ZOOM=F` | Kamerayı bu yakınlaştırmaya getir. |
| `KOZMO_WINDOW=windowed\|borderless\|fullscreen`, `KOZMO_UI_SCALE=F` | Ekran modu ve yazı ölçeği. |
| `KOZMO_SAVE_DIR=yol` | Kayıt klasörünü değiştir. |

## Proje yapısı

```
crates/dominion-sim/      simülasyon çekirdeği (Bevy bağımlılığı yok)
crates/dominion-content/  içerik: evren türleri, güçler, senaryolar, Wiki
crates/dominion-game/     Bevy sunum katmanı: harita, arayüz, ses, kayıt
tests/                    motordan bağımsız simülasyon, ekonomi ve kayıt testleri
```

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run --release -p dominion-sim --example balance -- --seeds 100 --policy all --actions 6 --reserve-after 2   # denge raporu
```

Her push'ta CI biçim, lint ve testleri çalıştırır, ardından Linux, Windows ve macOS paketlerini derler. `v*` etiketi bu paketleri bir GitHub sürümü olarak yayınlar.

Belgeler: [`REHBER.md`](REHBER.md) (oyuncu rehberi) · [`DESIGN.md`](DESIGN.md) (tasarım yönü) · [`TASARIM.md`](TASARIM.md) (oyun tasarımı) · [`Geliştirme_Yol_Haritası.md`](Geliştirme_Yol_Haritası.md) · [sürüm notları](docs/surum-notlari/v0.3.0.md)

## Katkı ve lisans

Hata bildirimi ve öneriler için [Issues](https://github.com/Padrosum/KozMO/issues). Kod değişikliklerinden önce [`AGENTS.md`](AGENTS.md) dosyasındaki kurallara bak: simülasyon Bevy'den bağımsız kalır, değişiklikler `cargo fmt`, `cargo clippy` ve `cargo test` ile doğrulanır, eski kayıtlar bozulmaz.

Kod **GPL-3.0-or-later** ([`LICENSE`](LICENSE)) ile dağıtılır. Görsel ve yazı tipi varlıklarının lisansları [`assets/ASSET_LICENSES.md`](assets/ASSET_LICENSES.md) dosyasında.
