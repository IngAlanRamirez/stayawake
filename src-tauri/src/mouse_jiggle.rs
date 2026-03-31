//! Presencia “en línea”: intenta **`xdotool` / `ydotool`** y si no, **`enigo`**.
//! **Teams PWA** puede ignorar todo eso (pestaña en segundo plano).

use enigo::{Coordinate, Enigo, Mouse, Settings};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Teams suele marcar Ausente tras ~5 min sin entrada; mantener margen (45–60 s).
pub const INTERVAL_SECS: u64 = 45;
pub const NUDGE_PX: i32 = 1;

pub struct MouseJiggle {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl MouseJiggle {
    pub fn new() -> Self {
        Self {
            stop: Arc::new(AtomicBool::new(false)),
            worker: None,
        }
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.worker.is_some() {
            return Ok(());
        }
        self.stop.store(false, Ordering::SeqCst);
        let stop = Arc::clone(&self.stop);
        let (tx, rx) = mpsc::channel();

        let handle = thread::spawn(move || {
            let enigo_fallback = Enigo::new(&Settings::default()).ok();
            let _ = tx.send(Ok(()));
            run_loop_linux(stop, enigo_fallback);
        });

        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => {
                self.worker = Some(handle);
                Ok(())
            }
            Ok(Err(e)) => {
                self.stop.store(true, Ordering::SeqCst);
                let _ = handle.join();
                Err(e)
            }
            Err(_) => {
                self.stop.store(true, Ordering::SeqCst);
                let _ = handle.join();
                Err("Timeout al inicializar el trigger de presencia.".into())
            }
        }
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

impl Default for MouseJiggle {
    fn default() -> Self {
        Self::new()
    }
}

fn run_loop_linux(stop: Arc<AtomicBool>, mut enigo_fallback: Option<Enigo>) {
    loop {
        for _ in 0..INTERVAL_SECS {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            thread::sleep(Duration::from_secs(1));
        }
        if stop.load(Ordering::SeqCst) {
            return;
        }
        match crate::presence_linux::nudge_subprocess() {
            Ok(_) => continue,
            Err(_) => {
                if let Some(ref mut enigo) = enigo_fallback {
                    if enigo
                        .move_mouse(NUDGE_PX, 0, Coordinate::Rel)
                        .is_ok()
                    {
                        thread::sleep(Duration::from_millis(30));
                        let _ = enigo.move_mouse(-NUDGE_PX, 0, Coordinate::Rel);
                    }
                }
            }
        }
    }
}
