#!/usr/bin/env bash
#
# KozMO tek komutla kurulum (Linux):
#
#   curl -fsSL https://raw.githubusercontent.com/Padrosum/KozMO/main/kur.sh | bash
#
# Sırasıyla:
#   1. Derleme için gereken sistem paketlerini kurar (apt, dnf, pacman, zypper).
#      Hepsi zaten varsa sudo istemez.
#   2. Rust yoksa ya da çok eskiyse rustup ile güncel kararlı Rust kurar.
#   3. Kaynağı ~/.cache/kozmo/src klasörüne indirir (varsa günceller).
#   4. Oyunu derler ve install.sh ile ~/.local altına kurar: `kozmo` komutu
#      ve uygulama menüsünde KozMO.
#
# install.sh seçenekleri `bash -s --` ardından verilebilir:
#   curl -fsSL .../kur.sh | bash -s -- --desktop-shortcut
#   curl -fsSL .../kur.sh | bash -s -- --prefix /opt/kozmo
#
# Ortam değişkenleri:
#   KOZMO_REF        kurulacak dal ya da etiket (ör. v0.3.0); varsayılan main
#   KOZMO_SRC_DIR    kaynak klasörü; varsayılan ~/.cache/kozmo/src
#   KOZMO_REPO       kaynak deposu (git URL'si ya da yerel yol)
#   KOZMO_NO_DEPS=1  sistem paketlerine dokunma
#
set -Eeuo pipefail

REPO="${KOZMO_REPO:-https://github.com/Padrosum/KozMO.git}"
REF="${KOZMO_REF:-main}"
SRC_DIR="${KOZMO_SRC_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/kozmo/src}"
MIN_RUST="1.97.1"

say()  { printf '\033[1;36m[kozmo]\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[kozmo] uyarı:\033[0m %s\n' "$*" >&2; }
die()  { printf '\033[1;31m[kozmo] hata:\033[0m %s\n' "$*" >&2; exit 1; }
has()  { command -v "$1" >/dev/null 2>&1; }

[ "$(uname -s)" = "Linux" ] || die "bu betik yalnız Linux içindir. Windows ve macOS paketleri: https://github.com/Padrosum/KozMO/releases"
[ "$(id -u)" != 0 ] || die "betiği root olarak çalıştırma; sudo yalnız paket kurulumunda istenir."

# Bütün betik okunmadan hiçbir şey çalışmasın diye gövde bir fonksiyonda
# (curl yarıda kesilirse yarım betik çalışmaz).
main() {
    install_deps
    ensure_rust
    fetch_source
    say "derleniyor ve kuruluyor (ilk derleme makineye göre 5 ile 20 dakika sürer)"
    # Önek verilmediyse sudo gerektirmeyen kullanıcı kurulumu.
    case " $* " in
        *" --user "* | *" --prefix"*) ;;
        *) set -- --user "$@" ;;
    esac
    bash "$SRC_DIR/install.sh" --yes "$@"
    say "kaynak ve derleme önbelleği: $SRC_DIR ($(du -sh "$SRC_DIR" 2>/dev/null | cut -f1)). Güncellemek için aynı komutu yeniden çalıştır; yer açmak için klasörü silebilirsin."
}

as_root() {
    if has sudo; then
        sudo "$@"
    elif has doas; then
        doas "$@"
    else
        die "paket kurmak için sudo ya da doas gerekli (ya da KOZMO_NO_DEPS=1 ile atla)"
    fi
}

deps_present() {
    has git && has cc && has pkg-config &&
        pkg-config --exists alsa libudev x11 xi xkbcommon wayland-client 2>/dev/null
}

install_deps() {
    if [ "${KOZMO_NO_DEPS:-0}" = 1 ]; then
        say "sistem paketleri atlandı (KOZMO_NO_DEPS=1)"
        return
    fi
    if deps_present; then
        say "sistem paketleri hazır"
        return
    fi
    say "derleme için sistem paketleri kuruluyor (sudo parolası istenebilir)"
    if has apt-get; then
        as_root apt-get update
        as_root apt-get install -y build-essential git curl pkg-config libx11-dev libxi-dev \
            libxtst-dev libxkbcommon-dev libwayland-dev libasound2-dev libudev-dev
    elif has dnf; then
        as_root dnf install -y gcc gcc-c++ make git curl pkgconf-pkg-config libX11-devel \
            libXi-devel libXtst-devel libxkbcommon-devel wayland-devel alsa-lib-devel systemd-devel
    elif has pacman; then
        as_root pacman -S --needed --noconfirm base-devel git curl pkgconf libx11 libxi libxtst \
            libxkbcommon wayland alsa-lib systemd-libs
    elif has zypper; then
        as_root zypper --non-interactive install gcc gcc-c++ make git curl pkg-config \
            libX11-devel libXi-devel libXtst-devel libxkbcommon-devel wayland-devel alsa-devel \
            libudev-devel
    else
        warn "paket yöneticisi tanınmadı. Şunların geliştirme paketlerini kendin kur: C derleyicisi, git, pkg-config, alsa, libudev, x11, xi, xkbcommon, wayland."
        return
    fi
    deps_present || warn "bazı geliştirme paketleri hâlâ bulunamadı; derleme hata verirse README'deki paket listesine bak."
}

version_ge() { # version_ge A B  ->  A >= B
    [ "$(printf '%s\n%s\n' "$2" "$1" | sort -V | head -n 1)" = "$2" ]
}

rustc_version() {
    rustc --version 2>/dev/null | awk '{print $2}' | sed 's/-.*//'
}

ensure_rust() {
    [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
    if has cargo && has rustc && version_ge "$(rustc_version)" "$MIN_RUST"; then
        say "Rust $(rustc_version) hazır"
        return
    fi
    if has rustup; then
        say "Rust güncelleniyor (en az $MIN_RUST gerekli)"
        rustup update stable
    else
        say "Rust kuruluyor (rustup, yalnız bu kullanıcı için)"
        if has curl; then
            curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal
        elif has wget; then
            wget -qO- https://sh.rustup.rs | sh -s -- -y --profile minimal
        else
            die "Rust kurmak için curl ya da wget gerekli"
        fi
        . "$HOME/.cargo/env"
    fi
    export PATH="$HOME/.cargo/bin:$PATH"
    version_ge "$(rustc_version)" "$MIN_RUST" ||
        die "Rust $(rustc_version) çok eski; en az $MIN_RUST gerekli. Dağıtımının Rust paketini güncelle ya da rustup kullan."
    say "Rust $(rustc_version) hazır"
}

fetch_source() {
    if [ -d "$SRC_DIR/.git" ]; then
        say "kaynak güncelleniyor: $SRC_DIR ($REF)"
        git -C "$SRC_DIR" fetch --depth 1 origin "$REF"
        git -C "$SRC_DIR" checkout -q --force FETCH_HEAD
    else
        [ ! -e "$SRC_DIR" ] || die "$SRC_DIR var ama bir git klasörü değil; sil ya da KOZMO_SRC_DIR ile başka bir yer ver."
        say "kaynak indiriliyor: $REPO ($REF) -> $SRC_DIR"
        mkdir -p "$(dirname -- "$SRC_DIR")"
        git clone --depth 1 --branch "$REF" "$REPO" "$SRC_DIR"
    fi
}

main "$@"
