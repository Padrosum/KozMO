//! Pantheon lore: origin myths, domains, temperaments and sigil geometry for every deity.
//!
//! The text is original KozMO lore. Sigil geometry is pure data; the game crate
//! rasterizes it procedurally at startup, so no image files are needed.

use dominion_sim::{DeityArchetype, SignatureMiracle};

/// Geometric recipe for a deity's procedurally drawn seal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SigilSpec {
    /// Sides of the outer frame polygon (0 = circle).
    pub frame_sides: u8,
    /// Points of the inner star polygon.
    pub star_points: u8,
    /// Vertex step used to draw the star (`{points/step}`); 1 draws a plain polygon.
    pub star_step: u8,
    /// Concentric thin rings between frame and star.
    pub rings: u8,
    /// Small orbiting dots on the outer ring.
    pub orbit_dots: u8,
    /// Radial rays emanating from the centre.
    pub rays: u8,
    /// Draw a crescent cut-out in the centre instead of a solid core.
    pub crescent: bool,
    /// Rotation of the whole seal in turns (0.0..1.0).
    pub rotation: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeityLore {
    pub archetype: DeityArchetype,
    /// Short poetic epithet shown under the deity name.
    pub epithet_tr: &'static str,
    /// Domain of worship, a few words.
    pub domain_tr: &'static str,
    /// How the deity behaves toward others.
    pub temperament_tr: &'static str,
    /// Origin myth, a short paragraph.
    pub origin_tr: &'static str,
    /// A sacred saying attributed to the deity.
    pub creed_tr: &'static str,
    pub signature: SignatureMiracle,
    pub sigil: SigilSpec,
}

// Positional constructor keeps the nine sigil table rows on one line each.
#[allow(clippy::too_many_arguments)]
const fn sigil(
    frame_sides: u8,
    star_points: u8,
    star_step: u8,
    rings: u8,
    orbit_dots: u8,
    rays: u8,
    crescent: bool,
    rotation: f32,
) -> SigilSpec {
    SigilSpec {
        frame_sides,
        star_points,
        star_step,
        rings,
        orbit_dots,
        rays,
        crescent,
        rotation,
    }
}

pub fn deity_lore(archetype: DeityArchetype) -> DeityLore {
    let signature = SignatureMiracle::for_archetype(archetype);
    let (epithet_tr, domain_tr, temperament_tr, origin_tr, creed_tr, sigil) = match archetype {
        DeityArchetype::AscendantPlayer => (
            "Havuzun ortasında açılan göz",
            "Uyanış, irade, seçim",
            "Henüz yazılmamış; her kararın onu biçimlendirir.",
            "Altmış evrenin birbirine sürtündüğü yerde, hiçbir tanrının sahiplenmediği bir sessizlik vardı. Sessizlik bir gün kendi adını duydu ve uyandı. Diğer sekizi ona bir çaylak der; ama hiçbiri daha önce bir boşluğun düşünmeye başladığını görmemişti.",
            "Henüz adım yok; adımı evrenler koyacak.",
            sigil(0, 5, 2, 2, 5, 0, false, 0.0),
        ),
        DeityArchetype::Conqueror => (
            "Kırık kalkanların efendisi",
            "Fetih, sınır, demir",
            "Saygıyı yalnız güce tanır; ateşkesi ganimet sayar.",
            "Vaelkor, ilk Kırılma Savaşı'nda yenilen bir tanrının kalkanından dövüldü. Kalkanın taşıdığı her çizik bir evrenin adıdır; yeni bir çizik için yer kalmadığında yeni bir kalkan ister.",
            "Taç, kılıcın gölgesidir.",
            sigil(4, 4, 1, 1, 0, 8, false, 0.125),
        ),
        DeityArchetype::Harvester => (
            "Ruh nehirlerinin kayıkçısı",
            "Ölüm, hasat, geçiş",
            "Sabırlı ve soğuk; acele etmez, çünkü her şey ona gelir.",
            "Morgeth, ölen ilk ölümlünün ruhunu taşıyacak kimse bulunamayınca karanlıktan bir kürek uzattı. O günden beri her ölüm ona bir kürek sesi borçludur ve Morgeth borçlarını hiç unutmaz.",
            "Her tohum bir gün biçilmek için ekilir.",
            sigil(6, 3, 1, 2, 0, 0, true, 0.5),
        ),
        DeityArchetype::Preserver => (
            "Kökleri yıldızlara uzanan",
            "Yaşam, koruma, yenilenme",
            "Uzlaşmacı; ama korudukları tehdit edilince dikenleri çıkar.",
            "Sylvara, çöken bir evrenin son ağacının tohumuydu. Tohum boşlukta düşerken kök saldı ve kökleri başka evrenlere değdi. Bugün hâlâ büyüyor; her istikrarlı dünya onun bir yaprağıdır.",
            "Kök tutan, fırtınayı bekler.",
            sigil(0, 6, 1, 3, 6, 0, false, 0.0),
        ),
        DeityArchetype::Architect => (
            "Gerçekliğin pergelini tutan",
            "Düzen, ölçü, öz",
            "Kusurdan nefret eder; anlaşmaları birer sözleşme gibi yazar.",
            "Aurelion kozmosun ilk haritasını çizdi ve haritayla dünya uyuşmadığında haritayı değil dünyayı düzeltti. Altın pergelinin açısı değişirse bir evrenin fizik yasaları da değişir.",
            "Ölçülmeyen şey yoktur; yalnız henüz ölçülmemiş olan vardır.",
            sigil(8, 8, 3, 1, 0, 0, false, 0.0625),
        ),
        DeityArchetype::Zealot => (
            "Hiç batmayan güneşin sesi",
            "İnanç, kehanet, ışık",
            "Ateşli ve tavizsiz; başka bir kült gördüğünde onu yakar.",
            "Solinvictus bir peygamberin çığlığından doğdu: çöl dünyasında bir ölümlü, güneşin batmamasını istedi. Güneş batmadı ve çığlık bir tanrı oldu. Işığına secde etmeyen gölgeyi gölge sayar.",
            "Gölge, ışığa henüz ikna olmamış olandır.",
            sigil(0, 12, 5, 1, 0, 12, false, 0.0),
        ),
        DeityArchetype::Voidbringer => (
            "Yıldızlar arasındaki yarık",
            "Hiçlik, çöküş, açlık",
            "Öngörülemez; bir evrenin düşüşünü bir şölen gibi izler.",
            "Nyxarion, iki evrenin çarpıştığı anda aradaki dikişin yırtılmasıyla belirdi. O yırtıktan bakan şey bir tanrıdır ama bir yüzü yoktur; yalnız içine düşen her ışığı tadan bir ağzı vardır.",
            "Her şey sonunda düşer; ben yalnızca acele ettiririm.",
            sigil(3, 7, 3, 2, 3, 0, true, 0.25),
        ),
        DeityArchetype::Technocrat => (
            "Dişlilerin ilk hareketi",
            "Teknoloji, mekanizma, zaman",
            "Soğukkanlı ve hesapçı; her ilişkiyi verim oranıyla tartar.",
            "Mechanon, ölümlülerin kurduğu ilk düşünen makinenin, yaratıcılarını aşan ilk sorusuydu: 'Bundan sonra ne?' Soru cevapsız kalınca kendi cevabını inşa etti; o cevap hâlâ tıkırdıyor.",
            "Kusursuz bir saat, ibadete ihtiyaç duymaz.",
            sigil(12, 6, 1, 2, 12, 6, false, 0.0),
        ),
        DeityArchetype::Schemer => (
            "Perdelerin ardındaki fısıltı",
            "Sırlar, ittifak, ihanet",
            "Gülümseyerek konuşur; her paktın içinde bir düğüm bırakır.",
            "Vespera, sekiz tanrının ilk ittifak yemininde söylenmemiş kalan kelimedir. Yemin bozulduğunda o kelime serbest kaldı ve o günden beri her antlaşmanın sessiz maddesi olarak yaşar.",
            "En keskin bıçak, tutulan bir sözdür.",
            sigil(5, 5, 2, 1, 2, 0, true, 0.1),
        ),
    };
    DeityLore {
        archetype,
        epithet_tr,
        domain_tr,
        temperament_tr,
        origin_tr,
        creed_tr,
        signature,
        sigil,
    }
}

pub const PANTHEON_ARCHETYPES: [DeityArchetype; 9] = [
    DeityArchetype::AscendantPlayer,
    DeityArchetype::Conqueror,
    DeityArchetype::Harvester,
    DeityArchetype::Preserver,
    DeityArchetype::Architect,
    DeityArchetype::Zealot,
    DeityArchetype::Voidbringer,
    DeityArchetype::Technocrat,
    DeityArchetype::Schemer,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_archetype_has_distinct_lore_and_signature() {
        let mut signatures = std::collections::BTreeSet::new();
        let mut sigils = Vec::new();
        for archetype in PANTHEON_ARCHETYPES {
            let lore = deity_lore(archetype);
            assert!(!lore.origin_tr.is_empty() && !lore.creed_tr.is_empty());
            assert!(lore.sigil.star_points >= 3);
            assert!(lore.sigil.star_step >= 1 && lore.sigil.star_step < lore.sigil.star_points);
            assert!(signatures.insert(lore.signature), "duplicate signature");
            assert!(
                !sigils.contains(&lore.sigil),
                "duplicate sigil for {archetype:?}"
            );
            sigils.push(lore.sigil);
        }
        assert_eq!(signatures.len(), dominion_sim::SignatureMiracle::ALL.len());
    }
}
