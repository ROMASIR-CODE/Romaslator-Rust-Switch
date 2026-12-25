# Análisis técnico y decisiones de adaptación

**Versión documentada:** 1.0.5 · **Ámbito:** comportamiento observable del núcleo compatible con Switch 1 / Switch 2 y su traducción a la capa Rust de Romaslator

Este documento registra las fuentes de referencia analizadas, el mapa entre las capacidades del núcleo y los módulos implementados en Romaslator, y las decisiones de arquitectura adoptadas para lograr un frontend independiente, aislado y sin marcas de terceros.

---

## 1. Fuentes analizadas

| Fuente | Aportación a Romaslator |
|---|---|
| Documentación de usuario del núcleo | Identidad de consola Switch 1 / Switch 2, modelo de compatibilidad comunitaria y estructura de perfil |
| Índice de capacidades | Perfil de usuario, ajustes, gráficos, mods, almacenamiento, CLI, controles, Amiibo y registro |
| Referencia de línea de comandos | Paridad de flags: `<ruta>`, `-g`, `-c`, `-d`, `-n`, `-s`, `-u`, `-i`, `-x`, `-v`, `-h`; deliberadamente **sin `-f`** |
| Referencia de gráficos | Modelo HDR (`Off`/`Auto`/`On`, HDR10 PQ BT.2020 y scRGB), AA (`FXAA`/`SMAA`), filtros de textura, anisotropía y estado dinámico |
| Referencia de ajustes | *Apply recommended settings*, fastmem / host MMU, cachés persistentes y de pipelines, precedencia entre ajustes globales y overrides por título |
| Referencia de mods | Jerarquía `load/<TITLE_ID>`, `sdmc` como tarjeta SD emulada, activado por juego y frameworks |
| Perfil del hilo GPU | División frontal/trasera en llamadas a método, anillo SPSC `{engine, method, argument}`, espejo de registros para macros MME y puntos de sincronización |

Se inspeccionaron asimismo las convenciones de carpetas de guardados `<TITLE_ID>_<Nombre>` y la coexistencia de perfiles heredados para diseñar una migración sin pérdida de datos.

---

## 2. Mapa de rasgos: referencia → Romaslator

| Subsistema | Implementación en Romaslator | Archivos |
|---|---|---|
| Frontend de referencia (C++) | Frontend nativo `eframe`/`egui 0.38.1` sobre `glow` (OpenGL), sin ciclo moc/uic ni enlace a Vulkan SDK; menú compacto, toolbar, barra lateral, cuadrícula 2:3 y panel de detalles fijo | `src/ui/*`, `src/main.rs` |
| Migración única y perfil propio | `import::migrate_legacy_data_once()` copia una sola vez guardados, NAND, `load`, Amiibo, iconos y arte al perfil propio, sellado con `config_dir()/legacy_data_migrated`; asistente manual (`KeepOldData`, `Move`, `Link`, `StartFresh`) con recuperación de importaciones interrumpidas; en ejecución no se lee ningún perfil externo | `src/import.rs`, `src/ui/import_view.rs` |
| Paridad de CLI | `CliArgs` con los flags documentados, validación de puerto `1..65535` e índice de usuario; sin `-f` | `src/emulation.rs`, `src/main.rs` |
| Biblioteca NSP / XCI / NRO / NCA / **NUP** | `Library::scan_roots` acotado a 20 000 archivos, reconocimiento de magic `PFS0`/`HFS0`/`XCI`/`NRO`/`NCA`/`NUP`, `title_id` de 16 hexadecimales o resolución desde nombres de guardados (fallback `CUSTOM-*`), carátulas `<TITLE_ID>.jpg/png`, favoritos y overrides | `src/library.rs`, `src/ui/library_view.rs` |
| Catálogo completo de opciones | 14 secciones INI (`UI` con `applies_to_core = false`), 289 especificaciones globales y 9 por jugador para 0–9, con enumeraciones canónicas, rangos, descripciones e icono; widgets tipados, buscador y sincronización con el INI efectivo | `src/options.rs`, `src/ui/options_view.rs` |
| Iconografía | 54 símbolos vectoriales 16×16 implementados en `Icon::paint` y widgets asociados (pastillas de 32 px, radio de tarjetas configurable); cero dependencia de glifos Unicode | `src/icons.rs` |
| Amiibo NTAG215 | Bóveda de 540 bytes, validación de `CC_BYTES` y BCC0/BCC1, `AmiiboId`, importar, montar/desmontar, ID aleatorio, formatear con copia y restaurar | `src/amiibo.rs`, `src/ui/amiibo_view.rs` |
| Gráficos: escalado, upscaler, AA, filtros, HDR, cachés | `GraphicsConfig` y vistas *Gráficos avanzados* / *Sistema y controles*; *Aplicar recomendados* restaura el perfil gráfico sin alterar región ni idioma | `src/config.rs`, `src/ui/advanced_graphics.rs` |
| *GPU thread split* / *NX2 boost* / *fastmem* | Flags persistentes en `GraphicsConfig` y `CoreSettings`, traducidos a `Renderer/pin_gpu_threads` y `Cpu/cpuopt_*` en el INI | `src/config.rs`, `src/emulation.rs`, `src/core_bridge.rs` |
| Arte del juego y banner del fondo | Buscador propio por ID, separación estricta de arte vertical (`w/h <= 1.55`) y ancho (`w/h >= 1.35`), banner fijado al juego seleccionado en `Order::Background` con difuminado | `src/artwork.rs`, `src/banner.rs`, `src/ui/game_artwork_view.rs` |
| Ventana única y barra integrada | Ventana raíz borderless en el área de trabajo (`GetMonitorInfoW` / `SM_CXWORKAREA`), ventana del núcleo incrustada como hijo bajo una barra compacta de una fila, reescalado con `SetWindowPos(SWP_NOACTIVATE \| SWP_NOZORDER)`, F11 / Ctrl+F11 / Esc, sin popups sobre el juego | `src/core_bridge.rs`, `src/ui/game_bar.rs`, `src/ui/mod.rs` |
| Mods por juego + `sdmc` + frameworks | `ModStore` con catálogo JSON, ZIP atómico con SHA256, activado global/por `title_id` y `effective_paths` que incluye `mods_dir` y `load/<TITLE_ID>` | `src/mod_store.rs`, `assets/mod_catalog.json` |
| Informes de compatibilidad | `CompatibilityStatus` (7 estados) y `CompatibilityReport` con telemetría real y editor revisable | `src/emulation.rs`, `src/ui/logs_view.rs` |
| Ranuras de estado | Ranuras 1–8 con `SaveSlot` JSON (tiempo de juego + `learned_skip`); los savestates binarios permanecen en `TODO.md` | `src/emulation.rs`, `src/ui/system_view.rs` |
| Logs con filtro | `LogLine` (2 000 líneas máximo, recorte de las 500 más antiguas) y visor con `-x <filtro>` | `src/emulation.rs`, `src/ui/logs_view.rs` |
| Firmware y claves | `inspect_firmware` y `src/keys.rs` detectan, importan y sincronizan `prod.keys`/`title.keys` hacia `config_dir()/core/lichii/keys`, con diagnóstico de NCA cifrado al lanzar | `src/emulation.rs`, `src/keys.rs`, `src/ui/system_dialogs.rs` |
| Actualización directa | `src/updater.rs` consulta `/releases/latest` por WinHTTP, compara semver, selecciona el ZIP portable de Windows y sustituye `romaslator.exe` mediante un helper temporal | `src/updater.rs`, `src/ui/system_dialogs.rs` |

---

## 3. Decisiones de adaptación

### 3.1. Rust + egui frente a C++ con toolkit externo

Elimina el ciclo de metadatos `moc`/`uic` y el enlace al Vulkan SDK para compilar la interfaz, manteniendo un único binario obtenible con `cargo build --release`, sin consola (`windows_subsystem = "windows"` y `attach_console()` únicamente para `-v`/`-h`). El backend `glow` cubre la presentación de la interfaz; la emulación de Switch 1/2 y el renderer Vulkan corresponden al núcleo nativo gobernado por `core_bridge.rs`.

### 3.2. Pino Mate como identidad y rendimiento

Seis presets boscosos (*Pino Mate* predeterminado, *Bosque Profundo*, *Musgo y Roble*, *Claro del Bosque*, *Noche de Pinares* y *Helecho*) y 11 slots RGB editables en *Colores y fondos*. El fondo por defecto `WallpaperKind::Pine` pinta `PINE_RGB = [25, 56, 38]` desde una textura uniforme 8×8 cacheada en `LayerId::background()` a pantalla completa: sin animación, sin repaints periódicos y sin zonas sin pintar. El bosque procedimental queda como modo opcional a 560×360 y 4 Hz. El color de acento del menú es independiente del fondo para conservar contraste con wallpapers claros.

### 3.3. Icono adaptado

Se partió de la imagen pública `assets/icon_source.jpg` (350×350), recortada al cuadrado y enmarcada con borde verde bosque redondeado, generando `assets/romaslator.ico` (16/32/64/256/512) y los PNG sueltos; `assets/romaslator_256.png` se embebe en `src/main.rs` mediante `include_bytes!`.

### 3.4. Persistencia atómica y fail-closed

`AppConfig::save` escribe `.json.tmp` y renombra; un JSON corrupto se respalda a `.json.bak` antes de restaurar los valores por defecto. Los mods se extraen en `.tmp_*` y solo se publican si la extracción completa y la verificación SHA256 finalizan correctamente. Toda lectura de entrada externa se acota antes de emplearse.

### 3.5. Frontera de proceso aislada y ventana única

`EmulationSession::start` construye `CoreSettings`, sincroniza las claves con `keys::sync_keys_to_core()` e invoca `core_bridge::write_core_config`, que:

1. Toma como base el INI de entrada y aplica `sanitize_legacy_paths` para reubicar cualquier ruta heredada `/lichii/` o `/eden/` hacia `config_dir()`.
2. Fusiona el catálogo completo de `options::apply_options` y los overrides de `config/custom/<TITLE_ID>.ini`, escribiendo `clave\\default=false` en cada clave tocada.
3. Fija `fullscreen_mode=0` y `[UI] fullscreen=false` para que el núcleo no reafirme su estado de ventana al modificar `GWL_STYLE`.
4. Aplica al final `apply_audio_settings` (salida Cubeb/WASAPI, volumen del perfil, `audio_muted=false`, `muteWhenInBackground=false`, `System/sound_index=0`), `apply_frameskip_settings` y `apply_brand_settings` (sustitución de cadenas de identidad heredadas por `Romaslator`, sin alterar rutas de datos), de modo que ningún perfil importado, catálogo u override pueda revertirlos.

El núcleo arranca con `-c <ini> -g <juego>` y `CREATE_NO_WINDOW`, con `EDEN_APPDATA_ROAMING = config_dir()/core`, de forma que logs, caché de shaders, NAND y claves permanecen exclusivamente en el perfil de Romaslator. `retitle_core_window` extrae los FPS en vivo del título (`LAST_CORE_FPS`), reescribe el título a `Romaslator — <título>` y aplica el icono propio a las ventanas del PID. F11 / Ctrl+F11 / Esc y *Volver al menú* se gestionan desde `F11Watcher` y `game_bar.rs`, restaurando la biblioteca cargada sin marcas ajenas en pantalla y sin intervenir sobre procesos externos.

### 3.6. Frame-skip con efecto real en el núcleo

El núcleo no dispone de una clave `frame_skip`. `apply_frameskip_settings` traduce la selección de Romaslator a parámetros reales al final del INI: `Renderer/fps_limit` y `Renderer/nx2_frame_rate_limit` según modo y objetivo, `Renderer/use_vsync=0` cuando está activo, `Renderer/skip_unbuilt_mesh_draws`, `Renderer/skip_cpu_inner_invalidation`, `Core/sync_core_speed=false` (avance del núcleo por tiempo real de cada frame), `Core/use_speed_limit=true`, `Core/speed_limit=100` y las claves de estado `[Romaslator] frame_skip_active` / `frame_skip_fps_limit`. El cambio se aplica en caliente reescribiendo el INI y relanzando el núcleo de la sesión activa (`apply_live_frameskip`). El algoritmo de `src/frameskip.rs` aporta además ajuste adaptativo y *warm start* por `title_id`, sin listas blancas por juego.

---

## 4. Extras propios de Romaslator

### 4.1. Buscador de arte por ID y banner del fondo

`src/artwork.rs` no utiliza proxy ni perfiles de terceros. `ArtworkRequest::AutoById` analiza un Title ID de 16 dígitos hexadecimales contra los metadatos públicos de eShop (`https://api.nlib.cc/nx/<TID>?lang=es`, respaldo `en`) para resolver nombre, portada, banner y capturas oficiales, y amplía la galería con Steam (`storesearch`/`appdetails` + CDN) o SteamGridDB con clave personal (`OnlineSource::PersonalKey`). Las categorías son `Grid`, `Icon`, `Hero`, `Banner` y `Photos`; `fold_char` y `normalized_tokens` igualan nombres acentuados.

El transporte WinHTTP fija `HTTP_QUERY_FLAG_NUMBER` en `HTTP_QUERY_STATUS_CODE`; sin ese indicador el código HTTP leído era 0 y toda consulta en línea fallaba. Las respuestas e imágenes se cachean en `config_dir()/artwork/romaslator/{api,img,chosen}` con TTL de 7 días y las descargas se canalizan por `ArtworkWorker` (`std::sync::mpsc`). `core_bridge::watch_logged_title_id` vigila el log aislado y promueve los ID sintéticos `CUSTOM-*` al Title ID real del arranque, disparando la búsqueda automática desde `RomaslatorApp::poll_title_id_discovery`. Las carátulas se reescalan a 600×900 (2:3) con `contain` nítido sobre fondo difuminado y los banners hasta 3840×1600 conservando proporción. `BannerEngine::select_path` fija `preferred_path` al banner del juego seleccionado y desactiva la rotación automática, con crossfade al cambiar de juego; `paint_banner_window` dibuja en `Order::Background` dentro de la banda reservada por `ui/mod.rs`, sobre el wallpaper pero sin tapar menús, opciones, popups ni modales.

### 4.2. Promoción automática del `title_id` y verificación

La vigilancia del log aislado resuelve el identificador real del arranque actual y evita confundirlo con arranques previos: parte del tamaño previo del archivo y resetea el offset a cero si detecta truncado por parte del núcleo. El comportamiento verificado incluye `Pokemon_BD.nsp` → `0100000011D90000`, `Pokemon_SP.nsp` → `010018E011D92000` y `Star Fox.nup` (`0400E88025B1A000`) a 71 FPS, sin `Error 14` ni `0007-000E`.

### 4.3. Salida de audio real y control en vivo

`SystemConfig` es la única fuente de verdad de las siete claves propias (`Audio/output_engine`, `output_device`, `input_device`, `volume`, `audio_muted`, `muteWhenInBackground` y `System/sound_index`). Nace con `audio_backend = "Auto"` (Cubeb/WASAPI), `audio_volume = 1.0`, `audio_muted = false` y `system_sound_index = 0` (sin tonos de interfaz; la migración normaliza perfiles heredados). `apply_audio_settings` fija `System/sound_index=0` al final de `write_core_config`. `src/audio.rs` controla en vivo la sesión WASAPI del PID del núcleo mediante FFI `ole32` sin crates nuevos y enumera los dispositivos de salida; el menú *Audio*, el control rápido y los atajos `Ctrl+M`, `Ctrl+-` y `Ctrl++` ajustan volumen y silencio sin relanzar, mientras que el cambio de motor o dispositivo se aplica al reiniciar.

### 4.4. Claves propias y actualizador

`src/keys.rs` gestiona `prod.keys` y `title.keys` en `config_dir()/keys`, los sincroniza con `config_dir()/core/lichii/keys`, identifica contenedores cifrados que requieren claves y ofrece diagnóstico de arranque. `src/updater.rs` implementa la consulta de releases, la comparación semver y la sustitución controlada del ejecutable con límites de 3 MiB para la respuesta de la API y 256 MiB para el ZIP.

### 4.5. Fondos configurables

`src/wallpaper.rs` y `src/html_wallpaper.rs` incorporan cuatro modos adicionales al tema plano: **Pino Mate uniforme** (por defecto, 8×8 sin animación), **bosque procedural** (560×360 a 4 Hz), **imagen** PNG/JPEG/WebP/BMP y **GIF animado** hasta 120 fotogramas, y **HTML/CSS/SVG local** (variables `--*`, `background-color`, `linear-gradient`, `radial-gradient`, `url()`, `<img src>` y `<rect>`/`<circle>`/`<ellipse>`, sin URLs externas y limitado a 2048×2048). Ajustes completos de opacidad, desenfoque de caja, brillo, zoom, offset X/Y, tinte + intensidad, paralaje, velocidad y *Cover / Contain / Stretch / Tile*, con caché invalidada por `mtime`.

### 4.6. Mod Store y frame-skip global

`src/mod_store.rs` añade un catálogo JSON (`assets/mod_catalog.json`, 6 entradas iniciales, 7 categorías), búsqueda y filtrado, instalación ZIP con SHA256 opcional, límites de 512 MiB comprimidos / 2 GiB descomprimidos / 4 096 entradas, saneamiento contra *path traversal*, activación global o por `title_id` y desinstalación, compatible con `load/<TITLE_ID>`.

`src/frameskip.rs` implementa el algoritmo global expuesto en *Gráficos avanzados*: ventana deslizante de 16–512 muestras, EMA (`alpha = 2/(N+1)`) y p95 cada 8 frames, presupuesto `1000 / target_fps` ampliado un 15 % con entrada activa, histeresis en ms, rachas `consecutive_slow`/`consecutive_fast`, *spike boost* si `p95 > 1.45 × presupuesto`, modos `Off`/`Manual`/`Auto`/`AutoAggressive`/`Eco`, compensación de delta-time, `effective_max_skip() = min(max_skip, target_fps / min_fps_floor - 1, 12)` y `LearnedProfile` por `title_id` (tope 512) reutilizado como *warm start*.

### 4.7. Switch 1 / Switch 2 y procesamiento por título

`ConsoleMode` alterna entre *Nintendo Switch* y *Nintendo Switch 2* en `CoreSettings`, junto con `nx2_boost` y `gpu_thread_split`. `PerGameSettings` permite override de resolución, salto de frames, addons, estado de compatibilidad y notas; `Library::scan_addons` detecta subcarpetas de addons junto a cada juego. `GraphicsConfig` conserva `fast_memcpy` (host MMU), cachés de pipelines y shaders, compilación asíncrona, `disable_surface_cache`, HDR, dithering, upscaler, frame generation, VSync, límite FPS y modo dock.
