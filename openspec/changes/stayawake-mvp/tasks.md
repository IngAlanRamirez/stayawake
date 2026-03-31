# Tasks: StayAwake MVP (anti-inactividad + bandeja)

## Phase 1: Infraestructura Rust y proyecto

- [x] 1.1 Añadir módulos `keep_awake`, `preferences` y stubs por SO en `src-tauri/src/` + `mod` en `lib.rs`.
- [x] 1.2 Declarar `keep_awake.rs` como fachada `pub fn enable/disable/status` que delega con `cfg(target_os)` (stub que retorna error claro hasta 2.3–2.5).
- [x] 1.3 Implementar `preferences.rs`: ruta en `app_data_dir`, JSON `startActive` + `minimizeToTray`, defaults y manejo corrupto (spec: configuración inválida).
- [x] 1.4 Actualizar `src-tauri/Cargo.toml`: dependencias para tray, paths, y lo necesario por SO (p. ej. `windows` / `objc2` / `zbus` según diseño final).
- [x] 1.5 Ajustar `src-tauri/tauri.conf.json`: ventana con id/label estable, ícono de bandeja, comportamiento de cierre acorde a `minimizeToTray` (diseño).
- [x] 1.6 Ampliar `src-tauri/capabilities/default.json`: permisos para ventana, tray y FS si aplica a preferencias.

## Phase 2: Keep-awake por plataforma

- [x] 2.1 `keep_awake_windows.rs`: inhibición con API de energía (`SetThreadExecutionState` o equivalente documentado); `disable` libera siempre.
- [x] 2.2 `keep_awake_macos.rs`: aserción IOPM / NSProcessInfo; `disable` libera siempre.
- [x] 2.3 `keep_awake_linux.rs`: estrategia primaria (portal inhibit o D-Bus); fallback ordenado; `backendMode` primary/fallback/unsupported.
- [x] 2.4 Integrar en `keep_awake.rs`: mutex/estado interno para evitar doble `enable`; trazado de modo activo para specs.

## Phase 3: Comandos Tauri, estado y bandeja

- [x] 3.1 Registrar comandos `get_status`, `enable_keep_awake`, `disable_keep_awake`, `load_preferences`, `save_preferences` en `lib.rs` con tipos alineados a `design.md`.
- [x] 3.2 Mantener estado global sincronizado (active + último `KeepAwakeStatus`); al salir del proceso llamar `disable` si active (spec: salida explícita).
- [x] 3.3 Crear `TrayIcon` con menú: mostrar/ocultar ventana, activar/desactivar, salir; acciones invocan la misma lógica que los comandos (spec: bandeja).
- [x] 3.4 Manejar cierre de ventana: si `minimizeToTray`, ocultar/minimizar y mantener tray; si no, política definida (documentar en código).
- [x] 3.5 Emitir evento `status-changed` (o nombre estable) con payload JSON para que Angular actualice sin polling agresivo (spec: eficiencia).

## Phase 4: Angular UI MVP

- [x] 4.1 Sustituir demo `greet` en `app.component.ts/html`: toggle keep-awake, texto de estado, checkboxes preferencias (mínimo viable).
- [x] 4.2 En `ngOnInit`: `invoke('get_status')` + `invoke('load_preferences')`; suscribirse al evento backend para refrescar estado (spec: sincronía UI/bandeja).
- [x] 4.3 Persistir preferencias al cambiar controles vía `invoke('save_preferences')`; mostrar error no bloqueante si falla guardado.
- [x] 4.4 Actualizar `app.component.css` para UI clara y accesible (contraste, focus visible).

## Phase 5: Verificación (spec scenarios)

- [ ] 5.1 Manual: activar/desde UI → estado ON; desactivar desde bandeja → OFF al reabrir (spec: Keep-Awake Control).
- [ ] 5.2 Manual: ocultar a bandeja + restaurar; salir desde menú libera keep-awake (spec: Tray Lifecycle + liberación).
- [ ] 5.3 Manual: corrupt JSON de preferencias → defaults + aviso (spec: Configuración inválida).
- [ ] 5.4 Manual Linux (Zorin): si falla primario, fallback o mensaje accionable (spec: Fallback Linux).
- [ ] 5.5 Build: `npm run build` y `cargo tauri build` (o `npm run tauri build`) sin errores (criterio proposal).

## Phase 6: Limpieza

- [x] 6.1 Eliminar comando `greet` y referencias en front si ya no se usan; limpiar imports muertos.
- [ ] 6.2 Documentar en `README.md` instalación por SO y cómo probar bandeja/keep-awake (breve).
