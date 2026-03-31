# Exploration: StayAwake — MVP anti-inactividad, bandeja y configuración

## Exploration: StayAwake — objetivo producto

### Current State

- La app es la **plantilla oficial Tauri 2 + Angular**: una ventana principal, comando Rust de demostración `greet`, y UI de bienvenida con formulario que invoca `greet`.
- **No existe** lógica de “mantener despierto”, **no hay** icono en bandeja ni menú del sistema, **no hay** persistencia de preferencias ni configuración orientada a batería/uso de recursos.
- Permisos Tauri (`src-tauri/capabilities/default.json`): solo `core:default` y `opener:default`; habrá que extender capacidades cuando se añadan tray, archivos de config o APIs adicionales.
- El binario Rust arranca con `tauri::Builder`: un solo plugin (`tauri-plugin-opener`) y un único handler `greet`.

### Affected Areas

- `src-tauri/src/lib.rs` — punto de extensión para plugins (tray, store), comandos `invoke` (activar/desactivar keep-awake, leer/escribir config) y ciclo de vida de aserciones/inhibiciones por SO.
- `src-tauri/src/main.rs` — probablemente sin cambios salvo necesidades de entry; referencia única a `run()`.
- `src-tauri/Cargo.toml` — nuevas dependencias (crates de sistema, o abstracción multiplataforma; posible plugin Tauri oficial de bandeja).
- `src-tauri/tauri.conf.json` — ventana(s), posible `skipTaskbar`, icono de bandeja, identificador de app.
- `src-tauri/capabilities/default.json` — permisos adicionales acorde a ventana, tray y FS si aplica.
- `src/app/app.component.*` y/o nuevos componentes/rutas — UI principal: interruptor, estado, ajustes; sustituir plantilla demo.
- `src/app/app.config.ts`, `app.routes.ts` — rutas y servicios si se separa pantalla de ajustes.
- Raíz `package.json` — scripts de verificación (`ng build`, `tauri build`) cuando se definan criterios de `sdd-verify`.

### Approaches

1. **Aserciones / inhibición nativa en Rust (por SO, detrás de un trait o módulo `platform`)**
   - **Pros:** Sin procesos externos; control fino; se alinea con Caffeine/Amphetamine (evitar suspensión/inactividad a nivel SO cuando el usuario lo pide); puede mantenerse **inactivo en CPU** cuando está ON (solo mantiene la aserción).
   - **Cons:** Tres implementaciones a mantener; Linux es heterogéneo (Wayland vs X11, Portales vs D-Bus legacy); requiere prueba en cada plataforma.
   - **Effort:** Medium–High (sobre todo Linux + pruebas).

2. **Delegar en utilidades del SO (p. ej. `caffeinate` en macOS, scripts `systemd-inhibit` en Linux, APIs Win solo vía FFI separado)**
   - **Pros:** Implementación rápida en un SO; menos código Rust “bajo nivel”.
   - **Cons:** Dependencia de binarios instalados o rutas; empaquetado y errores de usuario más frágiles; difícil de unificar en un solo modelo mental para la app.
   - **Effort:** Low per OS, **High** para unificar y soportar bien los tres.

3. **Crate de terceros multiplataforma para “keep awake / prevent display sleep” (si encaja con Tauri y licencias)**
   - **Pros:** Menos código propio para Windows/macOS; tests de comunidad.
   - **Cons:** Puede no cubrir Linux como el usuario espera; revisión de mantenimiento y compatibilidad con Tauri 2; posible peso o features de más.
   - **Effort:** Low inicial, **Medium** riesgo de deuda.

### Recommendation

- **Opción 1 como núcleo:** módulo Rust `keep_awake` con implementaciones por `target_os` (Windows, macOS, Linux), exponiendo a Angular solo `enable()` / `disable()` (y quizá `status`) vía comandos Tauri.
- **UX:** **Bandeja del sistema** con Tauri 2 (tray icon + menú): mostrar/ocultar ventana, activar/desactivar, salir; al cerrar desde la X, opción “minimizar a bandeja” vs salir (definir en spec).
- **Config:** archivo JSON bajo directorio de datos de la app (o plugin store Tauri) con idioma, comportamiento al iniciar, duración máxima opcional, etc.
- **Batería/recursos:** no usar timers agresivos ni simular input; el “ON” debe equivaler a **una aserción activa** (o inhibición portal) que el SO entienda; el “OFF” libera todo de inmediato.

### Risks

- **Linux (Zorin y otros):** el mecanismo correcto puede ser Portal `Inhibit`, D-Bus de sesión, o `org.freedesktop.login1`; hay que definir orden de fallback y mensajes de error claros en UI.
- **Distribución:** en macOS pueden aplicarse requisitos de notarización; en Windows, SmartScreen; no bloquean exploración pero sí el pipeline de release.
- **Expectativa “Teams/Slack ausente”:** mantener el SO “no idle” ayuda al contador de actividad del SO; **algunas apps** tienen lógica propia; la spec debe decir el límite del promesa del producto.

### Ready for Proposal

**Sí.** Siguiente paso: `/sdd-propose` para el cambio `stayawake-mvp` con alcance MVP (toggle + tray + persistencia mínima + estrategia por SO documentada), rollback (deshabilitar aserción al salir) y módulos afectados listados arriba.
