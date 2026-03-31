//! Inhibidores de energía en Linux (D-Bus / systemd-inhibit) + micro-movimiento del cursor.

use crate::keep_awake_linux::LinuxHold;
use crate::mouse_jiggle::{MouseJiggle, INTERVAL_SECS};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeepAwakeStatus {
    pub active: bool,
    pub platform: String,
    pub backend_mode: String,
    pub message: Option<String>,
}

pub struct KeepAwakeState {
    active: bool,
    backend_mode: String,
    message: Option<String>,
    jiggle: MouseJiggle,
    linux: LinuxHold,
}

impl Default for KeepAwakeState {
    fn default() -> Self {
        Self {
            active: false,
            backend_mode: "unsupported".to_string(),
            message: None,
            jiggle: MouseJiggle::new(),
            linux: LinuxHold::default(),
        }
    }
}

fn platform_id() -> String {
    "linux".to_string()
}

impl KeepAwakeState {
    pub fn status(&self) -> KeepAwakeStatus {
        KeepAwakeStatus {
            active: self.active,
            platform: platform_id(),
            backend_mode: self.backend_mode.clone(),
            message: self.message.clone(),
        }
    }

    pub fn enable(&mut self) -> Result<(), String> {
        if self.active {
            return Ok(());
        }

        let (mode, msg) = self.linux.enable()?;
        self.backend_mode = mode;
        self.message = msg;
        self.active = true;

        self.append_jiggle_status();
        Ok(())
    }

    pub fn disable(&mut self) {
        if !self.active {
            return;
        }

        self.linux.disable();

        self.jiggle.stop();

        self.active = false;
        self.backend_mode = "unsupported".to_string();
        self.message = None;
    }
}

impl KeepAwakeState {
    fn append_jiggle_status(&mut self) {
        let prefix = self.message.clone().unwrap_or_default();
        let presence = match self.jiggle.start() {
            Ok(()) => format!(
                " Presencia: cada {INTERVAL_SECS} s — xdotool/ydotool si existen; si no, enigo. Teams PWA puede ignorarlo."
            ),
            Err(e) => format!(
                " Movimiento del cursor no disponible ({e}); Teams/Slack pueden seguir mostrando ausencia."
            ),
        };
        self.message = Some(format!("{prefix}{presence}"));
    }
}
