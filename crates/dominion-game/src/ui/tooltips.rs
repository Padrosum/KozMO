//! Hover tooltips for action buttons.

use super::*;

#[derive(Default)]
pub(super) struct HoverTooltipTracker {
    pub(super) hovered_entity: Option<Entity>,
    pub(super) elapsed_secs: f32,
}

pub(super) type HoverButtonQuery<'a> = (
    Entity,
    &'a Hovered,
    Option<&'a UiAction>,
    Option<&'a LeftQuickSlotButton>,
);

#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub(super) fn refresh_button_hover_tooltip(
    time: Res<Time>,
    runtime: Res<GameRuntimeState>,
    mut tracker: Local<HoverTooltipTracker>,
    mut pool_cache: Local<FilteredPoolCache>,
    q_buttons: Query<HoverButtonQuery, With<Button>>,
    mut q_overlay: Single<&mut Node, With<ButtonHoverTooltipOverlay>>,
    mut q_text: Single<&mut Text, With<ButtonHoverTooltipText>>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Res<UiScale>,
) {
    if runtime.show_main_menu {
        tracker.hovered_entity = None;
        tracker.elapsed_secs = 0.0;
        if q_overlay.display != Display::None {
            q_overlay.display = Display::None;
        }
        return;
    }

    let mut active_hover: Option<(Entity, Option<UiAction>, Option<usize>)> = None;
    for (ent, hovered, action_opt, slot_opt) in &q_buttons {
        if hovered.get() {
            active_hover = Some((ent, action_opt.copied(), slot_opt.map(|s| s.0)));
            break;
        }
    }

    let Some((ent, action_opt, slot_idx_opt)) = active_hover else {
        tracker.hovered_entity = None;
        tracker.elapsed_secs = 0.0;
        if q_overlay.display != Display::None {
            q_overlay.display = Display::None;
        }
        return;
    };

    if tracker.hovered_entity == Some(ent) {
        tracker.elapsed_secs += time.delta_secs();
    } else {
        tracker.hovered_entity = Some(ent);
        tracker.elapsed_secs = 0.0;
    }

    // Show detailed explanation card when cursor stays on an interactive button for ~2 seconds
    if tracker.elapsed_secs < 0.55 {
        if q_overlay.display != Display::None {
            q_overlay.display = Display::None;
        }
        return;
    }

    let filtered = pool_cache.get(&runtime);
    let tip_str = if let Some(slot_idx) = slot_idx_opt {
        let abs_idx = runtime.pool_page * POOL_SLOTS_PER_PAGE + slot_idx;
        if let Some(&u_id) = filtered.get(abs_idx) {
            let u = &runtime.sim.universes[u_id as usize];
            if u.discovered_by_player {
                let my_inf = u.influence_of(PLAYER_DEITY_ID);
                format!(
                    "★ EVREN YUVASI #{} — {}\n\
                    Bu butona tıkladığında harita kamerası doğrudan '{}' evrenine odaklanır ve sağ denetçi panelinde bu evrenin uygarlıklarını, ekonomisini ve emirlerini açar. (Mevcut Nüfuzun: %{:.0} · İstikrar: %{:.0})",
                    slot_idx + 1,
                    u.name,
                    u.name,
                    my_inf,
                    u.stability
                )
            } else {
                format!(
                    "★ GİZEMLİ EVREN YUVASI #{}\n\
                    Henüz keşfedilmemiş kozmik bölge (#{}). Tıklayarak haritada yerini görebilir, komşu bir hâkim evrenden 'Keşif' veya 'Geçit Aç' emriyle bu evreni açabilirsin.",
                    slot_idx + 1,
                    u.id + 1
                )
            }
        } else {
            "★ BOŞ HAVUZ YUVASI\nMevcut filtre/sayfa seçiminde bu yuvada gösterilecek evren bulunmuyor.".to_string()
        }
    } else if let Some(action) = action_opt {
        describe_ui_action_tooltip(action, &runtime)
    } else {
        "★ ETKİLEŞİMLİ BUTON\nSol tıklayarak bu komutu çalıştırabilirsin.".to_string()
    };

    // Follow the cursor, flipping to the other side near the window edges.
    if let Some(cursor) = window.cursor_position() {
        let scale = ui_scale.0.max(0.01);
        let (cx, cy) = (cursor.x / scale, cursor.y / scale);
        let (w, h) = (window.width() / scale, window.height() / scale);
        const TIP_W: f32 = 460.0;
        let left = if cx + 22.0 + TIP_W < w {
            cx + 22.0
        } else {
            (cx - 22.0 - TIP_W).max(8.0)
        };
        let (top, bottom) = if cy < h * 0.55 {
            (px(cy + 22.0), Val::Auto)
        } else {
            (Val::Auto, px(h - cy + 16.0))
        };
        if q_overlay.left != px(left) {
            q_overlay.left = px(left);
        }
        if q_overlay.top != top {
            q_overlay.top = top;
        }
        if q_overlay.bottom != bottom {
            q_overlay.bottom = bottom;
        }
    }
    if q_overlay.display != Display::Flex {
        q_overlay.display = Display::Flex;
    }
    set_text_if_changed(&mut q_text, tip_str);
}

pub(super) fn describe_ui_action_tooltip(action: UiAction, runtime: &GameRuntimeState) -> String {
    let locked = is_ui_action_sovereign_locked(&action, runtime);
    let affordable = can_afford_ui_action(&action, runtime);
    let player = runtime.sim.player_deity();
    let live_cost_badge = if let Some(div_act) = ui_action_to_divine_action(&action, runtime) {
        let c = div_act.base_cost(player);
        format!(
            "\n[Net Maliyet (Açık Güç İndirimli): {} Ruh · {} Nüfuz · {} Kozmik Öz]",
            c.souls, c.influence, c.cosmic_essence
        )
    } else {
        String::new()
    };
    let signature_wait = player.signature_cooldown_remaining(runtime.sim.tick);
    let signature_badge;
    let status_badge = if matches!(action, UiAction::InvokeSignature) && signature_wait > 0 {
        signature_badge =
            format!("\n[Durum: ◷ TOPLANIYOR — {signature_wait} tur sonra yeniden kullanılabilir]");
        signature_badge.as_str()
    } else if matches!(action, UiAction::InvokeSignature) && locked {
        "\n[Durum: ⊗ HEDEF YOK — Önce keşfedilmiş bir evren seç]"
    } else if locked {
        "\n[Durum: ⊗ HÂKİMİYET KİLİTLİ — Seçili evrende önce Baskın İlah (◆ BİZİM / ★ TAM) olmalısın]"
    } else if !affordable {
        "\n[Durum: ▲ KAYNAK YETERSİZ — Bu emri vermek için biraz daha Ruh / Nüfuz / Öz biriktirmelisin]"
    } else {
        "\n[Durum: ✓ KULLANILABİLİR — Sol tıklayarak hemen uygulayabilirsin]"
    };

    let base = match action {
        UiAction::ToggleMainMenu => {
            "★ ANA MENÜ (Kısayol: Esc)\nKozMO Ana Menüsünü açar veya kapatır. Buradan ilah adını değiştirebilir, yeni senaryo başlatabilir ve görünüm ayarlarını düzenleyebilirsin.".to_string()
        }
        UiAction::MainMenuStartNewGame => {
            "★ YENİ OYUN BAŞLAT\nSeçili senaryo ve belirlediğin İlah Adı ile 60 evrenlik yeni bir KozMO kozmosu oluşturur ve oyunu başlatır.".to_string()
        }
        UiAction::ToggleMainMenuSettings => {
            "★ OYUN VE GÖRÜNÜM AYARLARI\nBaşlangıç senaryosunu (Dengeli, Büyük Üstat, Serbest Mod), arayüz temasını ve uzak evren performans optimizasyonunu yapılandırır.".to_string()
        }
        UiAction::CycleRandomDeityName => {
            "★ RASTGELE İLAH ADI SEÇ\nOyuncu ilah kimliğin için kadim kozmik isim havuzundan rastgele yeni bir isim seçer. Dilersen klavyeden doğrudan yazarak da değiştirebilirsin.".to_string()
        }
        UiAction::CycleUiTheme => {
            format!(
                "★ TEMA DEĞİŞTİR (Kısayol: T · Aktif: {})\nArayüz ve kozmik harita renk paletini 4 farklı kozmik atmosfer teması (Safir Mor, Zümrüt Yeşim, Kızıl Kehribar, Ebedi Mermer & Altın Usturlap) arasında anında değiştirir.",
                runtime.theme_name_tr()
            )
        }
        UiAction::CycleMapOverlayMode => {
            format!(
                "★ HARİTA KATMANI DEĞİŞTİR (Kısayol: M · Aktif: {})\nKozmik haritayı 4 farklı analitik katman (1. Standart Kozmos, 2. İlahi Hâkimiyet & Bloklar, 3. Ekonomi & Ruh Havuzu, 4. İstikrar & Tehlike Isısı) arasında geçirir.",
                runtime.map_overlay_mode.label_tr()
            )
        }
        UiAction::ToggleAudio => {
            format!(
                "★ PROSEDÜREL KOZMİK SES SENTEZLEYİCİSİ (Kısayol: V · Durum: {})\nBellek içi çok-harmonikli prosedürel ses sentezleyicisini açar veya kapatır. Kehanet çanları, mucize akorları, ruh sifonu, ilahi darbe ve geçit rezonanslarını gerçek zamanlı üretir.",
                if runtime.audio_enabled { "AÇIK" } else { "KAPALI" }
            )
        }
        UiAction::ToggleBackgroundOptimization => {
            "★ UZAK EVREN ARKA PLAN OPTİMİZASYONU\nOdak dışındaki uzak evrenlerin simülasyonunu deterministik toplu adımlarla çalıştırarak 60 evrende yüksek FPS ve düşük işlemci kullanımı sağlar.".to_string()
        }
        UiAction::CycleDisplayMode => {
            "★ GÖRÜNTÜ MODU (F11)\nPencere → Kenarsız Tam Ekran → Özel Tam Ekran arasında geçer. Tam ekran modları monitörün yerel çözünürlüğünü (1080p, 2K, 4K) kullanır; arayüz ve harita bu çözünürlüğe göre kendiliğinden ölçeklenir.".to_string()
        }
        UiAction::CycleTextScale => {
            "★ YAZI VE ARAYÜZ BOYUTU\nOtomatik çözünürlük ölçeğinin üstüne %90–%150 arası kişisel büyütme ekler. Ayar kalıcıdır.".to_string()
        }
        UiAction::ToggleBloom => {
            "★ HARİTA IŞIMASI (BLOOM)\nEvrenlerin, geçitlerin ve mühürlerin çevresine yumuşak bir ışık hâlesi ekler. Zayıf ekran kartlarında kapatabilirsin.".to_string()
        }
        UiAction::ExitGame => {
            "★ OYUNDAN ÇIKIŞ\nKozMO simülasyonunu güvenli biçimde kapatır ve masaüstüne döner.".to_string()
        }
        UiAction::SetSpeed(spd) => {
            format!(
                "★ ZAMAN AKIŞ HIZI: {}\nKozmik simülasyonun akış hızını ayarlar. Duraklatıldığında tüm harita ve geçit animasyonları da tam olarak durur (Kısayollar: Space, 1, 2, 3).",
                spd.label_tr()
            )
        }
        UiAction::StepOneTick => {
            "★ +1 TUR İLERLET (Kısayol: . veya Enter)\nOyun duraklatılmış olsa bile simülasyonu tam olarak 1 kozmik tur ilerletir; ekonomi ve olayları adım adım incelemek için idealdir.".to_string()
        }
        UiAction::QuickSave => {
            "★ HIZLI KAYDET (Kısayol: F5)\nMevcut 60 evreni, 9 ilahı, kaynak defterini ve tarihçeyi diske güvenli (atomik) olarak kaydeder.".to_string()
        }
        UiAction::QuickLoad => {
            "★ HIZLI YÜKLE (Kısayol: F9)\nEn son kaydedilen KozMO oyun durumunu diskten geri yükler.".to_string()
        }
        UiAction::SetOwnershipFilter(of) => {
            format!(
                "★ HAVUZ FİLTRESİ: {}\nSol paneldeki 60 evrenlik listeyi yalnızca '{}' durumundaki evrenleri gösterecek şekilde filtreler.",
                of.label_tr(),
                of.label_tr()
            )
        }
        UiAction::CycleTypeFilter => {
            "★ EVREN KATEGORİSİ FİLTRESİ\nSol havuz listesini evren türlerine göre (Genç, Yükselen, Kadim, Çökmekte Olan, Anomali, Hiçlik) filtreler.".to_string()
        }
        UiAction::CycleSortMode => {
            "★ EVREN SIRALAMA ÖLÇÜTÜ\nSol havuzdaki evrenleri Nüfuzumuz, Ruh Havuzu, İstikrar, Tehlike veya Evren No ölçütüne göre sıralar.".to_string()
        }
        UiAction::PrevPoolPage | UiAction::NextPoolPage => {
            "★ EVREN HAVUZU SAYFALAMA (Kısayol: [ ve ])\nFiltrelenmiş evren listesinin önceki veya sonraki 8'lik sayfasına geçer.".to_string()
        }
        UiAction::SelectFilteredSlot(slot) => {
            format!(
                "★ HIZLI EVREN YUVASI #{}\nBu yuvadaki evreni seçer ve harita kamerasını üzerine odaklar.",
                slot + 1
            )
        }
        UiAction::SelectTab(tab) => {
            format!(
                "★ DENETÇİ SEKMESİ: {}\nSağ panelde '{}' görünümünü ve ilgili etkileşim butonlarını açar.",
                tab.label_tr(),
                tab.label_tr()
            )
        }
        UiAction::ExecuteOrShowTutorialStep => {
            "★ AKTİF EĞİTİCİ GÖREVİ UYGULA\nMevcut eğitici adımı senin yerine otomatik olarak gerçekleştirir veya ilgili evreni/sekmeyi açarak ödülü (+Ruh, +Nüfuz, +Öz) kazandırır.".to_string()
        }
        UiAction::ToggleTutorialCollapse => {
            "★ GÖREV KUTUSUNU DARALT / AÇ\nSağ üstteki eğitici görev ve ikilem duyuru kutusunu daraltarak denetçi metnine daha fazla yer açar veya tekrar genişletir.".to_string()
        }
        UiAction::ResetTutorial => {
            "★ EĞİTİCİ GÖREVLERİ SIFIRLA\n6 adımlı uygulamalı başlangıç görev serisini 1. adımdan tekrar başlatır.".to_string()
        }
        UiAction::SpreadProphecy => {
            "★ KEHANET YAY (Maliyet: 20 Ruh, 25 Nüfuz)\n[Sızma Emri — Her Keşfedilen Evrende Açık]\nSeçili evrende ilahi kehanetler yayarak nüfuzunu +%16 artırır, halkın inanç coşkusunu yükseltir ve evreni hâkimiyetine yaklaştırır.".to_string()
        }
        UiAction::SmiteRival => {
            "★ RAKİP İLAHI VUR (Maliyet: 75 Ruh, 35 Nüfuz, 10 Öz)\n[Sızma Emri — Her Keşfedilen Evrende Açık]\nSeçili evrendeki baskın rakip ilahın nüfuzunu -%20 kırar ve kendi nüfuzunu +%8 artırır; rakip evrenleri ele geçirmek için kullanılır.".to_string()
        }
        UiAction::InciteRebellion => {
            "★ İSYAN ÇIKAR (Maliyet: 30 Ruh, 40 Nüfuz)\n[Sızma Emri — Her Keşfedilen Evrende Açık]\nEvrendeki ölümlü uygarlıkları mevcut hâkim ilaha karşı ayaklandırır; rakibin nüfuzunu sarsar ve tehlike seviyesini artırır.".to_string()
        }
        UiAction::OpenConnectedGateways => {
            "★ BOYUTSAL GEÇİT AÇ (Maliyet: 40 Ruh, 20 Nüfuz, 10 Öz)\nSeçili evrenden komşu bir evrene kapalı olan boyutsal geçidi açar, hedef evreni keşfeder ve evrenler arası inanç/ruh akışını başlatır.".to_string()
        }
        UiAction::FocusLatestEventUniverse => {
            "★ SON OLAY EVRENİNE GİT (Kısayol: E)\nEn son kozmik olayın veya anomalinin gerçekleştiği evreni anında seçer ve kamerayı oraya odaklar.".to_string()
        }
        UiAction::HarvestSouls => {
            "★ RUH HASADI (Maliyet: 25 Nüfuz -> Anında +Ruh)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nEvrende biriken Ruh Havuzunu (Rezervuar) ve ölümlü nüfusun bir kısmını hasat ederek hazinene anında yüksek miktarda Ruh kazandırır.".to_string()
        }
        UiAction::BestowMiracle => {
            "★ MUCİZE BAHŞET (Maliyet: 60 Ruh, 25 Nüfuz)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nEvrene ilahi mucize indirir: İstikrarı +%18, nüfuzunu +%12 artırır, tehlikeyi düşürür ve devam eden isyanları bastırır.".to_string()
        }
        UiAction::ExtractCosmicEssence => {
            "★ KOZMİK ÖZ ÇIKAR (Maliyet: 65 Ruh, 25 Nüfuz -> Anında +Öz)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nEvrenin boyutsal dokusunu damıtarak güç ağaçları ve aşkınlık ritüeli için gereken nadir Kozmik Öz'ü elde eder (İstikrarı biraz düşürür).".to_string()
        }
        UiAction::EnlightenCivilizations => {
            "★ UYGARLIĞI AYDINLAT (Maliyet: 35 Ruh, 20 Nüfuz -> +Öz & +Teknoloji)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nEvrendeki uygarlıklara ilahi bilgelik verir: Teknoloji +16, İnanç +14, İstikrar +8 artar; Bilimsel İlahi Kalkan açar ve anında Kozmik Öz üretir.".to_string()
        }
        UiAction::ReshapeUniverseDomain => {
            "★ EVREN DOKUSUNU DÖNÜŞTÜR (Maliyet: 55 Ruh, 25 Nüfuz, 20 Öz)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nEvrenin kozmik türünü bir üst evreye dönüştürür (Hiçlik -> Çökmekte -> Genç -> Yükselen -> Kadim) ve kalıcı Ruh/Öz çarpanlarını büyütür!".to_string()
        }
        UiAction::ChannelAmbientEnergy => {
            "★ KOZMİK REZONANS (Maliyet: 30 Nüfuz, 10 Öz -> +Ruh & Komşu Yayılımı)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nEvrenden anında Ruh hasat eder, nüfuzunu +%10 artırır ve açık geçitlerden tüm komşu evrenlere otomatik olarak +%6 inanç yayar.".to_string()
        }
        UiAction::SeedLifeAndOrder => {
            "★ YAŞAM VE DÜZEN TOHUMLA (Maliyet: 110 Ruh, 40 Nüfuz, 25 Öz)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nEvrende yeni bir ölümlü uygarlık kurar veya mevcut uygarlıkların nüfusunu büyütür; İstikrarı +%20 artırır (Yaratım Zaferi için anahtar emirdir).".to_string()
        }
        UiAction::StabilizeReality => {
            "★ GERÇEKLİĞİ ONAR (Maliyet: 85 Ruh, 35 Nüfuz, 20 Öz)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nBoyutsal yırtıkları kapatarak İstikrarı +%26 yükseltir ve Tehlikeyi -%22 düşürür; evrenin hiçliğe çökmesini engeller.".to_string()
        }
        UiAction::ScoutRegion => {
            "★ KOZMİK KEŞİF (Maliyet: 20 Ruh, 20 Nüfuz)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nSeçili evrene bağlı tüm komşu gizemli evrenleri keşfeder ve anında keşif ödülü (+Kozmik Öz) kazandırır.".to_string()
        }
        UiAction::CloseConnectedGateways => {
            "★ BOYUTSAL GEÇİDİ KAPAT (Maliyet: 25 Ruh, 25 Nüfuz)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nSeçili evrendeki açık geçidi kapatarak rakip ilahların bu bağlantı üzerinden evrenine inanç sızdırmasını engeller.".to_string()
        }
        UiAction::FocusSelectedUniverse => {
            "★ İLAHİ ODAK KUR / KALDIR (Kısayol: F)\n[Hâkimiyet Emri — Söz Sahibi Evrenlerde]\nSeçili evreni İlahi Odak noktası yapar: O evrenden elde edilen tüm tur başı Ruh, Nüfuz ve Öz gelirlerini +%25 artırır ve istikrarını korur.".to_string()
        }
        UiAction::ClearInspectedGateway => {
            "★ EVREN GÖRÜNÜMÜNE DÖN\nGeçit inceleme ekranını kapatır ve seçili evrenin genel detaylarına geri döner.".to_string()
        }
        UiAction::ResolveDilemmaChoice(first) => {
            if let Some(d) = &runtime.sim.active_dilemma {
                if first {
                    format!("★ İKİLEM KARARI A: {}\nAktif kozmik ikilemde 1. seçeneği uygular: {}", d.choice_a_label, d.description)
                } else {
                    format!("★ İKİLEM KARARI B: {}\nAktif kozmik ikilemde 2. seçeneği uygular: {}", d.choice_b_label, d.description)
                }
            } else {
                "★ KOZMİK İKİLEM KARARI\nŞu anda bekleyen bir kozmik ikilem yok. Evrenlerde rastgele bir ikilem çıktığında bu butonlarla karar verebilirsin.".to_string()
            }
        }
        UiAction::UnlockNextInTree(tree) => {
            format!(
                "★ {} AĞACINI GELİŞTİR\nBu güç ağacındaki sıradaki ilahi gücü açar. Her yeni güç açıldığında tüm evrenlerinde anında tek seferlik Kozmik Patlama etkisi yaratır ve kalıcı bonus verir!",
                tree.name_tr().to_uppercase()
            )
        }
        UiAction::PrevRivalDeity | UiAction::NextRivalDeity => {
            "★ RAKİP İLAH DEĞİŞTİR\nTanrılar Meclisi'ndeki 8 rakip ilah arasında sırayla geçiş yapar.".to_string()
        }
        UiAction::SelectPantheonDeity(d_id) => match runtime.sim.deities.get(d_id as usize) {
            Some(d) => {
                let lore = dominion_content::deity_lore(d.archetype);
                format!(
                    "★ PANTEON: {} — {}\n{}\nİmza Mucizesi: {} — {}",
                    d.name,
                    lore.epithet_tr,
                    lore.domain_tr,
                    lore.signature.name_tr(),
                    lore.signature.effect_tr()
                )
            }
            None => "★ PANTEON\nBu tanrının kartını gösterir.".to_string(),
        },
        UiAction::InvokeSignature => {
            let miracle = player.signature();
            format!(
                "✧ İMZA MUCİZESİ: {} (Bekleme: {} tur)\n[Sana özgü yetenek — seçili keşfedilmiş evrende]\n{}",
                miracle.name_tr().to_uppercase(),
                miracle.cooldown_ticks(),
                miracle.effect_tr()
            )
        }
        UiAction::FocusRivalUniverse => {
            "★ RAKİBİN EVRENİNİ HARİTADA BUL\nSeçili rakip ilahın hâkim olduğu evrenlerden birini bulur ve harita kamerasını doğrudan o evrene odaklar.".to_string()
        }
        UiAction::SendDivineGift => {
            "★ RUH ARMAĞANI GÖNDER (Maliyet: 70 Ruh, 5 Öz)\nSeçili rakip ilaha diplomatik armağan göndererek ikili ilişkiyi +28 iyileştirir ve düşmanlığı azaltır.".to_string()
        }
        UiAction::OfferPact => {
            "★ ATEŞKES PAKTI TEKLİF ET (Maliyet: 35 Ruh, 45 Nüfuz)\nİlişkinin -15 veya üzerinde olduğu rakip ilahla karşılıklı saldırmazlık ve işbirliği paktı (+35 İlişki) kurar.".to_string()
        }
        UiAction::DemandTribute => {
            "★ HARAÇ İSTE (Maliyet: 20 Ruh, 35 Nüfuz -> Anında +Ruh & +Öz)\nZayıflamış veya çekinen rakip ilahtan zorla Ruh ve Kozmik Öz haracı tahsil eder (İlişkiyi düşürür).".to_string()
        }
        UiAction::DeclareHolyWar => {
            "★ KUTSAL REKABET İLAN ET (Maliyet: 60 Ruh, 40 Nüfuz, 10 Öz)\nSeçili rakip ilaha karşı topyekûn kozmik savaş başlatır ve çekişmeli evrenlerdeki nüfuzunu sarsar.".to_string()
        }
        UiAction::DisruptRivalRitual => {
            "★ RAKİP RİTÜELİNİ SABOTE ET (Maliyet: 220 Ruh, 110 Nüfuz, 45 Öz)\nAşkınlık zaferine yaklaşan rakip ilahın ritüel ilerlemesini anında -%20 geri düşürür.".to_string()
        }
        UiAction::SealRival => {
            "★ ZAYIFLAMIŞ TANRIYI MÜHÜRLE (Maliyet: 320 Ruh, 150 Nüfuz, 80 Öz)\nEvren sayısı 1 veya altına (Ebedi Mühür gücüyle 2 veya altına) düşmüş rakip ilahı kalıcı olarak mühürler ve kalan evrenlerini sana devreder!".to_string()
        }
        UiAction::AdvanceAscension => {
            "★ AŞKINLIK RİTÜELİNİ İLERLET (+%10 İlerleme · Toplam 10 Aşama)\nAşkınlık Zaferi için kozmik ritüeli +%10 ilerletir. %100'e ulaştığında (10 Güç ve 10 ★ Tam Aidiyet ile) oyunu zaferle taçlandırır.".to_string()
        }
        UiAction::ContinueInSandbox => {
            "★ SONSUZ HAVUZ (SANDBOX) MODUNDA DEVAM ET\nZafer veya yenilgi sonrasında mevcut kozmosta hiçbir tur sınırı olmadan oynamaya devam etmeni sağlar.".to_string()
        }
        UiAction::DismissEndgameModal => {
            "★ SONUÇ PENCERESİNİ KAPAT\nZafer/Yenilgi bilgi penceresini kapatarak arka plandaki kozmik haritayı incelemene olanak tanır.".to_string()
        }
        UiAction::StartScenario(idx) => {
            let scenarios = built_in_scenarios();
            if let Some(sc) = scenarios.get(idx) {
                format!(
                    "★ SENARYO BAŞLAT: {} ({})\n{}",
                    sc.title_tr, sc.subtitle_tr, sc.description_tr
                )
            } else {
                "★ YENİ SENARYO BAŞLAT\nSeçili senaryo ayarlarıyla yeni bir oyun başlatır.".to_string()
            }
        }
        UiAction::ToggleHighContrastSymbols => {
            "★ YÜKSEK KONTRASTLI TEHLİKE SEMBOLLERİ (▲)\nHaritadaki tehlikeli veya istikrarsız evrenlerin üzerinde ek görsel uyarı üçgenleri gösterilmesini açar/kapatır.".to_string()
        }
        UiAction::PrevGuideChapter | UiAction::NextGuideChapter => {
            "★ WİKİ KONUSU DEĞİŞTİR\nKozMO Ansiklopedisi & Wiki içerisindeki 8 detaylı rehber bölümü arasında ileri/geri geçiş yapar.".to_string()
        }
        UiAction::SelectGuideChapter(idx) => {
            let chapters = built_in_guide_chapters();
            if let Some(ch) = chapters.get(idx) {
                format!(
                    "★ WİKİ BÖLÜM {}: {}\nBu butona tıklayarak '{}' başlıklı detaylı Wiki maddesini okuyabilirsin.",
                    idx + 1,
                    ch.title_tr,
                    ch.title_tr
                )
            } else {
                format!("★ WİKİ BÖLÜM {}\nİlgili Wiki konusunu açar.", idx + 1)
            }
        }
    };

    format!("{base}{live_cost_badge}{status_badge}")
}
