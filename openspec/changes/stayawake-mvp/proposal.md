# Proposal: StayAwake MVP (anti-inactividad + bandeja)

## Intent

Construir el MVP de `StayAwake` para mantener el sistema activo bajo control del usuario, con UX simple, bajo consumo y operación en Linux/macOS/Windows.

## Scope

### In Scope
- Toggle ON/OFF para activar/desactivar keep-awake desde UI.
- Menú e icono en bandeja del sistema (mostrar/ocultar, activar/desactivar, salir).
- Persistencia mínima de preferencias (estado inicial, minimizar a bandeja, auto-start opcional para fase posterior).
- Implementación Rust por plataforma con interfaz única para Angular.

### Out of Scope
- Telemetría, sincronización cloud, perfiles avanzados.
- Garantía absoluta de estado “Disponible” en todas las apps de terceros.

## Approach

Implementar módulo Rust `keep_awake` por `target_os` (Windows/macOS/Linux) con comandos Tauri `enable_keep_awake`, `disable_keep_awake`, `get_status`.  
La UI Angular reemplaza la pantalla demo por panel simple de estado + ajustes básicos.  
Usar bandeja nativa Tauri para flujo “seguir corriendo sin ventana”.

## Affected Areas

| Area | Impact | Description |
|------|--------|-------------|
| `src-tauri/src/lib.rs` | Modified | Comandos, estado global, integración keep-awake y tray |
| `src-tauri/Cargo.toml` | Modified | Dependencias para tray/persistencia/inhibición |
| `src-tauri/tauri.conf.json` | Modified | Config de ventana y comportamiento de app |
| `src-tauri/capabilities/default.json` | Modified | Permisos requeridos |
| `src/app/app.component.ts` | Modified | Lógica UI principal |
| `src/app/app.component.html` | Modified | Pantalla MVP |
| `src/app/app.component.css` | Modified | Estilo limpio y simple |

## Risks

| Risk | Likelihood | Mitigation |
|------|------------|------------|
| Diferencias Linux (Portal/D-Bus) | High | Fallback por estrategia y errores visibles |
| Comportamiento distinto por app (Teams/Slack) | Medium | Definir límites en spec y mensajes UX |
| Regresión de consumo | Medium | Sin timers agresivos; medición básica en verify |

## Rollback Plan

Desactivar handlers nuevos y restaurar `greet` demo; remover comandos keep-awake/tray; mantener build estable. Si falla en runtime, forzar `disable_keep_awake()` al salir y degradar a modo ventana simple.

## Dependencies

- Tauri 2 APIs (window/tray/commands)
- Crates o bindings por SO para inhibición/asserciones

## Success Criteria

- [ ] Usuario puede activar/desactivar keep-awake desde UI y bandeja.
- [ ] App puede minimizarse a bandeja y reabrirse desde allí.
- [ ] Preferencias básicas persisten entre reinicios.
- [ ] `npm run build` y `npm run tauri build` completan sin errores.
