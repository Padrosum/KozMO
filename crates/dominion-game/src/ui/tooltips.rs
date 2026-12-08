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
                    "Evren yuvası #{}: {}\n\
                    Bu butona tıkladığında harita kamerası doğrudan '{}' evrenine odaklanır ve sağ denetçi panelinde bu evrenin uygarlıklarını, ekonomisini ve emirlerini açar. (Mevcut Nüfuzun: %{:.0} · İstikrar: %{:.0})",
                    slot_idx + 1,
                    u.name,
                    u.name,
                    my_inf,
                    u.stability
                )
            } else {
                format!(
                    "Gizemli evren yuvası #{}\n\
                    Henüz keşfedilmemiş kozmik bölge (#{}). Tıklayarak haritada yerini görebilir, komşu bir hâkim evrenden 'Keşif' veya 'Geçit Aç' emriyle bu evreni açabilirsin.",
                    slot_idx + 1,
                    u.id + 1
                )
            }
        } else {
            "Boş havuz yuvası\nMevcut filtre/sayfa seçiminde bu yuvada gösterilecek evren bulunmuyor.".to_string()
        }
    } else if let Some(action) = action_opt {
        describe_ui_action_tooltip(action, &runtime)
    } else {
        "Etkileşimli buton\nSol tıklayarak bu komutu çalıştırabilirsin.".to_string()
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
        let c = runtime.sim.action_cost(PLAYER_DEITY_ID, &div_act);
        let surcharge = if c != div_act.base_cost(player) {
            format!(
                "\n[Yayılma bedeli: hâkim olmadığın bir evrene uzanıyorsun; {} evrenin için +%{}]",
                runtime.sim.dominated_universe_count(PLAYER_DEITY_ID),
                EXPANSION_COST_PERCENT_PER_UNIVERSE
                    * runtime.sim.dominated_universe_count(PLAYER_DEITY_ID) as i64
            )
        } else {
            String::new()
        };
        format!(
            "\n[Net Maliyet: {} Ruh · {} Nüfuz · {} Kozmik Öz]{surcharge}",
            c.souls, c.influence, c.cosmic_essence
        )
    } else {
        String::new()
    };
    let signature_wait = player.signature_cooldown_remaining(runtime.sim.tick);
    let consecrate_wait = player.consecrate_cooldown_remaining(runtime.sim.tick);
    let wait_badge;
    let status_badge = if matches!(action, UiAction::InvokeSignature) && signature_wait > 0 {
        wait_badge =
            format!("\n[Durum: ◷ TOPLANIYOR: {signature_wait} tur sonra yeniden kullanılabilir]");
        wait_badge.as_str()
    } else if matches!(action, UiAction::ConsecrateSouls) && consecrate_wait > 0 {
        wait_badge =
            format!("\n[Durum: ◷ BEKLEMEDE: {consecrate_wait} tur sonra yeniden kullanılabilir]");
        wait_badge.as_str()
    } else if matches!(action, UiAction::InvokeSignature) && locked {
        "\n[Durum: ⊗ Hedef yok: Önce keşfedilmiş bir evren seç]"
    } else if locked {
        "\n[Durum: ⊗ Hâkimiyet kilitli: Seçili evrende önce Baskın İlah (◆ BİZİM / ★ TAM) olmalısın]"
    } else if !affordable {
        "\n[Durum: ▲ Kaynak yetersiz: Bu emri vermek için biraz daha Ruh / Nüfuz / Öz biriktirmelisin]"
    } else {
        "\n[Durum: ✓ KULLANILABİLİR: Sol tıklayarak hemen uygulayabilirsin]"
    };

    let base = match action {
        UiAction::ToggleMainMenu => {
            "Ana menü (Kısayol: Esc)\nKozMO Ana Menüsünü açar veya kapatır. Buradan ilah adını değiştirebilir, yeni senaryo başlatabilir ve görünüm ayarlarını düzenleyebilirsin.".to_string()
        }
        UiAction::MainMenuStartNewGame => {
            "Yeni oyun başlat\nSeçili senaryo ve belirlediğin İlah Adı ile 60 evrenlik yeni bir KozMO kozmosu oluşturur ve oyunu başlatır.".to_string()
        }
        UiAction::ToggleMainMenuSettings => {
            "Oyun ve görünüm ayarları\nBaşlangıç senaryosunu (Dengeli, Büyük Üstat, Serbest Mod), arayüz temasını ve uzak evren performans optimizasyonunu yapılandırır.".to_string()
        }
        UiAction::CycleRandomDeityName => {
            "Rastgele ilah adı seç\nOyuncu ilah kimliğin için kadim kozmik isim havuzundan rastgele yeni bir isim seçer. Dilersen klavyeden doğrudan yazarak da değiştirebilirsin.".to_string()
        }
        UiAction::CycleUiTheme => {
            format!(
                "Tema değiştir (Kısayol: T · Aktif: {})\nArayüzün ve haritanın taş tonunu değiştirir: Bazalt, Obsidyen, Kil, Kireçtaşı.",
                runtime.theme_name_tr()
            )
        }
        UiAction::CycleMapOverlayMode => {
            format!(
                "Harita katmanı değiştir (Kısayol: M · Aktif: {})\nKozmik haritayı 4 farklı analitik katman (1. Standart Kozmos, 2. İlahi Hâkimiyet & Bloklar, 3. Ekonomi & Ruh Havuzu, 4. İstikrar & Tehlike Isısı) arasında geçirir.",
                runtime.map_overlay_mode.label_tr()
            )
        }
        UiAction::ToggleAudio => {
            format!(
                "Prosedürel kozmik ses sentezleyicisi (Kısayol: V · Durum: {})\nBellek içi çok-harmonikli prosedürel ses sentezleyicisini açar veya kapatır. Kehanet çanları, mucize akorları, ruh sifonu, ilahi darbe ve geçit rezonanslarını gerçek zamanlı üretir.",
                if runtime.audio_enabled { "AÇIK" } else { "KAPALI" }
            )
        }
        UiAction::ToggleMusic => {
            format!(
                "Arka plan müziği \"Kozmik Sükûnet\" (Kısayol: B · Durum: {})\nOyunun kendi kodunda bestelenen ve açılışta sentezlenen, kesintisiz dönen 128 saniyelik ortam müziği: yumuşak pad, bas, FM çanları ve kozmik rüzgâr. Kayıt ya da örnek ses kullanmaz; telifsizdir.",
                if !runtime.audio_enabled {
                    "SES KAPALI"
                } else if runtime.music_enabled {
                    "AÇIK"
                } else {
                    "KAPALI"
                }
            )
        }
        UiAction::ToggleBackgroundOptimization => {
            "Uzak evren arka plan optimizasyonu\nOdak dışındaki uzak evrenlerin simülasyonunu deterministik toplu adımlarla çalıştırarak 60 evrende yüksek FPS ve düşük işlemci kullanımı sağlar.".to_string()
        }
        UiAction::CycleDisplayMode => {
            "Görüntü modu (F11)\nPencere → Kenarsız Tam Ekran → Özel Tam Ekran arasında geçer. Tam ekran modları monitörün yerel çözünürlüğünü (1080p, 2K, 4K) kullanır; arayüz ve harita bu çözünürlüğe göre kendiliğinden ölçeklenir.".to_string()
        }
        UiAction::CycleTextScale => {
            "Yazı ve arayüz boyutu\nOtomatik çözünürlük ölçeğinin üstüne %90–%150 arası kişisel büyütme ekler. Ayar kalıcıdır.".to_string()
        }
        UiAction::ToggleBloom => {
            "Harita ışıması (bloom)\nEvrenlerin, geçitlerin ve mühürlerin çevresine yumuşak bir ışık hâlesi ekler. Zayıf ekran kartlarında kapatabilirsin.".to_string()
        }
        UiAction::ExitGame => {
            "Oyundan çıkış\nKozMO simülasyonunu güvenli biçimde kapatır ve masaüstüne döner.".to_string()
        }
        UiAction::SetSpeed(spd) => {
            format!(
                "Zaman akış hızı: {}\nKozmik simülasyonun akış hızını ayarlar. Duraklatıldığında tüm harita ve geçit animasyonları da tam olarak durur (Kısayollar: Space, 1, 2, 3).",
                spd.label_tr()
            )
        }
        UiAction::StepOneTick => {
            "+1 tur ilerlet (Kısayol: . veya Enter)\nOyun duraklatılmış olsa bile simülasyonu tam olarak 1 kozmik tur ilerletir; ekonomi ve olayları adım adım incelemek için idealdir.".to_string()
        }
        UiAction::QuickSave => {
            "Hızlı kaydet (Kısayol: F5)\nMevcut 60 evreni, 9 ilahı, kaynak defterini ve tarihçeyi diske güvenli (atomik) olarak kaydeder.".to_string()
        }
        UiAction::QuickLoad => {
            "Hızlı yükle (Kısayol: F9)\nEn son kaydedilen KozMO oyun durumunu diskten geri yükler.".to_string()
        }
        UiAction::SetOwnershipFilter(of) => {
            format!(
                "Havuz filtresi: {}\nSol paneldeki 60 evrenlik listeyi yalnızca '{}' durumundaki evrenleri gösterecek şekilde filtreler.",
                of.label_tr(),
                of.label_tr()
            )
        }
        UiAction::CycleTypeFilter => {
            "Evren kategorisi filtresi\nSol havuz listesini evren türlerine göre (Genç, Yükselen, Kadim, Çökmekte Olan, Anomali, Hiçlik) filtreler.".to_string()
        }
        UiAction::CycleSortMode => {
            "Evren sıralama ölçütü\nSol havuzdaki evrenleri Nüfuzumuz, Ruh Havuzu, İstikrar, Tehlike veya Evren No ölçütüne göre sıralar.".to_string()
        }
        UiAction::PrevPoolPage | UiAction::NextPoolPage => {
            "Evren havuzu sayfalama (Kısayol: [ ve ])\nFiltrelenmiş evren listesinin önceki veya sonraki 8'lik sayfasına geçer.".to_string()
        }
        UiAction::SelectFilteredSlot(slot) => {
            format!(
                "Hızlı evren yuvası #{}\nBu yuvadaki evreni seçer ve harita kamerasını üzerine odaklar.",
                slot + 1
            )
        }
        UiAction::SelectTab(tab) => {
            format!(
                "Denetçi sekmesi: {}\nSağ panelde '{}' görünümünü ve ilgili etkileşim butonlarını açar.",
                tab.label_tr(),
                tab.label_tr()
            )
        }
        UiAction::ExecuteOrShowTutorialStep => {
            "Aktif eğitici görevi uygula\nMevcut eğitici adımı senin yerine otomatik olarak gerçekleştirir veya ilgili evreni/sekmeyi açarak ödülü (+Ruh, +Nüfuz, +Öz) kazandırır.".to_string()
        }
        UiAction::ToggleTutorialCollapse => {
            "Görev kutusunu daralt / aç\nSağ üstteki eğitici görev ve ikilem duyuru kutusunu daraltarak denetçi metnine daha fazla yer açar veya tekrar genişletir.".to_string()
        }
        UiAction::ResetTutorial => {
            "Eğitici görevleri sıfırla\n6 adımlı uygulamalı başlangıç görev serisini 1. adımdan tekrar başlatır.".to_string()
        }
        UiAction::SpreadProphecy => {
            "Kehanet yay (Maliyet: 20 Ruh, 25 Nüfuz)\n[Sızma Emri: Her Keşfedilen Evrende Açık]\nSeçili evrende ilahi kehanetler yayarak nüfuzunu +%16 artırır, halkın inanç coşkusunu yükseltir ve evreni hâkimiyetine yaklaştırır.".to_string()
        }
        UiAction::SmiteRival => {
            "Rakip ilahı vur (Maliyet: 75 Ruh, 35 Nüfuz, 10 Öz)\n[Sızma Emri: Her Keşfedilen Evrende Açık]\nSeçili evrendeki baskın rakip ilahın nüfuzunu -%20 kırar ve kendi nüfuzunu +%8 artırır; rakip evrenleri ele geçirmek için kullanılır.".to_string()
        }
        UiAction::InciteRebellion => {
            "İsyan çıkar (Maliyet: 30 Ruh, 40 Nüfuz)\n[Sızma Emri: Her Keşfedilen Evrende Açık]\nEvrendeki ölümlü uygarlıkları mevcut hâkim ilaha karşı ayaklandırır; rakibin nüfuzunu sarsar ve tehlike seviyesini artırır.".to_string()
        }
        UiAction::OpenConnectedGateways => {
            "Boyutsal geçit aç (Maliyet: 40 Ruh, 20 Nüfuz, 10 Öz)\nSeçili evrenden komşu bir evrene kapalı olan boyutsal geçidi açar, hedef evreni keşfeder ve evrenler arası inanç/ruh akışını başlatır.".to_string()
        }
        UiAction::FocusLatestEventUniverse => {
            "Son olay evrenine git (Kısayol: E)\nEn son kozmik olayın veya anomalinin gerçekleştiği evreni anında seçer ve kamerayı oraya odaklar.".to_string()
        }
        UiAction::HarvestSouls => {
            "Ruh hasadı (Maliyet: 25 Nüfuz -> Anında +Ruh)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nEvrende biriken Ruh Havuzunu (Rezervuar) ve ölümlü nüfusun bir kısmını hasat ederek hazinene anında yüksek miktarda Ruh kazandırır.".to_string()
        }
        UiAction::BestowMiracle => {
            "Mucize bahşet (Maliyet: 60 Ruh, 25 Nüfuz)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nEvrene ilahi mucize indirir: İstikrarı +%18, nüfuzunu +%12 artırır, tehlikeyi düşürür ve devam eden isyanları bastırır.".to_string()
        }
        UiAction::ExtractCosmicEssence => {
            "Kozmik öz çıkar (Maliyet: 65 Ruh, 25 Nüfuz -> Anında +Öz)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nEvrenin boyutsal dokusunu damıtarak güç ağaçları ve aşkınlık ritüeli için gereken nadir Kozmik Öz'ü elde eder (İstikrarı biraz düşürür).".to_string()
        }
        UiAction::EnlightenCivilizations => {
            "Uygarlığı aydınlat (Maliyet: 35 Ruh, 20 Nüfuz -> +Öz & +Teknoloji)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nEvrendeki uygarlıklara ilahi bilgelik verir: Teknoloji +16, İnanç +14, İstikrar +8 artar; Bilimsel İlahi Kalkan açar ve anında Kozmik Öz üretir.".to_string()
        }
        UiAction::ReshapeUniverseDomain => {
            "Evren dokusunu dönüştür (Maliyet: 55 Ruh, 25 Nüfuz, 20 Öz)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nEvrenin kozmik türünü bir üst evreye dönüştürür (Hiçlik -> Çökmekte -> Genç -> Yükselen -> Kadim) ve kalıcı Ruh/Öz çarpanlarını büyütür!".to_string()
        }
        UiAction::ChannelAmbientEnergy => {
            "Kozmik rezonans (Maliyet: 30 Nüfuz, 10 Öz -> +Ruh & Komşu Yayılımı)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nEvrenden anında Ruh hasat eder, nüfuzunu +%10 artırır ve açık geçitlerden tüm komşu evrenlere otomatik olarak +%6 inanç yayar.".to_string()
        }
        UiAction::SeedLifeAndOrder => {
            "Yaşam ve düzen tohumla (Maliyet: 110 Ruh, 40 Nüfuz, 25 Öz)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nEvrende yeni bir ölümlü uygarlık kurar veya mevcut uygarlıkların nüfusunu büyütür; İstikrarı +%20 artırır (Yaratım Zaferi için anahtar emirdir).".to_string()
        }
        UiAction::StabilizeReality => {
            "Gerçekliği onar (Maliyet: 85 Ruh, 35 Nüfuz, 20 Öz)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nBoyutsal yırtıkları kapatarak İstikrarı +%26 yükseltir ve Tehlikeyi -%22 düşürür; evrenin hiçliğe çökmesini engeller.".to_string()
        }
        UiAction::ScoutRegion => {
            "Kozmik keşif (Maliyet: 20 Ruh, 20 Nüfuz)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nSeçili evrene bağlı tüm komşu gizemli evrenleri keşfeder ve anında keşif ödülü (+Kozmik Öz) kazandırır.".to_string()
        }
        UiAction::CloseConnectedGateways => {
            "Boyutsal geçidi kapat (Maliyet: 25 Ruh, 25 Nüfuz)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nSeçili evrendeki açık geçidi kapatarak rakip ilahların bu bağlantı üzerinden evrenine inanç sızdırmasını engeller.".to_string()
        }
        UiAction::FocusSelectedUniverse => {
            "İlahi odak kur / kaldır (Kısayol: F)\n[Hâkimiyet Emri: Söz Sahibi Evrenlerde]\nSeçili evreni İlahi Odak noktası yapar: O evrenden elde edilen tüm tur başı Ruh, Nüfuz ve Öz gelirlerini +%25 artırır ve istikrarını korur.".to_string()
        }
        UiAction::ClearInspectedGateway => {
            "Evren görünümüne dön\nGeçit inceleme ekranını kapatır ve seçili evrenin genel detaylarına geri döner.".to_string()
        }
        UiAction::ResolveDilemmaChoice(first) => {
            if let Some(d) = &runtime.sim.active_dilemma {
                if first {
                    format!("İkilem kararı A: {}\nAktif kozmik ikilemde 1. seçeneği uygular: {}", d.choice_a_label, d.description)
                } else {
                    format!("İkilem kararı B: {}\nAktif kozmik ikilemde 2. seçeneği uygular: {}", d.choice_b_label, d.description)
                }
            } else {
                "Kozmik ikilem kararı\nŞu anda bekleyen bir kozmik ikilem yok. Evrenlerde rastgele bir ikilem çıktığında bu butonlarla karar verebilirsin.".to_string()
            }
        }
        UiAction::UnlockNextInTree(tree) => {
            format!(
                "{} ağacını geliştir\nBu güç ağacındaki sıradaki ilahi gücü açar. Her yeni güç açıldığında tüm evrenlerinde anında tek seferlik Kozmik Patlama etkisi yaratır ve kalıcı bonus verir!",
                tree.name_tr()
            )
        }
        UiAction::PrevRivalDeity | UiAction::NextRivalDeity => {
            "Rakip ilah değiştir\nTanrılar Meclisi'ndeki 8 rakip ilah arasında sırayla geçiş yapar.".to_string()
        }
        UiAction::SelectPantheonDeity(d_id) => match runtime.sim.deities.get(d_id as usize) {
            Some(d) => {
                let lore = dominion_content::deity_lore(d.archetype);
                format!(
                    "Panteon: {}: {}\n{}\nİmza Mucizesi: {}: {}",
                    d.name,
                    lore.epithet_tr,
                    lore.domain_tr,
                    lore.signature.name_tr(),
                    lore.signature.effect_tr()
                )
            }
            None => "Panteon\nBu tanrının kartını gösterir.".to_string(),
        },
        UiAction::InvokeSignature => {
            let miracle = player.signature();
            format!(
                "İmza mucizesi: {} (Bekleme: {} tur)\n[Sana özgü yetenek: seçili keşfedilmiş evrende]\n{}",
                miracle.name_tr(),
                miracle.cooldown_ticks(),
                miracle.effect_tr()
            )
        }
        UiAction::FocusRivalUniverse => {
            "Rakibin evrenini haritada bul\nSeçili rakip ilahın hâkim olduğu evrenlerden birini bulur ve harita kamerasını doğrudan o evrene odaklar.".to_string()
        }
        UiAction::SendDivineGift => {
            "Ruh armağanı gönder (Maliyet: 70 Ruh, 5 Öz)\nSeçili rakip ilaha diplomatik armağan göndererek ikili ilişkiyi +28 iyileştirir ve düşmanlığı azaltır.".to_string()
        }
        UiAction::OfferPact => {
            "Ateşkes paktı teklif et (Maliyet: 35 Ruh, 45 Nüfuz)\nİlişkinin -15 veya üzerinde olduğu rakip ilahla karşılıklı saldırmazlık ve işbirliği paktı (+35 İlişki) kurar.".to_string()
        }
        UiAction::DemandTribute => {
            "Haraç iste (Maliyet: 20 Ruh, 35 Nüfuz -> Anında +Ruh & +Öz)\nZayıflamış veya çekinen rakip ilahtan zorla Ruh ve Kozmik Öz haracı tahsil eder (İlişkiyi düşürür).".to_string()
        }
        UiAction::DeclareHolyWar => {
            "Kutsal rekabet ilan et (Maliyet: 60 Ruh, 40 Nüfuz, 10 Öz)\nSeçili rakip ilaha karşı topyekûn kozmik savaş başlatır ve çekişmeli evrenlerdeki nüfuzunu sarsar.".to_string()
        }
        UiAction::DisruptRivalRitual => {
            "Rakip ritüelini sabote et (Maliyet: 220 Ruh, 110 Nüfuz, 45 Öz)\nAşkınlık zaferine yaklaşan rakip ilahın ritüel ilerlemesini anında -%20 geri düşürür.".to_string()
        }
        UiAction::SealRival => {
            "Zayıflamış tanrıyı mühürle (Maliyet: 600 Ruh, 280 Nüfuz, 150 Öz)\nEvren sayısı 1 veya altına (Ebedî Mühür gücüyle 2 veya altına) düşmüş rakip ilahı kalıcı olarak mühürler ve kalan evrenlerini sana devreder!".to_string()
        }
        UiAction::ConsecrateSouls => {
            let (souls_cost, inf_gain) = runtime.sim.consecrate_souls_terms(PLAYER_DEITY_ID);
            format!(
                "Ruh sunusu ({souls_cost} Ruh -> +{inf_gain} Nüfuz · Bekleme: {CONSECRATE_SOULS_COOLDOWN} tur)\nBiriken ruh fazlasını Nüfuza dönüştürür. Ruhun taban bedeli aşınca sunu elindeki ruhun %{CONSECRATE_SOULS_STOCK_PERCENT}'ını alır; büyük birikim daha çok Nüfuz verir ama azalan oranda."
            )
        }
        UiAction::AdvanceAscension => {
            "Aşkınlık ritüelini ilerlet (+%10 İlerleme · Toplam 10 Aşama)\nAşkınlık Zaferi için kozmik ritüeli +%10 ilerletir. %100'e ulaştığında (10 Güç ve 10 Tam Aidiyet ile) oyunu zaferle taçlandırır.".to_string()
        }
        UiAction::ContinueInSandbox => {
            "Sonsuz havuz (sandbox) modunda devam et\nZafer veya yenilgi sonrasında mevcut kozmosta hiçbir tur sınırı olmadan oynamaya devam etmeni sağlar.".to_string()
        }
        UiAction::DismissEndgameModal => {
            "Sonuç penceresini kapat\nZafer/Yenilgi bilgi penceresini kapatarak arka plandaki kozmik haritayı incelemene olanak tanır.".to_string()
        }
        UiAction::StartScenario(idx) => {
            let scenarios = built_in_scenarios();
            if let Some(sc) = scenarios.get(idx) {
                format!(
                    "Senaryo başlat: {} ({})\n{}",
                    sc.title_tr, sc.subtitle_tr, sc.description_tr
                )
            } else {
                "Yeni senaryo başlat\nSeçili senaryo ayarlarıyla yeni bir oyun başlatır.".to_string()
            }
        }
        UiAction::ToggleHighContrastSymbols => {
            "Yüksek kontrastlı tehlike sembolleri (▲)\nHaritadaki tehlikeli veya istikrarsız evrenlerin üzerinde ek görsel uyarı üçgenleri gösterilmesini açar/kapatır.".to_string()
        }
        UiAction::PrevGuideChapter | UiAction::NextGuideChapter => {
            "Wiki konusu değiştir\nKozMO Ansiklopedisi & Wiki içerisindeki 8 detaylı rehber bölümü arasında ileri/geri geçiş yapar.".to_string()
        }
        UiAction::SelectGuideChapter(idx) => {
            let chapters = built_in_guide_chapters();
            if let Some(ch) = chapters.get(idx) {
                format!(
                    "Wiki bölüm {}: {}\nBu butona tıklayarak '{}' başlıklı detaylı Wiki maddesini okuyabilirsin.",
                    idx + 1,
                    ch.title_tr,
                    ch.title_tr
                )
            } else {
                format!("Wiki bölüm {}\nİlgili Wiki konusunu açar.", idx + 1)
            }
        }
    };

    format!("{base}{live_cost_badge}{status_badge}")
}
