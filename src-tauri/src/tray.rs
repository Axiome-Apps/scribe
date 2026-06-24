/// Gestion du tray icon macOS.
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

use crate::commands::AppState;
use crate::domain::recorder::AudioSources;
use crate::domain::state::RecorderStatus;

pub const TRAY_ID: &str = "scribe-tray";

/// Icône tray 16×16 RGBA générée à la compilation (gris foncé, macOS template-ready).
const fn make_tray_rgba() -> [u8; 16 * 16 * 4] {
    let mut d = [0u8; 16 * 16 * 4];
    let mut i = 0;
    while i < 16 * 16 {
        d[i * 4] = 50;
        d[i * 4 + 1] = 50;
        d[i * 4 + 2] = 50;
        d[i * 4 + 3] = 230;
        i += 1;
    }
    d
}
static TRAY_RGBA: [u8; 16 * 16 * 4] = make_tray_rgba();

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let icon = Image::new(&TRAY_RGBA, 16, 16);
    let menu = build_menu(app, &RecorderStatus::Idle)?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu_event(app, event.id.as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

pub fn update(app: &AppHandle, status: &RecorderStatus) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Ok(menu) = build_menu(app, status) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn build_menu(
    app: &impl tauri::Manager<tauri::Wry>,
    status: &RecorderStatus,
) -> tauri::Result<Menu<tauri::Wry>> {
    let (start_on, stop_on, stop_label) = match status {
        RecorderStatus::Idle => (true, false, "Arrêter et transcrire"),
        RecorderStatus::Recording => (false, true, "🔴 Arrêter et transcrire"),
        RecorderStatus::Transcribing => (false, false, "⏳ Transcription en cours…"),
    };

    let start = MenuItem::with_id(app, "start", "Démarrer", start_on, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", stop_label, stop_on, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Ouvrir l'interface", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;

    Menu::with_items(app, &[&start, &stop, &open, &quit])
}

fn handle_menu_event(app: &AppHandle, id: &str) {
    match id {
        "start" => {
            let state = app.state::<AppState>();
            let mut s = state.lock().unwrap();
            if s.status == RecorderStatus::Idle {
                match s.recorder.start(AudioSources { system: true, mic: true }, app.clone()) {
                    Ok(()) => {
                        s.status = RecorderStatus::Recording;
                        drop(s);
                        update(app, &RecorderStatus::Recording);
                        let _ = app.emit("status:changed", "recording");
                    }
                    Err(e) => eprintln!("Erreur démarrage enregistrement: {e}"),
                }
            }
        }
        "stop" => {
            // Ouvre l'interface pour confirmer l'arrêt
            show_window(app);
            let _ = app.emit("ui:request-stop", ());
        }
        "open" => show_window(app),
        "quit" => app.exit(0),
        _ => {}
    }
}

fn show_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}
