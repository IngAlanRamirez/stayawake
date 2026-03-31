//! Persistencia mínima en `app_config_dir` (`preferences.json`).

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    #[serde(default = "default_minimize_to_tray")]
    pub minimize_to_tray: bool,
    /// Restaurar al iniciar si el usuario dejó StayAwake activado.
    #[serde(default)]
    pub keep_awake_enabled: bool,
    /// Iniciar solo en bandeja (ventana oculta hasta que el usuario la abra desde el escritorio).
    #[serde(default = "default_start_minimized")]
    pub start_minimized: bool,
}

fn default_start_minimized() -> bool {
    true
}

fn default_minimize_to_tray() -> bool {
    true
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            minimize_to_tray: true,
            keep_awake_enabled: false,
            start_minimized: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadPreferencesResult {
    pub preferences: Preferences,
    pub warning: Option<String>,
}

pub fn prefs_path<R: Runtime>(app: &AppHandle<R>) -> Result<std::path::PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("No se pudo resolver app_config_dir: {e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear config dir: {e}"))?;
    Ok(dir.join("preferences.json"))
}

pub fn load<R: Runtime>(app: &AppHandle<R>) -> LoadPreferencesResult {
    let path = match prefs_path(app) {
        Ok(p) => p,
        Err(e) => {
            return LoadPreferencesResult {
                preferences: Preferences::default(),
                warning: Some(e),
            };
        }
    };

    match std::fs::read_to_string(&path) {
        Err(_) => LoadPreferencesResult {
            preferences: Preferences::default(),
            warning: None,
        },
        Ok(s) => match serde_json::from_str::<Preferences>(&s) {
            Ok(p) => LoadPreferencesResult {
                preferences: p,
                warning: None,
            },
            Err(e) => LoadPreferencesResult {
                preferences: Preferences::default(),
                warning: Some(format!(
                    "Preferencias dañadas o incompatibles, se usaron valores por defecto: {e}"
                )),
            },
        },
    }
}

pub fn save<R: Runtime>(app: &AppHandle<R>, prefs: &Preferences) -> Result<(), String> {
    let path = prefs_path(app)?;
    let data =
        serde_json::to_string_pretty(prefs).map_err(|e| format!("Serializar preferencias: {e}"))?;
    std::fs::write(path, data).map_err(|e| format!("Escribir preferencias: {e}"))
}
