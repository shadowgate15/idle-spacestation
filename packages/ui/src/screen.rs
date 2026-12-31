use dioxus::prelude::*;
use game::Service;

use crate::absence::AbsenceDialog;
use crate::appearance::use_appearance_provider;
use crate::automation::{use_automation_dialog_provider, Automation};
#[cfg(debug_assertions)]
use crate::fast_forward::FastForward;
use crate::focus::{focus, Mounted};
use crate::game_state::use_game_provider;
use crate::headline::Headline;
use crate::service_block::ServiceBlock;
use crate::shape::Shape;
use crate::strip::Strip;

const THEME_CSS: Asset = asset!("/assets/styling/theme.css");
const SCREEN_CSS: Asset = asset!("/assets/styling/screen.css");

/// The whole folder is an asset so that the font licenses ship with the fonts.
const FONTS: Asset = asset!("/assets/fonts");

/// The game's only screen. It places the regions; each region owns its contents and styles.
#[component]
pub fn GameScreen() -> Element {
    let game = use_game_provider();
    let appearance = use_appearance_provider();
    let automation_dialog = use_automation_dialog_provider();

    let is_returning = use_memo(move || game.absence().is_some());
    let mut screen = use_signal(|| Mounted::None);
    let mut was_returning = use_signal(|| false);
    // The focus may have been anywhere before the player went away, so they start from the top. An
    // effect runs once the screen is updated, and until then it can't have the focus.
    use_effect(move || {
        let is_returning = is_returning();
        if was_returning.replace(is_returning) && !is_returning {
            focus(screen.peek().clone());
        }
    });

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
            ServiceBlock { service: Service::Cooling }
            ServiceBlock { service: Service::Fabrication }
            Shape {}
            ServiceBlock { service: Service::LifeSupport }
            {development_tools}
            Strip {}
        }
        // The news comes first. An open automation dialog comes back after it.
        if is_returning() {
            AbsenceDialog {}
        } else {
            Automation {}
        }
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
