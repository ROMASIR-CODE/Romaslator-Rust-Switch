# Diseño técnico: de la arquitectura de referencia a Romaslator

Este documento registra el análisis del comportamiento observable del núcleo compatible con Switch 1 / Switch 2, las decisiones de adaptación a Rust para **Romaslator** y los extras propios añadidos sobre esa base.

## Fuentes analizadas

| Fuente | Qué aportó a Romaslator |
|---|---|
| Documentación de usuario del núcleo | Identidad, compatibilidad Switch 1 / Switch 2, licencia GPL, modelo de compatibilidad comunitaria |
| Índice de capacidades | Perfil de usuario, ajustes, gráficos, mods, almacenamiento, CLI, controles, Amiibo, multijugador y registro |
| Referencia de línea de comandos | Paridad de flags de arranque: `<ruta>`, `-g`, `-c`, `-d`, `-n`, `-s`, `-u`, `-i`, `-x`, `-v`, `-h` (sin `-f`) |
| Referencia de gráficos | Modelo HDR (Off/Auto/On, HDR10 PQ BT.2020 y scRGB), AA (FXAA/SMAA), filtros de textura, anisotropía, estado dinámico |
| Referencia de ajustes | *Apply recommended settings* con *Save & review*, fastmem / host MMU, cachés persistentes y de pipelines, semántica de ajustes globales frente a overrides por juego |
| Referencia de mods | Estructura `load/<TITLE_ID>`, `sdmc` como tarjeta SD emulada, activado por juego en *Add-ons*, frameworks y rutas `sdmc/ultimate/mods` |
| Perfil del hilo GPU | División frontal/trasera en el punto de llamadas a método, anillo SPSC `{engine, method, argument}`, espejo de registros para macros MME y puntos de sincronización |

Además se inspeccionaron las convenciones de carpetas de guardados `<TITLE_ID>_<Nombre>` y la coexistencia de perfiles heredados para garantizar la migración sin pérdida de datos.

## Mapa de rasgos: núcleo de referencia → Romaslator

| Subsistema | Implementación en Romaslator | Archivo |
|---|---|---|
| Frontend de referencia (C++) | Frontend nativo `eframe`/`egui` 0.38 sobre `glow` (OpenGL), sin dependencia de toolkit externo ni Vulkan SDK para compilar; menú compacto, toolbar, barra lateral, cuadrícula 2:3 y panel de detalles fijo | `src/ui/*`, `src/main.rs` |
| Migración única de datos / perfil propio | `migrate_legacy_data_once()` copia una sola vez guardados, NAND, load, amiibo, iconos y arte al perfil propio; asistente de importación manual (`KeepOldData`, `Move`, `Link`, `StartFresh`) y recuperación de importación interrumpida; en ejecución no se lee ningún perfil externo | `src/import.rs`, `src/ui/import_view.rs` |
| Paridad de CLI | `CliArgs` con los flags documentados, validación de puerto 1..65535 e índice de usuario; sin `-f` | `src/emulation.rs`, `src/main.rs` |
| Biblioteca NSP / XCI / NRO / NCA / **NUP** | `Library::scan_roots` acotado a 20 000 archivos, detección de magic `PFS0`/`HFS0`/`XCI`/`NRO`/`NCA`/`NUP`, `title_id` de 16 hexadecimales o resolución desde nombres de guardados (fallback `CUSTOM-*`), carátulas `<TITLE_ID>.jpg/png`, favoritos y overrides | `src/library.rs`, `src/ui/library_view.rs` |
| Catálogo completo de opciones | 14 secciones INI modeladas con enumeraciones canónicas, rangos, descripciones e iconos; widgets tipados, buscador, pestaña Jugadores 0–9 y sincronización con el INI efectivo | `src/options.rs`, `src/ui/options_view.rs` |
| Iconografía | 53 símbolos vectoriales 16×16 y widgets (pastillas 32 px, radio 17; tarjetas radio 18); cero dependencia de glifos Unicode | `src/icons.rs` |
| Amiibo NTAG215 | Bóveda de 540 bytes, validación BCC0/BCC1, `AmiiboId`, importar, montar/desmontar, ID aleatorio, formatear con copia y restaurar | `src/amiibo.rs`, `src/ui/amiibo_view.rs` |
| Gráficos: escalado, upscaler, AA, filtros, HDR, cachés | `GraphicsConfig` y vistas *Gráficos avanzados* / *Sistema y controles*; *Aplicar recomendados* restaura el perfil sin tocar región ni idioma | `src/config.rs`, `src/ui/advanced_graphics.rs` |
| *GPU thread split* / *NX2 boost* / *fastmem* | Flags persistentes en `GraphicsConfig` y `CoreSettings`, documentados en `TODO.md` | `src/config.rs`, `src/emulation.rs`, `TODO.md` |
| Arte del juego y banner del fondo | Galería local y búsqueda en línea/API, separación estricta de iconos verticales y banners anchos, banner fijado al juego seleccionado en `Order::Background` con difuminado | `src/artwork.rs`, `src/banner.rs`, `src/ui/game_artwork_view.rs` |
| Ventana única, barra integrada y reescalado | La ventana raíz de Romaslator ocupa el área de trabajo sin tapar la barra de tareas (`GetMonitorInfoW` / `SM_CXWORKAREA`) y el núcleo se reparenta como `WS_CHILD` bajo una barra compacta de una fila; el juego se reescala con la ventana (`SetWindowPos` con `SWP_NOACTIVATE \| SWP_NOZORDER`) y F11 alterna a ventana decorada centrada; sin popups sobre el juego ni solapes | `src/core_bridge.rs`, `src/ui/game_bar.rs`, `src/ui/mod.rs` |
| Mods por juego + `sdmc` + frameworks | `ModStore` con catálogo JSON, ZIP atómico con SHA256, activado global/por `title_id`, y `effective_paths` que incluye `mods_dir` y `load/<TITLE_ID>` | `src/mod_store.rs`, `assets/mod_catalog.json` |
| Informes de compatibilidad | `CompatibilityStatus` (7 estados) + `CompatibilityReport` con telemetría real del motor y editor revisable | `src/emulation.rs`, `src/ui/logs_view.rs` |
| Ranuras de estado | Ranuras 1–8 con `SaveSlot` JSON (tiempo de juego + `learned_skip`); savestates binarios en `TODO.md` | `src/emulation.rs`, `src/ui/system_view.rs` |
| Logs con filtro | `LogLine` (2000 líneas máx.) y visor con `-x <filtro>` | `src/emulation.rs`, `src/ui/logs_view.rs` |
| Firmware / claves | `inspect_firmware` y `src/keys.rs` detectan, importan y sincronizan `prod.keys` / `title.keys` en el perfil propio y en el directorio aislado del núcleo; diagnóstico de NCA cifrado al lanzar | `src/emulation.rs`, `src/keys.rs`, `src/ui/system_dialogs.rs` |
| Actualización directa | `src/updater.rs` consulta `releases/latest` por WinHTTP, selecciona el ZIP portable de Windows, extrae `romaslator.exe` y sustituye el ejecutable en caliente mediante un helper temporal | `src/updater.rs`, `src/ui/system_dialogs.rs` |

## Decisiones de adaptación

1. **Rust + egui en lugar de C++ con toolkit externo.** Elimina el ciclo de metadatos moc/uic y el enlace a Vulkan SDK, manteniendo un binario único y compilable con `cargo build --release`, sin terminal (`windows_subsystem = "windows"` y `attach_console()` solo para `-v`/`-h`). El backend `glow` cubre la interfaz; la ejecución Switch 1/2 y el renderer Vulkan corren en el núcleo nativo gobernado por `core_bridge.rs`.
2. **Pino mate como identidad y rendimiento.** Seis presets boscosos (*Pino Mate* predeterminado, *Bosque Profundo*, *Musgo y Roble*, *Claro del Bosque*, *Noche de Pinares*, *Helecho*) y 11 slots RGB editables en *Colores y fondos*. El fondo por defecto `WallpaperKind::Pine` pinta `PINE_RGB = [25, 56, 38]` desde una textura uniforme 8×8 cacheada en `LayerId::background()` a pantalla completa: sin animación, sin repaints periódicos y sin zonas sin pintar. El bosque procedimental queda como modo opcional a 560×360 y 4 Hz. El color de acento del menú es independiente del fondo para conservar contraste con wallpapers claros.
3. **Icono adaptado.** Se partió de la imagen pública indicada en el expediente (`assets/icon_source.jpg`, 350×350), se recortó al cuadrado y se enmarcó con borde verde bosque redondeado, generando `assets/romaslator.ico` (16/32/64/256/512) y los PNG sueltos; `assets/romaslator_256.png` se embebe en el ejecutable con `include_bytes!`.
4. **Persistencia atómica y fail-closed.** `AppConfig::save` escribe `.json.tmp` y renombra; un JSON corrupto se respalda a `.json.bak` antes de restaurar defaults. Los mods se extraen en `.tmp_*` y solo se publican si toda la extracción y la verificación SHA256 pasan.
5. **Frontera de proceso aislada y ventana única.** `EmulationSession::start` construye `CoreSettings`, sincroniza las claves con `keys::sync_keys_to_core()` y llama a `core_bridge::write_core_config`, que parte del INI propio, sanea cualquier ruta heredada `/lichii/` o `/eden/` hacia `config_dir()`, fusiona el catálogo completo de `options::apply_options` y los overrides de `config\custom\<TITLE_ID>.ini`, forzando `clave\default=false` en cada clave modificada. El núcleo arranca con `-c <ini> -g <juego>` y `CREATE_NO_WINDOW` con `EDEN_APPDATA_ROAMING=<config_dir>/core`, de modo que logs, caché de shaders, NAND y claves viven exclusivamente en el perfil de Romaslator; sin `-f`, `fullscreen_mode=0` y `[UI] fullscreen=false`. Al final se aplican `apply_audio_settings` (salida real Cubeb/WASAPI, sin tonos de interfaz: `System/sound_index=0`), `apply_frameskip_settings` y `apply_brand_settings` (identidad heredada sustituida por `Romaslator` y rutas reubicadas). Romaslator mantiene una sola ventana: raíz borderless dentro del área de trabajo con la barra compacta en la parte superior y la ventana del núcleo incrustada como hijo justo debajo, reescalándose con ella; `retitle_core_window` conserva el sufijo de FPS en vivo al reescribir el título y aplica el icono propio a todas las ventanas del PID. F11 / Ctrl+F11 / Esc y *Volver al menú* se gestionan desde `F11Watcher` y `game_bar.rs` restaurando la biblioteca cargada, sin marcas de terceros en pantalla.
6. **Frame-skip con efecto real en el núcleo, sin tablas por juego.** El núcleo no dispone de una clave `frame_skip`; `apply_frameskip_settings` traduce la selección de Romaslator a parámetros reales al final del INI: `Renderer/fps_limit` y `Renderer/nx2_frame_rate_limit` según modo y objetivo, `Renderer/use_vsync=0`, `Renderer/skip_unbuilt_mesh_draws`, `Renderer/skip_cpu_inner_invalidation`, `Core/sync_core_speed=false` (avance del núcleo por tiempo real de cada frame), `Core/use_speed_limit=true` y `Core/speed_limit=100`. El cambio se aplica en caliente reescribiendo el INI y relanzando el núcleo de la sesión activa (`apply_live_frameskip`). El algoritmo de telemetría de `src/frameskip.rs` sigue aportando el ajuste adaptativo y el *warm start* opcional por `title_id`, sin listas blancas por juego.

## Extras propios de Romaslator

### Catálogo completo de opciones

`src/options.rs` agrupa 14 secciones del INI (`UI` con `applies_to_core=false`), con enums canónicos, metadatos por clave, normalización de valores y generación de líneas `clave=value` / `clave\default=false`. `src/ui/options_view.rs` expone navegación por secciones, búsqueda, controles tipados y pestaña Jugadores 0–9. Al arrancar, `AppConfig::sync_core_options` importa los valores efectivos existentes para que el catálogo refleje el estado real del núcleo.

### Amiibo NTAG215

`src/amiibo.rs` guarda etiquetas de 540 bytes en `%APPDATA%\romaslator\amiibo`, valida prefijo de 4 bytes y BCC0/BCC1, calcula `AmiiboId` (series, versión, tipo de figura y numeración), y monta la etiqueta seleccionada en la ruta esperada por el juego junto a `Controls/random_amiibo_id`. Formatear crea una copia de seguridad automática; restaurar recupera la más reciente.

### Frame-skip genérico global (Gráficos avanzados)

`src/frameskip.rs` implementa el algoritmo central, expuesto en `src/ui/advanced_graphics.rs`:

- Ventana deslizante de 16–512 tiempos de entrega, **EMA** (`alpha = 2/(N+1)`) y **p95** recalculado cada 8 frames.
- Presupuesto `1000 / target_fps` ampliado un 15 % cuando `input_active` (*input-latency guard*), con **histeresis en ms** y rachas `consecutive_slow` / `consecutive_fast` para evitar oscilación.
- **Spike boost** cuando `p95 > 1.45 × presupuesto`; modos `Off`, `Manual`, `Auto`, `AutoAggressive` y `Eco`.
- **Compensación de delta-time**: `accumulated_ms += dt` mientras se saltan frames y se entrega completo al frame presentado, de modo que la simulación no se ralentiza.
- `effective_max_skip() = min(max_skip, target_fps / min_fps_floor - 1, 12)` con suelo de 10 FPS; límite duro de 12 saltos.
- `LearnedProfile` por `title_id` (tope 512) con EMA incremental reutilizado como *warm start* al relanzar un título.
- Traducción final a claves reales del núcleo (`apply_frameskip_settings` en `src/core_bridge.rs`) y aplicación en caliente desde la barra del juego y *Gráficos avanzados* (`apply_live_frameskip` en `src/ui/mod.rs`).

### Fondos de pantalla configurables

`src/wallpaper.rs` y `src/html_wallpaper.rs` añaden cuatro modos más allá del tema plano:

- **Pino mate uniforme** (`render_pine`, `PINE_RGB = [25, 56, 38]`), activo por defecto: textura 8×8 sin animación ni coste por frame.
- **Bosque nativo procedimental** (`render_forest`), opcional: cielo, bruma, disco solar, capas de árboles, hierba y motas a 4 Hz sobre textura 560×360.
- **Imagen** PNG/JPEG/WebP/BMP, **GIF animado** hasta 120 fotogramas con retardos por frame, y **HTML/CSS/SVG local** (`assets/wallpaper_forest.html`).
- El rasterizador HTML interpreta variables `--*`, `background-color`, `linear-gradient`, `radial-gradient`, `url()`, `<img src>` y `<rect>`/`<circle>`/`<ellipse>` con rellenos sólidos; ignora URLs externas y limita la textura a 2048×2048.
- Ajustes completos: opacidad, desenfoque de caja, brillo, zoom, offset X/Y, tinte + intensidad, paralaje con el puntero, velocidad de animación y *Cover / Contain / Stretch / Tile*. Caché invalidada por `mtime`.

### Banner del juego seleccionado y galería de arte

`src/artwork.rs` implementa un buscador propio sin proxy ni perfiles externos: `ArtworkRequest::AutoById` analiza un Title ID de 16 dígitos hexadecimales contra los metadatos públicos de eShop (`api.nlib.cc/nx/<TID>?lang=es`, con respaldo `en`) para resolver nombre, portada, banner y capturas oficiales, y amplía la galería con Steam `storesearch`/`appdetails` y su CDN (`OnlineSource::Catalog`, sin clave) o SteamGridDB con clave personal (`OnlineSource::PersonalKey`); `ArtworkCategory::Photos` añade la pestaña de fotos y `fold_char`/`normalized_tokens` igualan nombres acentuados. Las consultas WinHTTP fijan `HTTP_QUERY_FLAG_NUMBER` en `HTTP_QUERY_STATUS_CODE`, sin lo cual el estado leído era 0 y toda consulta en línea fallaba. Respuestas e imágenes se cachean en `config_dir()/artwork/romaslator/{api,img,chosen}` y las descargas se canalizan por un worker `std::sync::mpsc`. `src/core_bridge.rs::watch_logged_title_id` vigila el log aislado del núcleo y promueve los ID sintéticos `CUSTOM-*` al Title ID real del juego arrancado, disparando la búsqueda automática desde `src/ui/mod.rs::poll_title_id_discovery`. Carátulas e iconos se reescalan a 600×900 (2:3) con `contain` nítido sobre fondo difuminado; banners hasta 3840×1600 conservando proporción. `src/library.rs::banner_path` y `src/banner.rs` aceptan exclusivamente arte ancho (`w/h >= 1.35`) para banners y exclusivamente arte vertical (`w/h <= 1.55`) para iconos, sin reciclar uno como otro. `BannerEngine::select_path` fija `preferred_path` al banner del juego seleccionado y desactiva la rotación automática, con difuminado al cambiar de juego. `paint_banner_window` dibuja en `Order::Background` dentro de la banda reservada por `ui/mod.rs`, de modo que el banner queda sobre el wallpaper pero nunca tapa la barra de menús, las opciones, los popups ni los modales.

### Salida de audio real y control en vivo

`SystemConfig` es la única fuente de verdad de las siete claves propias (`Audio/output_engine`, `output_device`, `input_device`, `volume`, `audio_muted`, `muteWhenInBackground`, `System/sound_index`). Nace con `audio_backend="Auto"` (Cubeb/WASAPI), `audio_volume=1.0`, `audio_muted=false` y `system_sound_index=0` (sin tonos de interfaz; la migración normaliza perfiles heredados). `apply_audio_settings` escribe esas claves al final de `write_core_config`, fijando `System/sound_index=0`, para que ni un perfil importado, ni el catálogo, ni un override por título puedan silenciar el juego ni activar sonidos de menú. `src/audio.rs` controla en vivo la sesión WASAPI del PID del núcleo mediante FFI `ole32` sin crates nuevos, y enumera los dispositivos de salida; el menú «Audio» de la barra, el control rápido de volumen/silencio y los atajos `Ctrl+M`, `Ctrl+−` y `Ctrl++` ajustan volumen y mute sin relanzar, mientras que el cambio de motor o dispositivo se aplica al relanzar.

### Mod Store con catálogo y verificación

Sobre la carpeta de mods tradicional se añade `src/mod_store.rs`: catálogo `assets/mod_catalog.json` (6 entradas iniciales, 7 categorías), búsqueda y filtrado, instalación ZIP con SHA256 opcional, límites de 512 MB comprimidos / 2 GB descomprimidos / 4096 entradas, saneamiento contra *path traversal*, activado global o por `title_id`, y desinstalación. Compatible con la jerarquía `load/<TITLE_ID>` y con `sd_card_dir` libre para frameworks.

### Switch 1 / Switch 2 y procesamiento por título

`ConsoleMode` alterna entre *Nintendo Switch* y *Nintendo Switch 2* en `CoreSettings`, junto a `nx2_boost` y `gpu_thread_split`. `PerGameSettings` permite override de resolución, salto de frames, addons, estado de compatibilidad y notas; `Library::scan_addons` detecta subcarpetas de addons junto a cada juego. `GraphicsConfig` preserva `fast_memcpy` (host MMU), cachés de pipelines y shaders, compilación asíncrona, `disable_surface_cache`, HDR, dithering, upscaler, frame generation, VSync, límite FPS y modo dock.
