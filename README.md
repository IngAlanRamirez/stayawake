# StayAwake

Aplicación de **escritorio para Linux** que evita que el sistema entre en **suspensión o bloqueo por inactividad** mientras la tengas activada. Útil cuando trabajas con videollamadas, herramientas de presencia (Teams, Slack, etc.) o procesos largos y no quieres que el monitor o el equipo se duerman por tiempo de inactividad.

Interfaz hecha con **Angular**, núcleo nativo con **Tauri 2** y **Rust**. Solo se admite **Linux** (no Windows ni macOS).

---

## Qué hace exactamente

1. **Inhibe la inactividad del escritorio** usando APIs habituales en Linux (por ejemplo GNOME SessionManager, pantallas de bloqueo Freedesktop/GNOME o, en último caso, `systemd-inhibit`).
2. **Simula un poco de actividad** cada ~45 segundos (intenta `xdotool` en X11, `ydotool` en Wayland; si no hay herramientas, usa movimiento de cursor por biblioteca).
3. **Bandeja del sistema**: encender/apagar sin abrir la ventana, icono distinto cuando está activo u ocioso, arranque minimizado a bandeja si lo configuras.

StayAwake actúa sobre el **escritorio Linux** (inactividad del sistema y un “empujón” de entrada). **No sustituye** la lógica de presencia de una **PWA** o pestaña en el navegador, que a menudo solo mira si **esa ventana/pestaña** está activa y qué **permisos** tiene el sitio.

---

## Teams, Microsoft 365 y PWA en el navegador

Mucha gente usa **Teams como aplicación instalada desde el navegador** (PWA de Chrome, Edge, Brave, etc.). En ese modo el estado **Disponible / Ausente** lo calcula sobre todo el **cliente web**, no el temporizador global de inactividad del escritorio. Por eso **puedes tener StayAwake encendido y aun así ver “Ausente”** si la PWA está en segundo plano o sin permisos adecuados.

Referencias de la comunidad: [Teams PWA en Linux — Ausente pase lo que pase](https://learn.microsoft.com/en-us/answers/questions/4428108/teams-pwa-on-linux-goes-to-away-no-matter-what) (Microsoft Q&A).

### Qué puedes configurar para que el estado refleje mejor tu “presencia actual”

1. **Mantener la PWA “presente”**  
   Deja la ventana de Teams **visible** (no tapada del todo detrás de otras apps) cuando necesites que cuente como activo. Muchos clientes web usan la **visibilidad de la pestaña/ventana**; si la PWA no recibe foco durante un rato, pueden pasarte a ausente aunque sigas usando el teclado en otra app.

2. **Permisos del sitio `teams.microsoft.com` (o la URL que uses)**  
   En **Chrome / Edge / Chromium**:
   - Haz clic en el **candado** (o icono junto a la barra de direcciones) → **Configuración del sitio** / **Permisos del sitio**.
   - **Notificaciones**: ponlo en **Permitir** si está bloqueado (evita que el origen quede silenciado y ayuda a que el cliente se comporte como espera el servicio).
   - **Sonido** y **ventanas emergentes**: si aparecen, suele convenir **Permitir** para Teams (reuniones y alertas).
   - **Micrófono / Cámara**: **Permitir** cuando trabajes con llamadas (reduce estados incoherentes cuando el cliente asume que “no estás en reunión”).
   - Si existe un permiso explícito de **“Detección de inactividad”** (idle detection) u otros avanzados para ese sitio y el navegador lo ofrece, evalúa **Permitir** si Teams lo solicita (depende de versión del cliente y del navegador).

   Otra ruta habitual: **Configuración** del navegador → **Privacidad y seguridad** → **Configuración de sitios** → busca **`teams.microsoft.com`** (o el dominio que muestre la barra al abrir la PWA) y revisa los mismos puntos.

3. **Estado manual dentro de Teams**  
   En la propia aplicación (PWA):
   - Elige **Disponible** (u otro estado) de forma explícita.
   - Si tu organización lo permite, usa opciones del tipo **“Restablecer estado de inactividad…”** o **duración del estado manual**, para no volver a Ausente tan pronto.

4. **Escritorio: X11 vs Wayland**  
   StayAwake intenta `xdotool` (típico en **X11**) y `ydotool` (**Wayland**, con el servicio `ydotoold` y permisos adecuados). Si el problema principal es la PWA, lo habitual es que **pestaña visible + permisos del sitio** influyan más que el tipo de sesión gráfica.

Ninguna combinación garantiza el mismo comportamiento que el cliente de escritorio oficial de Teams en otros sistemas; depende de Microsoft, de las políticas de tu empresa y del navegador.

---

## Requisitos

- **Sistema operativo:** Linux (64 bits), probado en entornos tipo Ubuntu / Zorin / GNOME.
- **Build desde código:** [Node.js](https://nodejs.org/) (recomendado LTS), [Rust](https://rustup.rs/) y las [dependencias de Tauri para Linux](https://v2.tauri.app/start/prerequisites/) (WebKitGTK, etc.).

---

## Cómo instalar la aplicación

Tienes dos formatos empaquetados (se generan al compilar el proyecto, ver más abajo):

| Formato | Archivo (ejemplo) | Uso típico |
|--------|----------------------|------------|
| **Debian/Ubuntu** | `stayawake_<versión>_amd64.deb` | Instalación con el gestor de paquetes |
| **AppImage** | `stayawake_<versión>_amd64.AppImage` | Ejecutable portable, sin instalar |

Los archivos quedan en:

```text
src-tauri/target/release/bundle/deb/
src-tauri/target/release/bundle/appimage/
```

(El número de versión coincide con la del proyecto en `package.json` / `tauri.conf.json`.)

### Instalar el `.deb`

En la carpeta donde descargaste o generaste el `.deb`:

```bash
sudo apt install ./stayawake_*_amd64.deb
```

Si aparecen dependencias faltantes:

```bash
sudo apt install -f
```

Luego búscala en el menú de aplicaciones como **StayAwake** o ejecútala desde la terminal con `stayawake` (según cómo el paquete registre el binario).

### Usar el AppImage

```bash
chmod +x stayawake_*_amd64.AppImage
./stayawake_*_amd64.AppImage
```

No requiere instalación en el sistema; puedes dejarlo en una carpeta y crear un acceso directo si quieres.

---

## Uso rápido

1. Al iniciar, si tienes marcado **solo bandeja**, verás el icono en la bandeja; un clic suele abrir la ventana de ajustes (depende del escritorio).
2. **Encender** mantiene el sistema “despierto” según lo descrito arriba; **Apagar** lo deja de hacerlo.
3. Puedes operar **Encender / Apagar** desde el **menú del icono** de la bandeja.
4. Para **salir por completo** usa **Salir** en ese mismo menú (cierra la app y libera inhibidores).

Opciones en la ventana: iniciar minimizado, minimizar a bandeja al cerrar la ventana, etc.

---

## Compilar desde el código clonando el repo

```bash
git clone https://github.com/IngAlanRamirez/stayawake.git
cd stayawake
npm install
npm run tauri build
```

Eso construye el frontend, el binario Rust en modo **release** y genera el **`.deb`** y el **`.AppImage`** en `src-tauri/target/release/bundle/`.

Para desarrollo (recarga en caliente del front + app):

```bash
npm install
npm run tauri dev
```

---

## Herramientas recomendadas para quien desarrolle

- [Visual Studio Code](https://code.visualstudio.com/) u otro editor compatible  
- Extensión [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)  
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)  
- [Angular Language Service](https://marketplace.visualstudio.com/items?itemName=Angular.ng-template)  

---

## Enlaces útiles

- [Documentación Tauri v2](https://v2.tauri.app/)  
- [Prerrequisitos Linux](https://v2.tauri.app/start/prerequisites/)  
- [Guía Angular](https://angular.dev/)  

---

## Autor

Repositorio: [IngAlanRamirez/stayawake](https://github.com/IngAlanRamirez/stayawake)
