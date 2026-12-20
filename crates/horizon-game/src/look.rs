//! The platform's look, given to the engine's extension point at startup (docs/layers.md): the colours,
//! sizes and fonts of the menus vanilla doesn't have (`docs/design-system.md`). The window icon is
//! branding, so the official executable gives it ([`crate::set_icon_png`]).
use horizon_client::menu_style::{
    Fonts, MenuStyle, Motion, OverlayColours, SettingsColours, Sizes, Surfaces,
};
use horizon_theme as theme;

/// The switch for the menus' look: `vanilla` gives them none, so the settings pages, the HUD
/// kit's tab strip and the overlays draw in the engine's `NEUTRAL` look, the settings pages on
/// vanilla's own surfaces (`docs/ui-kit.md`, "Its look").
const STYLE_VAR: &str = "HORIZON_MENU_STYLE";

/// Give the engine Majestic's menu look; call it once, before the first window opens.
pub(crate) fn give_menus() {
    if std::env::var(STYLE_VAR).is_ok_and(|v| v.eq_ignore_ascii_case("vanilla")) {
        return;
    }
    let (blocks, dark) = (theme::BLOCKS_DARK, theme::DARK);
    horizon_client::menu_style::install(MenuStyle {
        // Majestic Edition: the settings pages in Majestic Launcher's look (the logo's violet and
        // lilac on near-black, `launcher/src/majestic/estilo.rs`), darker over the world than
        // Horizon's glass: the owner asked for a darker background. Every text colour keeps AA on
        // the page colour, and white keeps it on the buttons' violet.
        settings: SettingsColours {
            page: 0x07040d,
            ink: 0xf5f2fb,
            ink_soft: 0xb9aed0,
            muted: 0x877ca0,
            outline: blocks.outline,
            accent: 0xd3a6ff,
            face: 0x9109fa,
            face_hover: 0xae2afb,
            success: blocks.success,
            warn: blocks.warn,
            danger: blocks.danger,
            on_face: 0xffffff,
            veil_alpha: 205,
            glass_alpha: 228,
        },
        overlay: OverlayColours {
            page: dark.page,
            backdrop_muted: theme::BACKDROP_MUTED,
            ink: dark.ink,
            ink_soft: dark.ink_soft,
            rule: dark.rule,
            accent: dark.accent,
            on_accent: dark.on_accent,
            lit: theme::night::NIGHT.accent,
            lit_edge: theme::night::NIGHT.accent_hi,
        },
        sizes: Sizes {
            caption: theme::CAPTION.px,
            label: theme::LABEL.px,
            ui: theme::UI.px,
            body: theme::BODY.px,
            title: theme::TITLE.px,
            display: theme::DISPLAY.px,
            micro: theme::MICRO.px,
            radius: theme::RADIUS,
            radius_plate: theme::RADIUS_PLATE,
            control_large: theme::CONTROL_LARGE,
        },
        fonts: Some(Fonts {
            regular: theme::fonts::GEIST_REGULAR,
            medium: theme::fonts::GEIST_MEDIUM,
            semibold: theme::fonts::GEIST_SEMIBOLD,
            mono: theme::fonts::GEIST_MONO,
        }),
        surfaces: Surfaces::Flat,
        brand: "Majestic",
        motion: Motion {
            ms: theme::MOVE.ms,
            curve: theme::MOVE.curve,
        },
    });
}
