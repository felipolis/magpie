//! The tray icon and its menu: the latest clips, pause, the widget, settings
//! and quit.

use magpie_core::{ClipKind, ClipQuery, ClipSummary, Sensitive};
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::commands;
use crate::state::HistoryState;
use crate::updates::UpdateState;
use crate::{popup, settings_window, updates};

const TRAY_ID: &str = "magpie";
const TOOLTIP: &str = "Magpie";
/// How many of the latest clips the menu offers.
const RECENT_CLIPS: u32 = 5;
/// Longest clip label in the menu, in characters.
const LABEL_MAX_CHARS: usize = 40;
const ELLIPSIS: char = '…';

/// Every id in this menu starts with this prefix. Tauri hands the events of
/// all menus, the widget's too, to every menu handler, so each handler keeps
/// to its own ids.
const MENU_PREFIX: &str = "tray:";
const OPEN: &str = "tray:open";
const PAUSE: &str = "tray:pause";
const WIDGET: &str = "tray:widget";
const SETTINGS: &str = "tray:settings";
const UPDATE: &str = "tray:update";
const QUIT: &str = "tray:quit";
/// Menu ids of clips are this prefix followed by the clip id.
const CLIP_PREFIX: &str = "tray:clip:";

pub(crate) fn create(app: &AppHandle) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(TOOLTIP)
        .menu(&menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_icon_event);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Rebuilds the menu so it shows the latest clips and the pause state.
pub(crate) fn refresh(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Err(error) = menu(app).and_then(|menu| tray.set_menu(Some(menu))) {
        tracing::warn!(%error, "the tray menu could not be updated");
    }
}

fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let state = app.state::<HistoryState>();
    let (recent, paused, widget_shown) = {
        let history = state.lock();
        let recent = history
            .list(&ClipQuery::first_page(RECENT_CLIPS))
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "the tray menu shows no clips");
                Vec::new()
            });
        let settings = history.settings();
        (recent, settings.capture_paused, settings.show_widget)
    };

    let open = MenuItem::with_id(app, OPEN, "Open Magpie", true, None::<&str>)?;
    let clips = recent
        .iter()
        .map(|clip| {
            let id = format!("{CLIP_PREFIX}{}", clip.id);
            MenuItem::with_id(app, id, label(clip), true, None::<&str>)
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let pause = CheckMenuItem::with_id(app, PAUSE, "Pause capturing", true, paused, None::<&str>)?;
    let widget = CheckMenuItem::with_id(
        app,
        WIDGET,
        "Show the magpie on screen",
        true,
        widget_shown,
        None::<&str>,
    )?;
    let settings = MenuItem::with_id(app, SETTINGS, "Settings…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT, "Quit Magpie", true, None::<&str>)?;
    let update = app
        .state::<UpdateState>()
        .available()
        .map(|update| {
            let text = format!("Restart to update to {}", update.version);
            MenuItem::with_id(app, UPDATE, text, true, None::<&str>)
        })
        .transpose()?;
    let first_separator = PredefinedMenuItem::separator(app)?;
    let second_separator = PredefinedMenuItem::separator(app)?;

    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&open, &first_separator];
    if !clips.is_empty() {
        items.extend(clips.iter().map(|item| item as &dyn IsMenuItem<Wry>));
        items.push(&second_separator);
    }
    items.extend([&pause as &dyn IsMenuItem<Wry>, &widget, &settings]);
    if let Some(update) = &update {
        items.push(update);
    }
    items.push(&quit);
    Menu::with_items(app, &items)
}

/// A one-line description of a clip for the menu. Secrets are named, never
/// shown.
fn label(clip: &ClipSummary) -> String {
    if let Some(secret) = clip.sensitive {
        return format!("Hidden {}", secret_name(secret));
    }
    let text = match (clip.kind, clip.image) {
        (ClipKind::Image, Some(size)) => format!("Image {} × {}", size.width, size.height),
        (ClipKind::Image, None) => "Image".to_owned(),
        _ => clip.summary.clone(),
    };
    shorten(&text, LABEL_MAX_CHARS)
}

fn secret_name(secret: Sensitive) -> &'static str {
    match secret {
        Sensitive::PrivateKey => "private key",
        Sensitive::ApiKey => "API key",
        Sensitive::Token => "access token",
        Sensitive::CardNumber => "card number",
        Sensitive::Cpf => "CPF",
        Sensitive::Password => "password",
        Sensitive::Secret => "secret",
    }
}

fn shorten(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut short: String = text.chars().take(max_chars - 1).collect();
    short.push(ELLIPSIS);
    short
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature Tauri requires for menu handlers"
)]
fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    if !id.starts_with(MENU_PREFIX) {
        return;
    }
    let result = match id {
        OPEN => {
            popup::show(app);
            Ok(())
        }
        PAUSE => {
            let paused = app.state::<HistoryState>().lock().settings().capture_paused;
            commands::settings::set_capture_paused(app, !paused)
        }
        WIDGET => {
            let shown = app.state::<HistoryState>().lock().settings().show_widget;
            commands::settings::set_widget_visible(app, !shown)
        }
        SETTINGS => settings_window::open(app).map_err(Into::into),
        UPDATE => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = updates::install(&app).await {
                    tracing::error!(%error, "the update could not be installed");
                }
            });
            Ok(())
        }
        QUIT => {
            app.exit(0);
            Ok(())
        }
        id => {
            if let Some(clip) = id.strip_prefix(CLIP_PREFIX).and_then(|id| id.parse().ok()) {
                commands::history::copy(app, magpie_core::ClipId::new(clip), false)
            } else {
                tracing::warn!(id, "unknown tray menu item");
                Ok(())
            }
        }
    };
    if let Err(error) = result {
        tracing::error!(%error, "the tray action failed");
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature Tauri requires for tray handlers"
)]
fn on_icon_event(tray: &TrayIcon, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        popup::show(tray.app_handle());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_labels_are_kept() {
        assert_eq!(shorten("hello", 10), "hello");
    }

    #[test]
    fn long_labels_end_with_an_ellipsis_within_the_limit() {
        let label = shorten("abcdefghij", 5);
        assert_eq!(label, "abcd…");
        assert_eq!(label.chars().count(), 5);
    }
}
