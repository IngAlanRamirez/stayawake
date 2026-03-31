//! Herramientas externas que suelen funcionar mejor que bibliotecas puras Rust en Linux:
//! - **X11**: `xdotool mousemove_relative` (como tus scripts en Ubuntu).
//! - **Wayland** (Zorin/GNOME): `xdotool` no ve el cursor; hace falta **`ydotool`** + **`ydotoold`**
//!   (simula dispositivo por `uinput`; a veces hay que añadir el usuario al grupo `input` o
//!   reglas udev).
//!
//! **Teams como PWA** en el navegador es un caso aparte: mucha gente reporta “Ausente” aun
//! con el sistema activo, porque la pestaña/permisos del sitio no cuentan actividad fuera del
//! propio Teams en el navegador. Eso no lo arregla el shell (bash vs zsh es irrelevante).

use std::process::Command;
use std::time::Duration;

/// `xdotool mousemove_relative` en dos pasos (X11).
pub fn try_xdotool() -> Result<(), String> {
    let r1 = Command::new("xdotool")
        .args(["mousemove_relative", "1", "0"])
        .status()
        .map_err(|e| format!("xdotool: {e}"))?;
    if !r1.success() {
        return Err(format!("xdotool mousemove_relative 1 0: {r1}"));
    }
    std::thread::sleep(Duration::from_millis(35));
    let r2 = Command::new("xdotool")
        .args(["mousemove_relative", "-1", "0"])
        .status()
        .map_err(|e| format!("xdotool: {e}"))?;
    if !r2.success() {
        return Err(format!("xdotool mousemove_relative -1 0: {r2}"));
    }
    Ok(())
}

/// `ydotool` (necesita `ydotoold` en marcha). Sintaxis de Debian/Ubuntu 0.1.x.
pub fn try_ydotool() -> Result<(), String> {
    ydotool_relative(1, 0)?;
    std::thread::sleep(Duration::from_millis(35));
    ydotool_relative(-1, 0)?;
    Ok(())
}

fn ydotool_relative(dx: i32, dy: i32) -> Result<(), String> {
    let dxs = dx.to_string();
    let dys = dy.to_string();
    let st = Command::new("ydotool")
        .args(["mousemove", "-x", &dxs, "-y", &dys])
        .status()
        .map_err(|e| {
            format!("ydotool ejecutable o socket a ydotoold: {e}")
        })?;
    if !st.success() {
        return Err(format!("ydotool mousemove -x {dx} -y {dy}: {st}"));
    }
    Ok(())
}

/// Xdotool primero (típico en sesión Xorg); si falla, ydotool (Wayland / uinput).
pub fn nudge_subprocess() -> Result<&'static str, String> {
    match try_xdotool() {
        Ok(()) => Ok("xdotool"),
        Err(xe) => match try_ydotool() {
            Ok(()) => Ok("ydotool"),
            Err(ye) => Err(format!("xdotool: {xe}; ydotool: {ye}")),
        },
    }
}
