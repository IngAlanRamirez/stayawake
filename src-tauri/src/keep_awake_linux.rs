//! Linux: `org.gnome.SessionManager` (idle), ScreenSaver, `systemd-inhibit`.
//! Se encadenan las estrategias habituales en escritorio.

use std::process::{Child, Command};
use zbus::blocking::{Connection, Proxy};

const GSM_INHIBITOR_FLAG_IDLE: u32 = 1 << 3;

enum LinuxKind {
    None,
    GnomeSession(u32),
    Freedesktop(u32),
    Gnome(u32),
    Systemd(Child),
}

pub struct LinuxHold {
    kind: LinuxKind,
}

impl Default for LinuxHold {
    fn default() -> Self {
        Self {
            kind: LinuxKind::None,
        }
    }
}

impl LinuxHold {
    pub fn disable(&mut self) {
        match std::mem::replace(&mut self.kind, LinuxKind::None) {
            LinuxKind::None => {}
            LinuxKind::GnomeSession(cookie) => {
                let _ = uninhibit_gnome_session(cookie);
            }
            LinuxKind::Freedesktop(cookie) => {
                let _ = uninhibit(
                    "org.freedesktop.ScreenSaver",
                    "/org/freedesktop/ScreenSaver",
                    "org.freedesktop.ScreenSaver",
                    cookie,
                );
            }
            LinuxKind::Gnome(cookie) => {
                let _ = uninhibit(
                    "org.gnome.ScreenSaver",
                    "/org/gnome/ScreenSaver",
                    "org.gnome.ScreenSaver",
                    cookie,
                );
            }
            LinuxKind::Systemd(mut child) => {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    pub fn enable(&mut self) -> Result<(String, Option<String>), String> {
        self.disable();

        if let Ok(cookie) = inhibit_gnome_session() {
            self.kind = LinuxKind::GnomeSession(cookie);
            return Ok(("gnome-session".to_string(), None));
        }

        if let Ok(cookie) = inhibit_screensaver(
            "org.freedesktop.ScreenSaver",
            "/org/freedesktop/ScreenSaver",
            "org.freedesktop.ScreenSaver",
        ) {
            self.kind = LinuxKind::Freedesktop(cookie);
            return Ok(("freedesktop-screensaver".to_string(), None));
        }

        if let Ok(cookie) = inhibit_screensaver(
            "org.gnome.ScreenSaver",
            "/org/gnome/ScreenSaver",
            "org.gnome.ScreenSaver",
        ) {
            self.kind = LinuxKind::Gnome(cookie);
            return Ok(("gnome-screensaver".to_string(), None));
        }

        match spawn_systemd_inhibit() {
            Ok(child) => {
                self.kind = LinuxKind::Systemd(child);
                Ok((
                    "systemd-inhibit".to_string(),
                    Some("Fallback systemd-inhibit (idle).".into()),
                ))
            }
            Err(e) => Err(format!(
                "Sin GNOME SessionManager, ScreenSaver ni systemd-inhibit: {e}"
            )),
        }
    }
}

fn inhibit_gnome_session() -> Result<u32, zbus::Error> {
    let conn = Connection::session()?;
    let proxy = Proxy::new(
        &conn,
        "org.gnome.SessionManager",
        "/org/gnome/SessionManager",
        "org.gnome.SessionManager",
    )?;
    let cookie: u32 = proxy.call(
        "Inhibit",
        &(
            "StayAwake",
            0u32,
            "Mantener sistema activo",
            GSM_INHIBITOR_FLAG_IDLE,
        ),
    )?;
    Ok(cookie)
}

fn uninhibit_gnome_session(cookie: u32) -> Result<(), zbus::Error> {
    let conn = Connection::session()?;
    let proxy = Proxy::new(
        &conn,
        "org.gnome.SessionManager",
        "/org/gnome/SessionManager",
        "org.gnome.SessionManager",
    )?;
    let _: () = proxy.call("Uninhibit", &(cookie,))?;
    Ok(())
}

fn inhibit_screensaver(
    dest: &str,
    path: &str,
    iface: &str,
) -> Result<u32, zbus::Error> {
    let conn = Connection::session()?;
    let proxy = Proxy::new(&conn, dest, path, iface)?;
    let cookie: u32 = proxy.call("Inhibit", &("StayAwake", "Mantener sistema activo"))?;
    Ok(cookie)
}

fn uninhibit(dest: &str, path: &str, iface: &str, cookie: u32) -> Result<(), zbus::Error> {
    let conn = Connection::session()?;
    let proxy = Proxy::new(&conn, dest, path, iface)?;
    let _: () = proxy.call("UnInhibit", &(cookie,))?;
    Ok(())
}

fn spawn_systemd_inhibit() -> Result<Child, std::io::Error> {
    Command::new("systemd-inhibit")
        .args([
            "--what=idle",
            "--who=StayAwake",
            "--why=Mantener activo",
            "--mode=block",
            "sleep",
            "infinity",
        ])
        .spawn()
}
