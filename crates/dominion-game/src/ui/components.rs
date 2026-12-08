//! Marker components and the `UiAction` button vocabulary.

use super::*;

#[derive(Component)]
pub(super) struct MainMenuActionButton;

#[derive(Component)]
pub(super) struct TutorialBannerContainer;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum TopResourceCardKind {
    DeityIdentityAndTurn,
    TurnAndSpeed,
    Souls,
    Influence,
    Essence,
    DominionAndVictory,
}

#[derive(Component)]
pub(super) struct LeftPoolSummaryText;

#[derive(Component)]
pub(super) struct LeftQuickSlotButton(pub(super) usize);

#[derive(Component)]
pub(super) struct LeftQuickSlotLabel(pub(super) usize);

#[derive(Component)]
pub(super) struct RightTutorialBannerText;

#[derive(Component)]
pub(super) struct RightTutorialButtonsRow;

#[derive(Component)]
pub(super) struct InspectorBarLabel(pub(super) usize);

#[derive(Component)]
pub(super) struct InspectorBarFill(pub(super) usize);

#[derive(Component)]
pub(super) struct RightInspectorBodyText;

#[derive(Component)]
pub(super) struct UniverseSovereigntyBannerText;

#[derive(Component)]
pub(super) struct BottomEventLogText;

/// "Bu tur" column next to the event log: gains, losses, income, top threat.
#[derive(Component)]
pub(super) struct TurnSummaryText;

#[derive(Component)]
pub(super) struct TabContainer(pub(super) InspectorTab);

#[derive(Component)]
pub(super) struct DilemmaButtonRow;

#[derive(Component)]
pub(super) struct EndgameModalOverlay;

#[derive(Component)]
pub(super) struct EndgameModalBodyText;

#[derive(Component)]
pub(super) struct MainMenuOverlay;

#[derive(Component)]
pub(super) struct MainMenuIntroPanel;

#[derive(Component)]
pub(super) struct GameplayHudLayer;

#[derive(Component)]
pub(super) struct MainMenuDeityNameText;

#[derive(Component)]
pub(super) struct MainMenuScenarioText;

#[derive(Component)]
pub(super) struct MainMenuSettingsContainer;

#[derive(Component)]
pub(super) struct MainMenuSettingsText;

#[derive(Component)]
pub(super) struct ButtonHoverTooltipOverlay;

#[derive(Component)]
pub(super) struct ButtonHoverTooltipText;

/// Faz 4.3 pantheon card parts (right inspector, Deities tab).
#[derive(Component)]
pub(super) struct PantheonCard;

#[derive(Component)]
pub(super) struct PantheonSigilImage;

#[derive(Component)]
pub(super) struct PantheonSignatureIcon;

#[derive(Component)]
pub(super) struct PantheonHeaderText;

#[derive(Component)]
pub(super) struct PantheonLoreText;

#[derive(Component)]
pub(super) struct PantheonSignatureText;

/// Small sigil inside a deity selection chip.
#[derive(Component)]
pub(super) struct DeityChip(pub(super) u32);

/// Player's sigil in the top bar.
#[derive(Component)]
pub(super) struct TopBarPlayerSigil;

/// Forces the bold face on a text regardless of its size (section titles).
#[derive(Component)]
pub(super) struct HeadingText;

/// Victory progress card; shown on the Universe and Victory tabs only.
#[derive(Component)]
pub(super) struct ProgressBarsCard;

/// Scrollable reading area (inspector / wiki body) that follows the mouse wheel.
#[derive(Component)]
pub(super) struct ScrollableBody;

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum UiAction {
    // Main Menu & Application Controls
    ToggleMainMenu,
    MainMenuStartNewGame,
    ToggleMainMenuSettings,
    CycleRandomDeityName,
    CycleUiTheme,
    CycleMapOverlayMode,
    ToggleAudio,
    ToggleMusic,
    ToggleBackgroundOptimization,
    ExitGame,
    // Time & Save
    SetSpeed(SimSpeed),
    StepOneTick,
    QuickSave,
    QuickLoad,
    // Left Panel Filters, Sorting & Pagination
    SetOwnershipFilter(OwnershipFilter),
    CycleTypeFilter,
    CycleSortMode,
    PrevPoolPage,
    NextPoolPage,
    SelectFilteredSlot(usize),
    // Right Panel Tab Switching
    SelectTab(InspectorTab),
    // Interactive Tutorial Controls
    ExecuteOrShowTutorialStep,
    ToggleTutorialCollapse,
    ResetTutorial,
    // Universe & Gateway Tab Actions
    SpreadProphecy,
    HarvestSouls,
    BestowMiracle,
    SeedLifeAndOrder,
    StabilizeReality,
    ExtractCosmicEssence,
    EnlightenCivilizations,
    ReshapeUniverseDomain,
    ChannelAmbientEnergy,
    SmiteRival,
    InciteRebellion,
    ScoutRegion,
    OpenConnectedGateways,
    CloseConnectedGateways,
    FocusSelectedUniverse,
    FocusLatestEventUniverse,
    ClearInspectedGateway,
    ResolveDilemmaChoice(bool),
    // Powers Tab: Unlock next tier in tree
    UnlockNextInTree(PowerTree),
    // Deities & Diplomacy Tab
    PrevRivalDeity,
    NextRivalDeity,
    /// Pantheon card focus (0 = the player, 1.. = rivals).
    SelectPantheonDeity(u32),
    /// Player's own signature miracle on the selected universe.
    InvokeSignature,
    FocusRivalUniverse,
    SendDivineGift,
    OfferPact,
    DemandTribute,
    DeclareHolyWar,
    DisruptRivalRitual,
    SealRival,
    // Victory, Ledger & New Game Tab
    ConsecrateSouls,
    AdvanceAscension,
    ContinueInSandbox,
    DismissEndgameModal,
    StartScenario(usize),
    ToggleHighContrastSymbols,
    // Guide & Tutorial Tab
    PrevGuideChapter,
    NextGuideChapter,
    SelectGuideChapter(usize),
    // Display settings (main menu)
    CycleDisplayMode,
    CycleTextScale,
    ToggleBloom,
}
