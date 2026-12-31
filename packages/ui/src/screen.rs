use dioxus::prelude::*;
use game::Service;

use crate::absence::AbsenceDialog;
use crate::appearance::use_appearance_provider;
use crate::automation::{use_automation_dialog_provider, Automation};
#[cfg(debug_assertions)]
use crate::fast_forward::FastForward;
use crate::focus::{use_focus_after, Mounted};
use crate::game_state::use_game_provider;
use crate::headline::Headline;
use crate::panels::{use_shown_panel_provider, KeyFigures, PanelList};
use crate::service_block::ServiceBlock;
use crate::shape::Shape;
use crate::sound::use_sound_provider;
use crate::strip::Strip;
use crate::too_narrow::TooNarrow;

const THEME_CSS: Asset = asset!("/assets/styling/theme.css");
const SCREEN_CSS: Asset = asset!("/assets/styling/screen.css");

/// The whole folder is an asset so that the font licenses ship with the fonts.
const FONTS: Asset = asset!("/assets/fonts");

/// Lets the page reach every edge of a phone's screen. Only then do browsers say how much of each
/// edge the phone takes for itself, which `theme.css` passes on. The page that `dx` generates has
/// the tag already, and a second one isn't reliably combined with it.
const USE_WHOLE_SCREEN: &str = r#"
const viewport = document.querySelector("meta[name=viewport]");
if (viewport) viewport.content += ", viewport-fit=cover";
"#;

/// The game's only screen. It places the regions; each region owns its contents and styles.
///
/// The stylesheets choose between a full and a compact layout by the space there is. Both are made
/// of the same elements, so nothing the player is doing is lost when the space changes, such as
/// when a keyboard opens over a tablet.
#[component]
pub fn GameScreen() -> Element {
    let game = use_game_provider();
    use_sound_provider(game);
    use_shown_panel_provider();
    let appearance = use_appearance_provider();
    let automation_dialog = use_automation_dialog_provider();

    use_hook(|| document::eval(USE_WHOLE_SCREEN));

    let is_returning = use_memo(move || game.absence().is_some());
    let mut screen = use_signal(|| Mounted::None);
    // The focus may have been anywhere before the player went away, so they start from the top.
    use_focus_after(is_returning.into(), screen);

    #[cfg(debug_assertions)]
    let development_tools = rsx! {
        FastForward {}
    };
    #[cfg(not(debug_assertions))]
    let development_tools = rsx! {};

    rsx! {
        Fonts {}
        document::Stylesheet { href: THEME_CSS }
        document::Stylesheet { href: SCREEN_CSS }

        main {
            class: "screen",
            "data-appearance": appearance().name(),
            tabindex: -1,
            onmounted: move |event| screen.set(Some(event.data())),
            // Left out rather than false, because the attribute counts whatever its value is.
            inert: (automation_dialog.is_open() || is_returning()).then_some(true),
            Headline {}
            PanelList {}
            ServiceBlock { service: Service::Cooling }
            ServiceBlock { service: Service::Fabrication }
            Shape {}
            ServiceBlock { service: Service::LifeSupport }
            {development_tools}
            Strip {}
            KeyFigures {}
        }
        // The news comes first. An open automation dialog comes back after it.
        if is_returning() {
            AbsenceDialog {}
        } else {
            Automation {}
        }
        TooNarrow {}
    }
}

/// Font faces are declared here rather than in a stylesheet because only `asset!` knows the
/// bundled folder's hashed name.
#[component]
fn Fonts() -> Element {
    let css = format!(
        r#"@font-face {{
    font-family: "Anybody";
    src: url("{FONTS}/Anybody.woff2") format("woff2");
    font-weight: 100 900;
    font-stretch: 50% 150%;
    font-display: swap;
}}
@font-face {{
    font-family: "Instrument Sans";
    src: url("{FONTS}/InstrumentSans.woff2") format("woff2");
    font-weight: 400 700;
    font-stretch: 75% 100%;
    font-display: swap;
}}"#
    );

    rsx! {
        document::Style { {css} }
    }
}
