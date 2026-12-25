# Registro de asistencia de IA

**Versión documentada:** 1.0.5 · **Modelo:** Big Pickle · **Alcance:** arquitectura, implementación, depuración, verificación y documentación de Romaslator

El desarrollo de Romaslator contó con asistencia técnica del modelo **Big Pickle**, integrado en el entorno de trabajo del autor (`OpenCode`) durante las fases de análisis del núcleo de referencia, diseño del frontend Rust, resolución de incidencias, generación de documentación y preparación de la release `v1.0.5`. La autoría corresponde a **Roma `<roma@users.noreply.github.com>`**: ideó la planificación general y el proceso de ingeniería inversa, revisó la estructuración y el código del proyecto, editó puntos concretos del código para garantizar un mejor rendimiento del frontend Rust y ejecutó el bug testing completo sobre juegos y ejecuciones reales, además de la publicación.

Este documento enumera los puntos concretos en los que intervino el modelo, las decisiones técnicas derivadas y la evidencia verificable en el repositorio. No se atribuye al modelo la totalidad del proyecto: la planificación y el proceso de ingeniería inversa, la selección de funcionalidades, la revisión de la estructuración y del código, las optimizaciones puntuales, el bug testing completo, la validación en máquina real y el criterio de publicación son del autor.

---

## 1. Análisis de referencia y arquitectura del frontend Rust

- **Trabajo realizado.** Se analizaron las convenciones de CLI, INI, perfiles, biblioteca, Mod Store, Amiibo, opciones y logs del ecosistema de referencia, y se tradujeron a una arquitectura Rust 2021 en capas sobre `eframe 0.38.1` / `egui 0.38.1` con backend `glow`, descartando el ciclo `moc`/`uic` y el enlace directo al Vulkan SDK.
- **Resultado en el código.** `src/main.rs` (138 líneas, ejecutable sin consola con `attach_console()` restringido a `-v`/`-h`), `src/lib.rs` (19 módulos públicos + `ui`) y la capa `src/ui/*` (16 archivos, `RomaslatorApp: eframe::App` con `logic(dt)` y `ui()`).
- **Evidencia.** Compilación `cargo build --release --offline` limpia, 0 advertencias; `docs/ARQUITECTURA.md` describe el orden completo de arranque, los flujos por frame y de dibujo y la dirección acíclica de dependencias.
- **Verificación humana.** El autor validó la navegación, las vistas y el arranque directo por CLI sobre el binario compilado.

## 2. Sistema vectorial de iconos propio

- **Trabajo realizado.** Diseño e implementación de un catálogo de **54 símbolos vectoriales** dibujados en una rejilla normalizada de 16×16, junto con los widgets egui asociados (pastillas de 32 px, radio de tarjetas configurable, botones vectoriales y filas de opciones), eliminando toda dependencia de glifos Unicode.
- **Resultado en el código.** `src/icons.rs` (615 líneas): `pub enum Icon` con 54 variantes y 54 brazos `Self::*` implementados en `Icon::paint`. Auditoría automatizada: `0` variantes sin pintar.
- **Evidencia.** Prueba unitaria en `src/icons.rs`; ausencia de caracteres de sustitución en la documentación e interfaz; `docs/FUNCIONES.md` recoge las 15 declaraciones públicas del módulo.

## 3. Ingeniería inversa y puente aislado con el núcleo

- **Trabajo realizado.** Mapeo de los parámetros reales del núcleo compatible (CLI `-c`/`-g`, INI fusionado, variables de entorno, lectura del log de arranque, geometría Win32 y título de ventana) y diseño de una frontera de proceso que no depende de perfiles, proxy, rutas ni procesos de Lichii en ejecución.
- **Resultado en el código.** `src/core_bridge.rs` (1 485 líneas): `find_core`, `base_config_lines`, `sanitize_legacy_paths`, `write_core_config`, `launch_core` con `EDEN_APPDATA_ROAMING = config_dir()/core` y `CREATE_NO_WINDOW`, `embed_core_window`, `retitle_core_window`, `BootWatcher`, `F11Watcher` y `watch_logged_title_id`. `src/config.rs` (740 líneas): `config_dir()` con detección de puntos de reparse, `sanitize_paths` y `data_dir()`.
- **Incidencias resueltas.**
  - `%APPDATA%\romaslator` es un punto de reparse (`WinError 448`): `config_dir()` detecta la condición y resuelve a `%LOCALAPPDATA%\romaslator`, sin depender de la unión heredada.
  - El INI del núcleo arrastraba rutas absolutas de instalaciones externas: `sanitize_legacy_paths` las reubica al perfil propio y `apply_brand_settings` elimina marcas ajenas sin tocar rutas de datos.
  - El núcleo reafirmaba su geometría al cambiar `GWL_STYLE`: se fijan `fullscreen_mode=0` y `[UI] fullscreen=false` y se gobierna la posición con `SetWindowPos(..., SWP_NOACTIVATE | SWP_NOZORDER)`.
- **Evidencia.** 8 pruebas unitarias en `src/core_bridge.rs`, incluida la comprobación de `sanitize_legacy_paths`; 8 pruebas en `src/artwork.rs` y 2 en `src/config.rs`. Verificación en ejecución real: Star Fox (`0400E88025B1A000`) a 71 FPS, sin intervención sobre `lichii.exe` ajeno.

## 4. Promoción automática del `title_id` y arranque de Pokémon BD/SP

- **Trabajo realizado.** Diseño del vigilante del log aislado para promover importaciones con identificador sintético `CUSTOM-*` al `title_id` real del arranque, con manejo explícito del truncado del log y disparo posterior de la búsqueda de arte por ID.
- **Resultado en el código.** `core_bridge::watch_logged_title_id` (ventana de 25 s, offset inicial al final del log previo, reset a 0 si `meta.len() < offset`, `parse_logged_title` sobre `Load: Loading ... (<16 hex>)` y `Control data for <16 hex>`), conectado a `RomaslatorApp::poll_title_id_discovery` y `ArtworkRequest::AutoById`.
- **Evidencia.** Verificación manual sobre `Pokemon_BD.nsp` → `0100000011D90000` y `Pokemon_SP.nsp` → `010018E011D92000`, sin `Error 14` ni `0007-000E`.

## 5. Buscador propio de arte por ID y corrección WinHTTP

- **Trabajo realizado.** Implementación de un servicio sin proxy compartido con nlib (`api.nlib.cc/nx/<TID>`), Steam (`storesearch`/`appdetails`/CDN) y SteamGridDB con clave personal (`OnlineSource::PersonalKey`), categorías `Grid`/`Icon`/`Hero`/`Banner`/`Photos`, caché con TTL de 7 días, reescalado y worker asíncrono `mpsc`.
- **Incidencia resuelta.** Las consultas HTTPS devolvían código 0 con `HttpQueryInfoW(HTTP_QUERY_STATUS_CODE)` sin el indicador numérico: se añadió `HTTP_QUERY_FLAG_NUMBER`, tras lo cual las respuestas y descargas funcionaron correctamente.
- **Resultado en el código.** `src/artwork.rs` (1 181 líneas, 8 pruebas) y `src/ui/game_artwork_view.rs` (696 líneas), con `MAX_JSON_BYTES = 4 MiB`, `MAX_IMAGE_BYTES = 16 MiB` y `src/banner.rs` (385 líneas) para fijar el banner elegido en `Order::Background` con crossfade.
- **Verificación humana.** El autor validó la descarga de portadas y banners reales y la presentación del banner del juego seleccionado sin tapar menús ni opciones.

## 6. Catálogo de opciones, frame-skip real en el núcleo y audio en vivo

- **Trabajo realizado.** Modelado del catálogo INI completo y de los tres subsistemas que requieren coordinación entre frontend y núcleo.
- **Resultado en el código.**
  - `src/options.rs` (623 líneas): 14 secciones, 289 especificaciones globales y 9 por jugador para 0–9, con `apply_options` escribiendo `clave\\default=false` en cada valor modificado.
  - `src/frameskip.rs` (449 líneas, 6 pruebas): ventana deslizante 16–512, EMA, p95 cada 8 frames, histeresis, rachas, *spike boost*, 5 modos, compensación de delta-time, *input-latency guard* y aprendizaje por `title_id` (hasta 512 entradas). `core_bridge::apply_frameskip_settings` traduce la selección a claves reales (`Renderer/fps_limit`, `Renderer/nx2_frame_rate_limit`, `Renderer/use_vsync=0`, `Renderer/skip_unbuilt_mesh_draws`, `Renderer/skip_cpu_inner_invalidation`, `Core/sync_core_speed=false`, `Core/use_speed_limit=true`, `Core/speed_limit=100`, `[Romaslator] frame_skip_active` / `frame_skip_fps_limit`), aplicables en caliente con `apply_live_frameskip`.
  - `src/audio.rs` (329 líneas) y `core_bridge::apply_audio_settings`: FFI `ole32` para volumen y silencio de la sesión WASAPI del PID, selección de motor/dispositivo y fijación final de `System/sound_index=0` en `write_core_config`.
  - `src/config.rs` (`SystemConfig::migrate_audio`) normaliza perfiles heredados a las siete claves propias de audio.
- **Evidencia.** 56 pruebas unitarias en total (`cargo test --offline`); captura `docs/screenshots/04_graficos_avanzados.png` y `docs/screenshots/11_starfox_en_ejecucion.png` con FPS en vivo y barra integrada.

## 7. Claves propias y actualizador

- **Trabajo realizado.** Gestión de `prod.keys` y `title.keys` sin depender de instalaciones externas, con sincronización al perfil aislado del núcleo y diagnóstico de arranque; e implementación de la comprobación de releases de GitHub y sustitución controlada del ejecutable.
- **Resultado en el código.** `src/keys.rs` (194 líneas, 2 pruebas) y `src/ui/system_dialogs.rs` (213 líneas); `src/updater.rs` (220 líneas) con `MAX_API_BYTES = 3 MiB`, `MAX_ASSET_BYTES = 256 MiB`, comparación semver y helper temporal lanzado con `CREATE_NO_WINDOW`.
- **Evidencia.** Releases publicadas y verificadas en `https://github.com/ROMASIR-CODE/Romaslator-Rust-Switch/releases`.

## 8. Resto de módulos de dominio y vistas

- **Trabajo realizado.** Implementación de los subsistemas que completan la sesión: biblioteca y escáner (`src/library.rs`, 467 líneas), migración única de perfiles (`src/import.rs`, 556 líneas), Mod Store con ZIP atómico y SHA256 (`src/mod_store.rs`, 468 líneas), bóveda NTAG215 (`src/amiibo.rs`, 339 líneas), temas y fondos (`src/theme.rs`, `src/wallpaper.rs`, `src/html_wallpaper.rs`, 636 / 692 / 537 líneas), benchmark (`src/benchmark.rs`, 318 líneas) y las 15 vistas y diálogos restantes bajo `src/ui/`.
- **Evidencia.** Inventario completo con números de línea y secciones en `docs/ARCHIVOS.md`; 534 declaraciones públicas extraídas del fuente en `docs/FUNCIONES.md`; contratos y límites en `docs/ARQUITECTURA.md`.

## 9. Empaquetado, capturas y documentación técnica

- **Trabajo realizado.** Preparación del paquete portable `Romaslator-v1.0.5-win64-portable.zip` (`romaslator.exe` sin consola, recursos e icono), recorte y validación por OCR de **10 capturas PNG** de la interfaz y de una partida real, generación sistemática de `docs/FUNCIONES.md` desde las declaraciones `pub` del código y redacción del registro formal de ingeniería (`README.md`, `docs/ARQUITECTURA.md`, `docs/ARCHIVOS.md`, `docs/INGENIERIA_INVERSA.md`, `docs/ASISTENCIA_IA.md` y `TODO.md`).
- **Evidencia.** Commit `6ec5279` etiquetado `v1.0.4` y release `497555439`; documentación alineada a `v1.0.5`; auditoría de codificación UTF-8 sin caracteres corruptos en todos los markdowns.


## 9b. Identidad del proceso del núcleo y cierre de la ventana de juego (1.0.5)

- **Trabajo realizado.** `core_bridge::prepare_core_executable` instala una copia propia del núcleo en `config_dir()/core/bin/romaslator-core.exe` con `qt.conf` y `plugins/`, preserva `VS_FIXEDFILEINFO` y reescribe `VS_VERSION_INFO` a Romaslator, de modo que el Administrador de tareas muestra `Romaslator` en lugar del nombre descriptivo de terceros. `launch_core` antepone el directorio del núcleo a `PATH` para resolver sus DLLs y mantiene `EDEN_APPDATA_ROAMING` en `config_dir()/core`. `core_bridge::core_window_alive` y `EmulationSession::poll_core` vigilan la ventana visible del PID propio y, si desaparece tras el margen de arranque, ejecutan `stop()` sobre ese único PID y limpian `EMBEDDED_CORE`, devolviendo la interfaz a la biblioteca sin dejar un núcleo invisible.
- **Evidencia.** `cargo test --offline` 56/56, `cargo build --release --offline` limpio, arranque de Star Fox con `romaslator-core.exe` (descripción `Romaslator`, versión `1.0.5`) y terminación verificada tras `WM_CLOSE` sobre la ventana `SDL_app` del juego.

---

## 10. Límites de la intervención, revisión del autor y bug testing

| Actividad | Big Pickle | Autor (Roma) |
|---|---|---|
| Planificación general y proceso de ingeniería inversa | Análisis de referencia, contraste con el código y mapa de rasgos | **Ideación y dirección de la planificación y del proceso de ingeniería inversa**; selección de alcance y validación en ejecución real |
| Estructuración y código Rust / egui | Borradores, módulos y resolución de incidencias | **Revisión de la estructuración y del código**, integración y criterio de build |
| Rendimiento del frontend Rust | Implementación de los módulos y apoyo en la depuración | **Edición puntual de código para garantizar un mejor rendimiento del frontend Rust** (flujos por frame, carga de arte/banners, telemetría y coste de repintado) |
| Edición de INI, aislamiento, Win32 y WinHTTP | Implementación y depuración (reparse, `HTTP_QUERY_FLAG_NUMBER`, geometría) | Revisión de decisiones, pruebas sobre juegos reales y entorno de destino |
| Bug testing | Reproducción asistida de incidencias y comprobaciones automáticas | **Bug testing completo**: arranques reales, cierre de ventana, rutas de error, regresiones y validación de capturas en su máquina de pruebas |
| Documentación y generación de catálogos | Redacción formal y extracción automatizada de firmas | Revisión de cifras, publicación y mantenimiento |
| Release y verificación | Scripts de empaquetado y comprobación `cargo test` / `cargo build` | Tag, release, publicación y validación final |

La verificación automática ejecutada sobre `v1.0.5` arroja `cargo test --offline` con **56/56 pruebas superadas**, `cargo check --all-targets` y `cargo build --release --offline` sin advertencias. La planificación y el proceso de ingeniería inversa, la revisión de la estructuración y del código, las ediciones puntuales de rendimiento del frontend Rust, el bug testing completo y la validación de partidas reales y capturas corresponden a **Roma**.
