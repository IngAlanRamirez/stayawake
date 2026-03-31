# Design: StayAwake MVP (anti-inactividad + bandeja)

## Technical Approach

Implementar un núcleo Rust en `src-tauri` que gestione estado global (`ON/OFF` + preferencias), control keep-awake por plataforma y eventos hacia Angular.  
Angular será una UI delgada: lee estado inicial, dispara comandos `invoke` y refleja cambios emitidos por backend (incluyendo acciones desde bandeja).  
El comportamiento de bandeja se define en Tauri 2 con menú nativo y políticas de cerrar/minimizar.

## Architecture Decisions

| Decisión | Opciones | Tradeoff | Decisión final |
|---|---|---|---|
| Motor keep-awake | API nativa por SO / procesos externos | Nativo: más trabajo, más robusto. Externo: rápido, frágil en distribución | API nativa por SO con fallback explícito en Linux |
| Fuente de verdad de estado | Estado en Angular / estado en Rust | Angular rompe sincronía con bandeja; Rust unifica | Estado principal en Rust, Angular como proyección |
| Persistencia | Archivo JSON manual / plugin store | Manual: control total, más código. Store: menos boilerplate | Plugin store (o JSON equivalente) en `src-tauri` |
| Flujo de cierre | Cerrar proceso / minimizar a bandeja | Cerrar simplifica; bandeja cumple objetivo de uso continuo | Preferencia `minimize_to_tray`; salida solo desde menú “Salir” |

### Decision: Contrato Backend-Frontend estable

**Choice**: comandos `get_status`, `enable_keep_awake`, `disable_keep_awake`, `load_preferences`, `save_preferences`.  
**Alternatives considered**: comandos ad-hoc por pantalla; estado solo local UI.  
**Rationale**: facilita pruebas, evita drift entre UI y bandeja, y separa WHAT (spec) de HOW (plataforma).

### Decision: Linux con estrategia primaria + fallback

**Choice**: intentar mecanismo primario (portal/inhibit) y fallback controlado; si ambos fallan, error accionable sin crash.  
**Alternatives considered**: un único mecanismo rígido.  
**Rationale**: entornos Linux son heterogéneos; fallback reduce fallos en Zorin y derivados.

## Data Flow

```
Angular UI ── invoke() ──> Tauri Commands ──> KeepAwakeService(OS)
    ^                              |                    |
    |                              v                    v
  listen(event) <── AppState + PreferencesStore <── OS assertion/inhibit
    ^
    └──────── Tray menu actions (toggle/show/quit) ───────────────┘
```

Secuencia (activar desde UI):

1. UI llama `enable_keep_awake`.  
2. Rust aplica inhibición/aserción por plataforma.  
3. Rust actualiza `AppState.active = true` y emite evento `status-changed`.  
4. UI actualiza toggle/etiqueta de estado.

Secuencia (desactivar desde bandeja):

1. Usuario pulsa “Desactivar” en tray.  
2. Rust libera aserción, actualiza estado y emite `status-changed`.  
3. Al abrir ventana, UI muestra OFF consistente.

## File Changes

| File | Action | Description |
|---|---|---|
| `src-tauri/src/lib.rs` | Modify | Registrar comandos, estado global, tray y eventos |
| `src-tauri/src/keep_awake.rs` | Create | Fachada `enable/disable/status` |
| `src-tauri/src/keep_awake_windows.rs` | Create | Implementación Windows |
| `src-tauri/src/keep_awake_macos.rs` | Create | Implementación macOS |
| `src-tauri/src/keep_awake_linux.rs` | Create | Implementación Linux + fallback |
| `src-tauri/src/preferences.rs` | Create | Carga/guardado de preferencias |
| `src-tauri/Cargo.toml` | Modify | Dependencias necesarias |
| `src-tauri/tauri.conf.json` | Modify | Ajustes de ventana/tray |
| `src-tauri/capabilities/default.json` | Modify | Permisos requeridos |
| `src/app/app.component.ts` | Modify | Estado UI + comandos invoke + listeners |
| `src/app/app.component.html` | Modify | Vista MVP (toggle, estado, ajustes básicos) |
| `src/app/app.component.css` | Modify | Estilo limpio y legible |

## Interfaces / Contracts

```ts
type KeepAwakeStatus = {
  active: boolean;
  platform: "linux" | "macos" | "windows";
  backendMode: "primary" | "fallback" | "unsupported";
  message?: string;
};

type Preferences = {
  startActive: boolean;
  minimizeToTray: boolean;
};
```

Comandos Tauri esperados:
- `get_status() -> KeepAwakeStatus`
- `enable_keep_awake() -> KeepAwakeStatus`
- `disable_keep_awake() -> KeepAwakeStatus`
- `load_preferences() -> Preferences`
- `save_preferences(preferences: Preferences) -> Preferences`

## Testing Strategy

| Layer | What to Test | Approach |
|---|---|---|
| Unit (Rust) | Estado, validación preferencias, transición ON/OFF | Tests de módulos puros y mocks de backend OS |
| Integration (Rust+Tauri) | Comandos invoke + eventos tray/UI | Pruebas de comandos y smoke en `tauri dev` |
| UI (Angular) | Render de estado, toggle, persistencia visible | Tests de componente + verificación manual |
| E2E manual | Minimizar a bandeja, reabrir, salir seguro | Checklist por SO (Linux/macOS/Windows) |

## Migration / Rollout

No migration required. Es cambio incremental sobre plantilla; rollback simple a modo demo.

## Open Questions

- [ ] Confirmar mecanismo Linux primario exacto (portal vs D-Bus) para Zorin en entorno real.
- [ ] Definir si `startActive` queda en MVP o pasa a fase 2 si afecta UX de arranque.
