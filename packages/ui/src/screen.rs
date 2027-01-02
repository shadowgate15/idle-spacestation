use std::sync::Arc;

use dioxus::prelude::*;
use game::Service;
use session::{NewerSave, Session, SystemClock};

use crate::appearance::{use_appearance, use_appearance_provider};
use crate::construction_block::ConstructionBlock;
#[cfg(debug_assertions)]
use crate::development_tools::DevelopmentTools;
use crate::dialog::{use_dialogs_provider, ShownDialog};
use crate::game_state::{use_game_provider, use_session};
use crate::headline::Headline;
use crate::panels::{use_shown_panel_provider, KeyFigures, PanelList};
use crate::service_block::ServiceBlock;
use crate::shape::Shape;
use crate::sound::use_sound_provider;
use crate::strip::Strip;
use crate::too_small::TooSmall;
use crate::update_needed::UpdateNeeded;

const THEME_CSS: Asset = asset!("/assets/styling/theme.css");
const SCREEN_CSS: Asset = asset!("/assets/styling/screen.css");

/// The whole folder is an asset so that the font licenses ship with the fonts.
const FONTS: Asset = asset!("/assets/fonts");

/// Everything the player sees: the station's screen, or what to do when this version of the game
/// can't open their save.
#[component]
pub fn GameScreen() -> Element {
    let session = use_session(SystemClock::start);
    use_appearance_provider();
    use_hook(|| document::eval(include_str!("whole_screen.js")));

    rsx! {
        Fonts {}
        document::Stylesheet { href: THEME_CSS }

        match session {
            Ok(session) => rsx! {
                StationScreen { session }
            },
            Err(NewerSave) => rsx! {
                UpdateNeeded {}
            },
        }
    }
}

/// The station's only screen. It places the regions; each region owns its contents and styles.
///
/// The stylesheets choose between the layouts by the space there is. All are made of the same
/// elements, so nothing the player is doing is lost when the space changes, such as when a phone is
/// turned or a keyboard opens over a tablet.
#[component]
fn StationScreen(session: Signal<Arc<Session>>) -> Element {
    let game = use_game_provider(session);
    use_sound_provider(game);
    use_shown_panel_provider();
    let (appearance, _) = use_appearance();
    let dialogs = use_dialogs_provider(game);

    #[cfg(debug_assertions)]
    let development_tools = rsx! {
        DevelopmentTools {}
    };
    #[cfg(not(debug_assertions))]
    let development_tools = rsx! {};

    rsx! {
        document::Stylesheet { href: SCREEN_CSS }

        main {
            class: "screen",
            "data-appearance": appearance().name(),
            tabindex: -1,
            onmounted: move |event| dialogs.set_screen(event),
            // Left out rather than false, because the attribute counts whatever its value is.
            inert: dialogs.is_screen_blocked().then_some(true),
            Headline {}
            PanelList {}
            ServiceBlock { service: Service::Cooling }
            ServiceBlock { service: Service::Fabrication }
            Shape {}
            ServiceBlock { service: Service::LifeSupport }
            ConstructionBlock {}
            {development_tools}
            Strip {}
            KeyFigures {}
        }
        ShownDialog {}
        TooSmall {}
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
