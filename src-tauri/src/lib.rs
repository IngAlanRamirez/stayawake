#[cfg(not(target_os = "linux"))]
compile_error!("StayAwake solo se compila y admite Linux.");

mod keep_awake;
mod keep_awake_linux;
mod mouse_jiggle;
mod preferences;
mod presence_linux;

use keep_awake::{KeepAwakeState, KeepAwakeStatus};
use preferences::{LoadPreferencesResult, Preferences};
use std::sync::Mutex;
use tauri::{
    image::Image,
    menu::{MenuBuilder, MenuEvent},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, RunEvent, Runtime, State, WindowEvent,
};
use tauri::AppHandle;

/// Mismo id que en `TrayIconBuilder::with_id`.
const TRAY_ID: &str = "stayawake-tray";

fn tray_icon_for_state(active: bool) -> tauri::Result<Image<'static>> {
    let bytes: &[u8] = if active {
        include_bytes!("../icons/tray-on.png")
    } else {
        include_bytes!("../icons/tray-off.png")
    };
    Image::from_bytes(bytes)
}

pub struct AppState {
    keep: Mutex<KeepAwakeState>,
    prefs: Mutex<Preferences>,
    prefs_warning: Mutex<Option<String>>,
}

impl AppState {
    fn emit_status<R: tauri::Runtime>(&self, app: &AppHandle<R>) -> tauri::Result<()> {
        let status = self.keep.lock().unwrap().status();
        app.emit("status-changed", status)?;
        Ok(())
    }
}

fn sync_tray_appearance<R: Runtime>(app: &AppHandle<R>, active: bool) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let label = if active {
        "StayAwake · activo"
    } else {
        "StayAwake · apagado"
    };
    let _ = tray.set_title(Some(label));
    let _ = tray.set_tooltip(Some(label));
    match tray_icon_for_state(active) {
        Ok(img) => {
            let _ = tray.set_icon(Some(img));
        }
        Err(e) => eprintln!("[StayAwake] icono de bandeja: {e}"),
    }
}

/// Activa o desactiva keep-awake, persiste preferencia, emite estado al frontend y actualiza la bandeja.
fn apply_keep_awake_enabled<R: Runtime>(
    app: &AppHandle<R>,
    enabled: bool,
) -> Result<KeepAwakeStatus, String> {
    {
        let state = app.state::<AppState>();
        let mut keep = state.keep.lock().unwrap();
        if enabled {
            if !keep.status().active {
                keep.enable()?;
            }
        } else if keep.status().active {
            keep.disable();
        }
    }

    {
        let state = app.state::<AppState>();
        let mut prefs = state.prefs.lock().unwrap();
        prefs.keep_awake_enabled = enabled;
        let snapshot = prefs.clone();
        preferences::save(app, &snapshot)?;
    }

    let status = {
        let state = app.state::<AppState>();
        let st = state.keep.lock().unwrap().status();
        st
    };

    app.emit("status-changed", status.clone())
        .map_err(|e| e.to_string())?;
    sync_tray_appearance(app, status.active);
    Ok(status)
}

fn handle_tray_menu<R: tauri::Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    match event.id.as_ref() {
        "keep_on" => {
            if let Err(e) = apply_keep_awake_enabled(app, true) {
                eprintln!("[StayAwake] encender desde bandeja: {e}");
            }
        }
        "keep_off" => {
            if let Err(e) = apply_keep_awake_enabled(app, false) {
                eprintln!("[StayAwake] apagar desde bandeja: {e}");
            }
        }
        "quit" => {
            app.state::<AppState>().keep.lock().unwrap().disable();
            app.exit(0);
        }
        _ => {}
    }
}

#[tauri::command]
fn get_status(state: State<AppState>) -> Result<KeepAwakeStatus, String> {
    Ok(state.keep.lock().unwrap().status())
}

#[tauri::command]
fn set_keep_awake(app: AppHandle, enabled: bool) -> Result<KeepAwakeStatus, String> {
    apply_keep_awake_enabled(&app, enabled)
}

#[tauri::command]
fn load_preferences(app: AppHandle, state: State<AppState>) -> LoadPreferencesResult {
    let loaded = preferences::load(&app);
    *state.prefs.lock().unwrap() = loaded.preferences.clone();
    *state.prefs_warning.lock().unwrap() = loaded.warning.clone();
    loaded
}

#[tauri::command]
fn save_preferences(
    app: AppHandle,
    state: State<AppState>,
    preferences: Preferences,
) -> Result<Preferences, String> {
    preferences::save(&app, &preferences)?;
    *state.prefs.lock().unwrap() = preferences.clone();
    Ok(preferences)
}

fn setup_tray<R: tauri::Runtime>(app: &tauri::AppHandle<R>, active: bool) -> tauri::Result<()> {
    let icon = tray_icon_for_state(active)?;

    let menu = MenuBuilder::new(app)
        .text("keep_on", "Encender")
        .text("keep_off", "Apagar")
        .separator()
        .text("quit", "Salir")
        .build()?;

    let _tray = TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("StayAwake")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, event| {
            handle_tray_menu(app, event);
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.unminimize();
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let loaded = preferences::load(app.handle());

            if let Some(ref w) = loaded.warning {
                eprintln!("[StayAwake] {w}");
            }

            let mut prefs = loaded.preferences.clone();
            let mut keep = KeepAwakeState::default();
            if prefs.keep_awake_enabled {
                if let Err(e) = keep.enable() {
                    eprintln!("[StayAwake] keep-awake al inicio: {e}");
                    prefs.keep_awake_enabled = false;
                    if let Err(save_err) = preferences::save(app.handle(), &prefs) {
                        eprintln!("[StayAwake] no se pudo guardar preferencias: {save_err}");
                    }
                }
            }

            let app_state = AppState {
                keep: Mutex::new(keep),
                prefs: Mutex::new(prefs.clone()),
                prefs_warning: Mutex::new(loaded.warning),
            };

            app.manage(app_state);

            let state = app.state::<AppState>();
            let _ = state.emit_status(app.handle());

            let active = state.keep.lock().unwrap().status().active;
            setup_tray(app.handle(), active)?;
            sync_tray_appearance(app.handle(), active);

            if let Some(win) = app.get_webview_window("main") {
                if !prefs.start_minimized {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            set_keep_awake,
            load_preferences,
            save_preferences
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                let Some(state) = app.try_state::<AppState>() else {
                    return;
                };
                let hide = state.prefs.lock().unwrap().minimize_to_tray;
                if hide {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if let RunEvent::Exit = event {
                if let Some(state) = app_handle.try_state::<AppState>() {
                    state.keep.lock().unwrap().disable();
                }
            }
        });
}
