//! Recording mode for the README videos: `KOZMO_DEMO=trailer` (about 70 s) or
//! `KOZMO_DEMO=gameplay` (about 4 min). The game plays itself through the real
//! buttons: a visible cursor glides to a button or universe, "clicks" it (the same
//! `Activate` event a mouse press sends) and captions explain what happens. Without
//! the environment variable nothing here runs.

// Bevy queries over several overlay markers need their With/Without filters spelled out.
#![allow(clippy::type_complexity)]

use super::*;

/// What the director does at one moment of the script.
#[derive(Clone, Copy, Debug)]
enum Act {
    /// Large centred title card: (title, subtitle, seconds).
    Card(&'static str, &'static str, f32),
    /// Lower-third caption: (text, seconds).
    Note(&'static str, f32),
    /// Glide to the button carrying this action and press it.
    Click(UiAction),
    /// Glide to a universe on the map and select it.
    Pick(Target),
    /// Smoothly change the camera zoom.
    Zoom(f32),
    /// Turn the adaptive player (who keeps spreading faith) on or off.
    AutoPlay(bool),
    /// Close the game (the recorder stops with it).
    Quit,
}

#[derive(Clone, Copy, Debug)]
enum Target {
    /// The universe where the player is strongest.
    Home,
    /// The best next universe to convert.
    Frontier,
    /// A universe held by a rival deity.
    Rival,
}

#[derive(Resource)]
struct Demo {
    script: Vec<(f32, Act)>,
    next: usize,
    clock: f32,
    /// Cursor position in UI (logical, unscaled) pixels.
    cursor: Vec2,
    glide: Option<Glide>,
    card_left: f32,
    note_left: f32,
    auto: bool,
    auto_timer: f32,
    auto_round: u32,
    /// Round in which the current target universe was chosen.
    focus_since: u32,
    click_flash: f32,
}

#[derive(Clone, Copy)]
struct Glide {
    from: Vec2,
    to: Vec2,
    t: f32,
    then: Pending,
}

#[derive(Clone, Copy)]
enum Pending {
    Press(Entity),
    Select(u32),
}

#[derive(Component)]
struct DemoCursor;
#[derive(Component)]
struct DemoCard;
#[derive(Component)]
struct DemoCardTitle;
#[derive(Component)]
struct DemoCardSub;
#[derive(Component)]
struct DemoNote;
#[derive(Component)]
struct DemoNoteText;

const GLIDE_SECS: f32 = 0.6;

pub(super) struct DemoPlugin;

impl Plugin for DemoPlugin {
    fn build(&self, app: &mut App) {
        let script = match std::env::var("KOZMO_DEMO").ok().as_deref() {
            Some("trailer") => trailer(),
            Some("gameplay") => gameplay(),
            _ => return,
        };
        app.insert_resource(Demo {
            script,
            next: 0,
            clock: 0.0,
            cursor: Vec2::new(900.0, 520.0),
            glide: None,
            card_left: 0.0,
            note_left: 0.0,
            auto: false,
            auto_timer: 0.0,
            auto_round: 0,
            focus_since: 0,
            click_flash: 0.0,
        })
        .add_systems(
            Startup,
            (spawn_demo_overlay.after(setup_cosmic_ui), prepare_demo),
        )
        .add_systems(Update, (run_demo, draw_demo_overlay).chain());
    }
}

fn trailer() -> Vec<(f32, Act)> {
    use Act::*;
    vec![
        (
            0.3,
            Card("KozMO", "Altmış evren. Dokuz tanrı. Bir uyanış.", 4.4),
        ),
        (5.0, Click(UiAction::MainMenuStartNewGame)),
        (6.2, Zoom(2.0)),
        (
            6.8,
            Note("Her evren yaşayan bir dünya: inanç, ruh ve öz akar.", 4.0),
        ),
        (11.2, Zoom(1.0)),
        (11.6, Pick(Target::Home)),
        (
            13.0,
            Note("Kehanet yay, inananları topla, evrenlere hâkim ol.", 5.0),
        ),
        (13.4, Click(UiAction::SetSpeed(SimSpeed::Fast2x))),
        (14.2, AutoPlay(true)),
        (27.0, Zoom(1.45)),
        (
            27.5,
            Note("Her tanrının kendi rengi, kendi toprağı var.", 4.5),
        ),
        (33.0, Click(UiAction::SelectTab(InspectorTab::Deities))),
        (34.5, Click(UiAction::SelectPantheonDeity(1))),
        (36.5, Click(UiAction::SelectPantheonDeity(3))),
        (
            38.5,
            Note(
                "Sekiz rakip tanrı, her birinin efsanesi ve imza mucizesi.",
                4.5,
            ),
        ),
        (40.5, Click(UiAction::SelectPantheonDeity(0))),
        (43.5, Click(UiAction::SelectTab(InspectorTab::Universe))),
        (45.0, Click(UiAction::CycleMapOverlayMode)),
        (
            45.5,
            Note("Haritayı hâkimiyet, ekonomi ve tehlike gözüyle oku.", 4.0),
        ),
        (48.5, Click(UiAction::CycleMapOverlayMode)),
        (51.0, Click(UiAction::CycleMapOverlayMode)),
        (53.5, Click(UiAction::CycleMapOverlayMode)),
        (56.0, Zoom(1.9)),
        (56.5, AutoPlay(false)),
        (
            57.5,
            Card(
                "KozMO v0.3.0",
                "Linux ve Windows · github.com/Padrosum/KozMO",
                6.0,
            ),
        ),
        (64.5, Quit),
    ]
}

fn gameplay() -> Vec<(f32, Act)> {
    use Act::*;
    let mut s: Vec<(f32, Act)> = vec![
        (
            0.3,
            Card("KozMO", "Oynanış turu · yaklaşık dört dakika", 3.6),
        ),
        (
            4.2,
            Note("Ana menü: ilah adını seç, senaryoyu başlat.", 3.2),
        ),
        (5.0, Click(UiAction::CycleRandomDeityName)),
        (7.5, Click(UiAction::MainMenuStartNewGame)),
        (
            9.0,
            Note(
                "Üst çubuk: Ruh, Nüfuz ve Kozmik Öz, yanında tur başı gelir.",
                4.5,
            ),
        ),
        (14.0, Zoom(1.9)),
        (
            14.5,
            Note(
                "Altmış evren geçitlerle bağlı. Çoğu henüz keşfedilmedi.",
                4.5,
            ),
        ),
        (19.5, Zoom(1.0)),
        (20.0, Pick(Target::Home)),
        (
            21.0,
            Note(
                "Sağ panel seçili evreni anlatır: istikrar, tehlike, aidiyet.",
                5.0,
            ),
        ),
        (26.5, Pick(Target::Frontier)),
        (
            27.5,
            Note(
                "Kehanet Yay her keşfedilmiş evrende açıktır: nüfuzunu artırır.",
                5.0,
            ),
        ),
        (28.5, Click(UiAction::SpreadProphecy)),
        (31.0, Click(UiAction::SpreadProphecy)),
        (33.5, Click(UiAction::SetSpeed(SimSpeed::Fast2x))),
        (
            34.0,
            Note("Zaman akar; rakip tanrılar da hamle yapar.", 4.0),
        ),
        (35.0, AutoPlay(true)),
        (
            45.0,
            Note("Bir evrende baskın olunca hâkimiyet emirleri açılır.", 5.0),
        ),
        (58.0, Zoom(1.4)),
        (
            58.5,
            Note(
                "Sınırlar: her tanrının toprağı kendi renginde çizilir.",
                5.0,
            ),
        ),
        (
            66.0,
            Note(
                "Altın çift çizgi senin toprağın; mührün hâkim olduğun evrenlerde.",
                5.5,
            ),
        ),
        (75.0, Zoom(1.0)),
        (76.0, Click(UiAction::SelectTab(InspectorTab::Powers))),
        (
            77.0,
            Note(
                "Güçler: beş ağaç, her biri yeni emirler ve kalıcı bonuslar.",
                5.0,
            ),
        ),
        (
            79.0,
            Click(UiAction::UnlockNextInTree(PowerTree::FaithDominion)),
        ),
        (
            82.0,
            Click(UiAction::UnlockNextInTree(PowerTree::SoulHarvest)),
        ),
        (86.0, Click(UiAction::SelectTab(InspectorTab::Deities))),
        (
            87.0,
            Note("Tanrılar: panteonun efsaneleri, diplomasi ve savaş.", 5.0),
        ),
        (89.0, Click(UiAction::SelectPantheonDeity(1))),
        (92.0, Click(UiAction::SelectPantheonDeity(4))),
        (95.0, Click(UiAction::SelectPantheonDeity(6))),
        (98.0, Click(UiAction::FocusRivalUniverse)),
        (
            99.0,
            Note(
                "Rakibin kalesini haritada bul, harç iste ya da ateşkes öner.",
                5.0,
            ),
        ),
        (102.0, Click(UiAction::SelectPantheonDeity(0))),
        (105.0, Click(UiAction::SelectTab(InspectorTab::Universe))),
        (106.0, Pick(Target::Home)),
        (107.0, Click(UiAction::InvokeSignature)),
        (
            108.0,
            Note(
                "İmza mucizesi: yalnız sana özgü, bekleme süreli bir güç.",
                5.0,
            ),
        ),
        (118.0, Click(UiAction::CycleMapOverlayMode)),
        (
            118.5,
            Note("Katmanlar: ilahi hâkimiyet, ekonomi, tehlike.", 4.5),
        ),
        (122.0, Click(UiAction::CycleMapOverlayMode)),
        (126.0, Click(UiAction::CycleMapOverlayMode)),
        (130.0, Click(UiAction::CycleMapOverlayMode)),
        (132.0, Click(UiAction::SetSpeed(SimSpeed::Ultra5x))),
        (
            132.5,
            Note("Hızı artır: imparatorluk büyür, sınırlar kayar.", 5.0),
        ),
        (142.0, Pick(Target::Rival)),
        (
            143.0,
            Note("Rakibin evreni: isyan çıkar ya da rakip ilahı vur.", 4.5),
        ),
        (150.0, Zoom(1.6)),
        (165.0, Zoom(1.0)),
        (
            166.0,
            Click(UiAction::SelectTab(InspectorTab::VictoryAndLedger)),
        ),
        (
            167.0,
            Note("Zafer: hâkimiyet, aşkınlık ya da yaratım yolu.", 5.0),
        ),
        (
            175.0,
            Click(UiAction::SelectTab(InspectorTab::GuideAndTutorial)),
        ),
        (
            176.0,
            Note("Wiki: oyunun tüm kuralları oyunun içinde.", 4.5),
        ),
        (183.0, Click(UiAction::SelectTab(InspectorTab::Universe))),
        (184.0, Click(UiAction::CycleUiTheme)),
        (
            184.5,
            Note("Dört taş teması: Bazalt, Obsidyen, Kil, Kireçtaşı.", 5.0),
        ),
        (188.0, Click(UiAction::CycleUiTheme)),
        (192.0, Click(UiAction::CycleUiTheme)),
        (196.0, Click(UiAction::CycleUiTheme)),
        (205.0, Zoom(1.7)),
        (
            205.5,
            Note(
                "Her oyun aynı tohumdan aynı başlar; kararların farkı yaratır.",
                5.0,
            ),
        ),
        (220.0, Zoom(1.0)),
        (226.0, AutoPlay(false)),
        (227.0, Click(UiAction::SetSpeed(SimSpeed::Paused))),
        (
            228.0,
            Card(
                "KozMO v0.3.0",
                "Linux ve Windows · github.com/Padrosum/KozMO",
                7.0,
            ),
        ),
        (236.0, Quit),
    ];
    s.sort_by(|a, b| a.0.total_cmp(&b.0));
    s
}

/// Recording setup: the endless-pool scenario (no defeat can cut the video short)
/// and no OS cursor (the demo draws its own).
fn prepare_demo(
    mut runtime: ResMut<GameRuntimeState>,
    mut cursor: Query<&mut bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
) {
    if let Some(idx) = built_in_scenarios()
        .iter()
        .position(|s| s.config.game_mode == dominion_sim::GameMode::SandboxEndlessPool)
    {
        runtime.active_scenario_index = idx;
    }
    for mut c in &mut cursor {
        c.visible = false;
    }
}

fn spawn_demo_overlay(mut commands: Commands) {
    // Title card.
    commands
        .spawn((
            DemoCard,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(900),
            Pickable::IGNORE,
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10),
                    padding: UiRect::axes(px(56), px(28)),
                    border: UiRect::vertical(px(1)),
                    ..default()
                },
                BackgroundColor(COL_BG_VOID.with_alpha(0.86)),
                BorderColor::all(COL_HAIRLINE),
            ))
            .with_children(|card| {
                card.spawn((
                    DemoCardTitle,
                    HeadingText,
                    label("", 64.0, COL_TEXT_PRIMARY),
                ));
                card.spawn(carved_rule());
                card.spawn((DemoCardSub, label("", TS_TITLE, COL_ACCENT_GOLD)));
            });
        });
    // Lower-third caption, above the event log.
    commands
        .spawn((
            DemoNote,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(178),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(900),
            Pickable::IGNORE,
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    padding: UiRect::axes(px(22), px(10)),
                    border: UiRect::left(px(3)),
                    ..default()
                },
                BackgroundColor(COL_BG_VOID.with_alpha(0.9)),
                BorderColor::all(COL_ACCENT_GOLD),
            ))
            .with_children(|n| {
                n.spawn((DemoNoteText, label("", TS_TITLE, COL_TEXT_PRIMARY)));
            });
        });
    // The cursor: an ochre ring with a dot, the "hand" of the player.
    commands
        .spawn((
            DemoCursor,
            Node {
                position_type: PositionType::Absolute,
                width: px(26),
                height: px(26),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::MAX,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor::all(COL_ACCENT_GOLD),
            BackgroundColor(COL_ACCENT_GOLD.with_alpha(0.12)),
            GlobalZIndex(1000),
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            c.spawn((
                Node {
                    width: px(6),
                    height: px(6),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(COL_TEXT_PRIMARY),
            ));
        });
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Player influence target used to decide which universe to convert next.
fn frontier(runtime: &GameRuntimeState) -> Option<u32> {
    let sim = &runtime.sim;
    // Defend first: a universe we hold whose grip is slipping.
    if let Some(u) = sim
        .universes
        .iter()
        .filter(|u| !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID))
        .filter(|u| u.influence_of(PLAYER_DEITY_ID) < 75.0)
        .min_by(|a, b| {
            a.influence_of(PLAYER_DEITY_ID)
                .total_cmp(&b.influence_of(PLAYER_DEITY_ID))
        })
    {
        return Some(u.id);
    }
    let held: Vec<u32> = sim
        .universes
        .iter()
        .filter(|u| !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID))
        .map(|u| u.id)
        .collect();
    sim.universes
        .iter()
        .filter(|u| !u.is_destroyed && u.discovered_by_player)
        .filter(|u| u.influence_of(PLAYER_DEITY_ID) < 75.0)
        .max_by(|a, b| {
            let score = |u: &dominion_sim::Universe| {
                let near = u
                    .gateways
                    .iter()
                    .any(|g| held.contains(&g.target_universe_id));
                let rival = u
                    .dominant_deity()
                    .filter(|&(d, _)| d != PLAYER_DEITY_ID)
                    .map_or(0.0, |(_, inf)| inf);
                u.influence_of(PLAYER_DEITY_ID) - 0.6 * rival + if near { 25.0 } else { 0.0 }
            };
            score(a).total_cmp(&score(b))
        })
        .map(|u| u.id)
}

fn pick_target(runtime: &GameRuntimeState, target: Target) -> Option<u32> {
    let sim = &runtime.sim;
    match target {
        Target::Home => sim
            .universes
            .iter()
            .filter(|u| !u.is_destroyed)
            .max_by(|a, b| {
                a.influence_of(PLAYER_DEITY_ID)
                    .total_cmp(&b.influence_of(PLAYER_DEITY_ID))
            })
            .map(|u| u.id),
        Target::Frontier => frontier(runtime),
        Target::Rival => sim
            .universes
            .iter()
            .find(|u| {
                !u.is_destroyed
                    && u.discovered_by_player
                    && u.dominant_deity()
                        .is_some_and(|(d, _)| d != PLAYER_DEITY_ID)
            })
            .map(|u| u.id),
    }
}

type ButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static UiAction,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static InheritedVisibility,
    ),
    With<Button>,
>;

/// Centre of the visible button for `action`, in UI (unscaled logical) pixels.
fn find_button(q: &ButtonQuery, action: UiAction, to_ui: f32) -> Option<(Entity, Vec2)> {
    let want = format!("{action:?}");
    q.iter()
        .filter(|(_, a, node, _, vis)| vis.get() && node.size().x > 1.0 && format!("{a:?}") == want)
        .map(|(e, _, _, gt, _)| (e, gt.translation * to_ui))
        .next()
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters
fn run_demo(
    time: Res<Time>,
    mut demo: ResMut<Demo>,
    mut runtime: ResMut<GameRuntimeState>,
    mut commands: Commands,
    q_buttons: ButtonQuery,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<crate::map::CosmicMapCamera>>,
    ui_scale: Res<UiScale>,
    mut card_title: Single<&mut Text, (With<DemoCardTitle>, Without<DemoCardSub>)>,
    mut card_sub: Single<&mut Text, (With<DemoCardSub>, Without<DemoCardTitle>)>,
    mut note_text: Single<
        &mut Text,
        (
            With<DemoNoteText>,
            Without<DemoCardTitle>,
            Without<DemoCardSub>,
        ),
    >,
    mut app_exit: MessageWriter<AppExit>,
) {
    let dt = time.delta_secs().min(0.1);
    demo.clock += dt;
    demo.card_left -= dt;
    demo.note_left -= dt;
    demo.click_flash = (demo.click_flash - dt * 3.0).max(0.0);
    // Physical pixels -> UI pixels, and logical (viewport) -> UI pixels.
    let phys_to_ui = 1.0 / (window.scale_factor() * ui_scale.0);
    let logical_to_ui = 1.0 / ui_scale.0;
    let (cam, cam_gt) = *camera;
    let universe_ui_pos = |runtime: &GameRuntimeState, id: u32| {
        let u = runtime.sim.universes.get(id as usize)?;
        cam.world_to_viewport(cam_gt, Vec3::new(u.position[0], u.position[1], 0.0))
            .ok()
            .map(|p| p * logical_to_ui)
    };

    // Move the cursor; on arrival perform the pending click.
    if let Some(mut glide) = demo.glide {
        glide.t += dt / GLIDE_SECS;
        demo.cursor = glide.from.lerp(glide.to, ease(glide.t));
        if glide.t >= 1.0 {
            demo.glide = None;
            demo.click_flash = 1.0;
            match glide.then {
                Pending::Press(entity) => commands.trigger(Activate { entity }),
                Pending::Select(id) => {
                    runtime.selected_universe_id = id;
                    runtime.inspected_gateway = None;
                    runtime.spawn_universe_vfx(id, MapVfxKind::SelectionPulse, 0.85);
                    if let Some((pos, name)) = runtime
                        .sim
                        .universes
                        .get(id as usize)
                        .map(|u| (Vec2::new(u.position[0], u.position[1]), u.name.clone()))
                    {
                        runtime.camera_snap_target = Some(pos);
                        runtime.status_message = format!("{name} seçildi.");
                    }
                    runtime.play_sfx(CosmicSfxKind::UniverseSelect);
                }
            }
        } else {
            demo.glide = Some(glide);
        }
        return;
    }

    let start_glide = |demo: &mut Demo, to: Vec2, then: Pending| {
        demo.glide = Some(Glide {
            from: demo.cursor,
            to,
            t: 0.0,
            then,
        });
    };

    // Scripted beats.
    if let Some(&(at, act)) = demo.script.get(demo.next) {
        if demo.clock >= at {
            demo.next += 1;
            match act {
                Act::Card(title, sub, secs) => {
                    **card_title = Text::new(title);
                    **card_sub = Text::new(sub);
                    demo.card_left = secs;
                }
                Act::Note(text, secs) => {
                    **note_text = Text::new(text);
                    demo.note_left = secs;
                }
                Act::Click(action) => {
                    if let Some((entity, pos)) = find_button(&q_buttons, action, phys_to_ui) {
                        start_glide(&mut demo, pos, Pending::Press(entity));
                    }
                }
                Act::Pick(target) => {
                    if let Some(id) = pick_target(&runtime, target) {
                        if let Some(pos) = universe_ui_pos(&runtime, id) {
                            start_glide(&mut demo, pos, Pending::Select(id));
                        }
                    }
                }
                Act::Zoom(z) => runtime.camera_zoom_target = Some(z),
                Act::AutoPlay(on) => demo.auto = on,
                Act::Quit => {
                    app_exit.write(AppExit::Success);
                }
            }
            return;
        }
    }

    // Adaptive player between beats: select a universe, then act on it.
    if !demo.auto || runtime.show_main_menu {
        return;
    }
    demo.auto_timer -= dt;
    if demo.auto_timer > 0.0 {
        return;
    }
    demo.auto_timer = 0.55;
    demo.auto_round += 1;

    // Answer an open dilemma first.
    if let Some(d) = runtime.sim.active_dilemma.as_ref() {
        let uid = d.universe_id;
        if runtime.selected_universe_id != uid {
            if let Some(pos) = universe_ui_pos(&runtime, uid) {
                start_glide(&mut demo, pos, Pending::Select(uid));
                return;
            }
        }
        let choice = UiAction::ResolveDilemmaChoice(demo.auto_round.is_multiple_of(2));
        if let Some((entity, pos)) = find_button(&q_buttons, choice, phys_to_ui) {
            start_glide(&mut demo, pos, Pending::Press(entity));
            return;
        }
    }

    let sel = runtime.selected_universe_id;
    let sel_held = runtime
        .sim
        .universes
        .get(sel as usize)
        .is_some_and(|u| u.is_dominated_by(PLAYER_DEITY_ID));
    // Every few rounds move on to the next frontier universe.
    // Stay on one universe until it is held securely, then move on.
    let secure = runtime.sim.universes.get(sel as usize).is_none_or(|u| {
        u.is_destroyed
            || !u.discovered_by_player
            || (u.is_dominated_by(PLAYER_DEITY_ID) && u.influence_of(PLAYER_DEITY_ID) >= 75.0)
    });
    let rounds_on_target = demo.auto_round.saturating_sub(demo.focus_since);
    if (secure && rounds_on_target >= 2) || rounds_on_target >= 24 {
        if let Some(id) = frontier(&runtime).filter(|&id| id != sel) {
            if let Some(pos) = universe_ui_pos(&runtime, id) {
                demo.focus_since = demo.auto_round;
                start_glide(&mut demo, pos, Pending::Select(id));
                return;
            }
        }
    }
    let menu: &[UiAction] = if sel_held {
        &[
            UiAction::SpreadProphecy,
            UiAction::BestowMiracle,
            UiAction::SpreadProphecy,
            UiAction::HarvestSouls,
        ]
    } else {
        &[
            UiAction::SpreadProphecy,
            UiAction::SmiteRival,
            UiAction::SpreadProphecy,
            UiAction::InciteRebellion,
        ]
    };
    let start = demo.auto_round as usize % menu.len();
    for i in 0..menu.len() {
        let action = menu[(start + i) % menu.len()];
        if is_ui_action_sovereign_locked(&action, &runtime)
            || !can_afford_ui_action(&action, &runtime)
        {
            continue;
        }
        if let Some((entity, pos)) = find_button(&q_buttons, action, phys_to_ui) {
            start_glide(&mut demo, pos, Pending::Press(entity));
            return;
        }
    }
}

fn draw_demo_overlay(
    demo: Res<Demo>,
    mut q_cursor: Query<
        (&mut Node, &mut UiTransform),
        (With<DemoCursor>, Without<DemoCard>, Without<DemoNote>),
    >,
    mut q_card: Query<&mut Visibility, (With<DemoCard>, Without<DemoNote>, Without<DemoCursor>)>,
    mut q_note: Query<&mut Visibility, (With<DemoNote>, Without<DemoCard>, Without<DemoCursor>)>,
) {
    for (mut node, mut tf) in &mut q_cursor {
        node.left = px(demo.cursor.x - 13.0);
        node.top = px(demo.cursor.y - 13.0);
        tf.scale = Vec2::splat(1.0 + 0.45 * demo.click_flash);
    }
    let show = |v: &mut Visibility, on: bool| {
        let want = if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *v != want {
            *v = want;
        }
    };
    for mut v in &mut q_card {
        show(&mut v, demo.card_left > 0.0);
    }
    for mut v in &mut q_note {
        show(&mut v, demo.note_left > 0.0 && demo.card_left <= 0.0);
    }
}
