# Ingeniería inversa: Lichii → Romaslator

Este documento registra el análisis de la documentación pública y el comportamiento observable de **Lichii** (rama `nx2`, fork descendiente de Eden / yuzu / Sudachi / Eglantine), las decisiones de adaptación a Rust para **Romaslator** y los extras propios añadidos sobre el diseño original.

## Fuentes analizadas

Repositorio `https://github.com/zortos293/Lichii`, rama `nx2`:

| Fuente | Qué aportó a Romaslator |
|---|---|
| `README.md` | Identidad del proyecto, aviso de distribución oficial, compatibilidad Switch 1 / Switch 2, licencia GPL, modelo de compatibilidad comunitaria |
| `docs/user/README.md` | Índice de capacidades: perfil de usuario, ajustes, gráficos, mods, almacenamiento, CLI, Controladores, Audio, Amiibo, multijugador, registro |
| `docs/user/CommandLine.md` | Paridad de flags de arranque: `<ruta>`, `-g`, `-c`, `-d`, `-f`, `-n`, `-s`, `-u`, `-i`, `-x`, `-v`, `-h` |
| `docs/user/Graphics.md` | Modelo HDR (Off/Auto/On, HDR10 PQ BT.2020 y scRGB), AA (FXAA/SMAA), filtros de textura, anisotropía, ReShade, estado dinámico |
| `docs/user/Settings.md` | *Apply recommended settings* con *Save & review*, fastmem / host MMU, cachés persistente y de pipelines,macro HLE, semántica de ajustes globales frente a overrides por juego |
| `docs/user/Mods.md` | Estructura `load/<TITLE_ID>`, `sdmc` como tarjeta SD emulada, activado por juego en *Add-ons*, frameworks ARCropolis / Skyline y rutas `sdmc/ultimate/mods` |
| `NX2_GPU_THREAD_SPLIT.md` | Perfil del hilo GPU, división frontal/trasera en el punto de llamadas a método, anillo SPSC `{engine, method, argument}`, espejo de registros para macros MME y puntos de sincronización |

Además se inspeccionaron los datos locales de Olivia en `C:\Users\Om ar\Desktop\SAVES_LICHII_POKOPIA_STARFOX` (`0400A3A01EE4C000_Pokopia`, `0400E88025B1A000_StarFox`, `.yuzu_save_size`) para confirmar la convención `<TITLE_ID>_<Nombre>` y la coexistencia de perfiles heredados de yuzu/Eden.

## Mapa de rasgos: Lichii → Romaslator

| Subsistema Lichii | Implementación en Romaslator | Archivo |
|---|---|---|
| Frontend Qt (C++) | Frontend nativo `eframe`/`egui` 0.38 sobre `glow` (OpenGL), sin dependencia de Qt ni Vulkan SDK para compilar; distribución estilo Lichii con `egui::MenuBar`, toolbar, barra lateral, cuadrícula de portadas 2:3 y panel de detalles fijo | `src/ui/*`, `src/main.rs` |
| Asistente de primer arranque / perfil de usuario | Asistente de importación de perfiles (`KeepOldData`, `Move`, `Link`, `StartFresh`) con detección de 5 emuladores, adopción automática del perfil Lichii en `%APPDATA%` y recuperación de importación interrumpida | `src/import.rs`, `src/ui/import_view.rs` |
| Paridad de CLI | `CliArgs` con los 11 flags documentados, validación de puerto 1..65535 e índice de usuario | `src/emulation.rs`, `src/main.rs` |
| Biblioteca NSP / XCI / NRO / NCA / **NUP** | `Library::scan_roots` acotado a 20 000 archivos, detección de magic `PFS0`/`HFS0`/`XCI`/`NRO`/`NCA`/`NUP`, `title_id` de 16 hexadecimales o `resolve_lichii_title_id` sobre el perfil Lichii (con fallback `CUSTOM-*`), carátulas `<TITLE_ID>.jpg/png`, favoritos y overrides | `src/library.rs`, `src/ui/library_view.rs` |
| Gráficos: escalado, upscaler, AA, filtros, anisotropía, HDR, cachés | `GraphicsConfig` (22 campos) y vistas *Gráficos avanzados* / *Sistema y controles*; *Aplicar recomendados* restaura el perfil sin tocar región ni idioma | `src/config.rs`, `src/ui/advanced_graphics.rs` |
| *GPU thread split* / *NX2 boost* / *fastmem* | Flags persistentes en `GraphicsConfig` y `CoreSettings::write_descriptor`, listos para el núcleo externo; documentados en `TODO.md` con el diseño de `NX2_GPU_THREAD_SPLIT.md` | `src/config.rs`, `src/emulation.rs`, `TODO.md` |
| Mods por juego + `sdmc` + frameworks | `ModStore` con catálogo JSON, ZIP atómico con SHA256, activado global/por `title_id`, y `effective_paths` que incluye `mods_dir` y `load/<TITLE_ID>`; `sd_card_dir` en `PathConfig` para ARCropolis/Skyline | `src/mod_store.rs`, `assets/mod_catalog.json`, `src/config.rs` |
| Informes de compatibilidad | `CompatibilityStatus` (7 estados) + `CompatibilityReport` con telemetría real del motor (FPS EMA, p95, saltos, GPU anfitriona) y editor revisable | `src/emulation.rs`, `src/ui/logs_view.rs` |
| Ranuras de estado / savestates | Ranuras 1–8 con `SaveSlot` JSON (tiempo de juego + `learned_skip`); savestates binarios CPU/GPU en `TODO.md` | `src/emulation.rs`, `src/ui/system_view.rs` |
| Logs con filtro | `LogLine` (2000 líneas máx.) y visor con `-x <filtro>` | `src/emulation.rs`, `src/ui/logs_view.rs` |
| Firmware / claves | `inspect_firmware` comprueba `prod.keys`, `title.keys`, `console.keys` (también `~/.switch`) y archivos de firmware | `src/emulation.rs`, `src/ui/system_view.rs` |
| Modo portátil `user/` | Detección de `portable_user` en `detect_profiles` y opción de migración `StartFresh` | `src/import.rs` |

## Decisiones de adaptación

1. **Rust + egui en lugar de C++ + Qt.** Elimina el ciclo de metadatos moc/uic y el enlace a Vulkan SDK, manteniendo un binario único y compilable con `cargo build --release`. El backend `glow` cubre la interfaz; la ejecución Switch 1/2 y el renderer Vulkan corren en el núcleo nativo `eden-cli.exe` gobernado por `core_bridge.rs`.
2. **Pino mate como identidad y rendimiento.** Seis presets boscosos (*Pino Mate* predeterminado, *Bosque Profundo*, *Musgo y Roble*, *Claro del Bosque*, *Noche de Pinares*, *Helecho*) y 11 slots RGB editables en *Colores y fondos*. El fondo por defecto `WallpaperKind::Pine` pinta `PINE_RGB = [25, 56, 38]` desde una textura uniforme 8×8 cacheada en `LayerId::background()` a pantalla completa: sin animación, sin repaints periódicos y sin zonas sin pintar. El bosque procedimental queda como modo opcional a 560×360 y 4 Hz. El color de acento del menú de selección es independiente del fondo para no perder contraste con wallpapers claros.
3. **Icono adaptado.** Se partió de la imagen pública indicada en el expediente (`assets/icon_source.jpg`, 350×350), se recortó al cuadrado y se enmarcó con borde verde bosque redondeado, generando `assets/romaslator.ico` (16/32/64/256/512) y los PNG sueltos; `assets/romaslator_256.png` se embebe en el ejecutable con `include_bytes!`.
4. **Persistencia atómica y fail-closed.** `AppConfig::save` escribe `.json.tmp` y renombra; un JSON corrupto se respalda a `.json.bak` antes de restaurar defaults. Los mods se extraen en `.tmp_*` y solo se publican si toda la extracción y la verificación SHA256 pasan.
5. **Frontera de proceso para el núcleo.** `CoreSettings` (40 campos) serializa el descriptor `cache/launch_<TITLE_ID>.json` y alimenta `core_bridge::write_core_config`, que fusiona el perfil completo de Lichii (`sdl2-config.ini` + claves efectivas de `qt-config.ini`) con los ajustes globales de Romaslator y los overrides de `config\custom\<TITLE_ID>.ini`, forzando `clave\default=false` en cada clave modificada. El núcleo real (`eden-cli.exe`) arranca con `-c <ini> -g <juego>` y hereda `-f`, `-u` y `-d` de la CLI; comparte NAND, `load`, `dump` y `tas` con el perfil de Lichii. Los banners cacheados en `%APPDATA%\lichii\artwork\banner` se muestran en el panel de detalles.
6. **Sin tablas por juego para el frame-skip.** Lichii afina rendimiento juego a juego mediante overrides y workarounds; Romaslator añade un motor universal que mide tiempos reales de entrega y se adapta por telemetría, con aprendizaje opcional por `title_id` como *warm start* y no como lista blanca.

## Extras propios de Romaslator

### Frame-skip genérico global (Gráficos avanzados)

`src/frameskip.rs` implementa el algoritmo central, expuesto en `src/ui/advanced_graphics.rs`:

- Ventana deslizante de 16–512 tiempos de entrega, **EMA** (`alpha = 2/(N+1)`) y **p95** recalculado cada 8 frames.
- Presupuesto `1000 / target_fps` ampliado un 15 % cuando `input_active` (*input-latency guard*), con **histeresis en ms** y rachas `consecutive_slow` / `consecutive_fast` para evitar oscilación.
- **Spike boost** cuando `p95 > 1.45 × presupuesto`; modos `Off`, `Manual`, `Auto`, `AutoAggressive` y `Eco`.
- **Compensación de delta-time**: `accumulated_ms += dt` mientras se saltan frames y se entrega completo al frame presentado, de modo que la simulación no se ralentiza.
- `effective_max_skip() = min(max_skip, target_fps / min_fps_floor - 1, 12)` con suelo de 10 FPS; límite duro de 12 saltos.
- `LearnedProfile` por `title_id` (tope 512) con EMA incremental reutilizado como *warm start* al relanzar un título.
- Seis pruebas unitarias cubren juegos rápidos, sobrecarga con respeto al suelo, recuperación con histeresis, conservación del tiempo total, modo manual acotado y aprendizaje.

### Fondos de pantalla configurables

`src/wallpaper.rs` y `src/html_wallpaper.rs` añaden cuatro modos más allá del tema plano:

- **Pino mate uniforme** (`render_pine`, `PINE_RGB = [25, 56, 38]`), activo por defecto: textura 8×8 sin animación ni coste por frame.
- **Bosque nativo procedimental** (`render_forest`), opcional: cielo, bruma, disco solar, capas de árboles, hierba y motas a 4 Hz sobre textura 560×360.
- **Imagen** PNG/JPEG/WebP/BMP, **GIF animado** hasta 120 fotogramas con retardos por frame, y **HTML/CSS/SVG local** (`assets/wallpaper_forest.html`).
- El rasterizador HTML interpreta variables `--*`, `background-color`, `linear-gradient`, `radial-gradient`, `url()`, `<img src>` y `<rect>`/`<circle>`/`<ellipse>` con rellenos sólidos; ignora URLs externas y limita la textura a 2048×2048.
- Ajustes completos: opacidad, desenfoque de caja, brillo, zoom, offset X/Y, tinte + intensidad, paralaje con el puntero, velocidad de animación y *Cover / Contain / Stretch / Tile*. Caché invalidada por `mtime`.

### Mod Store con catálogo y verificación

Sobre la carpeta de mods tradicional se añade `src/mod_store.rs`: catálogo `assets/mod_catalog.json` (6 entradas iniciales, 7 categorías), búsqueda y filtrado, instalación ZIP con SHA256 opcional, límites de 512 MB comprimidos / 2 GB descomprimidos / 4096 entradas, saneamiento contra *path traversal*, activado global o por `title_id`, y desinstalación. Es compatible con la jerarquía `load/<TITLE_ID>` y deja `sd_card_dir` libre para frameworks como ARCropolis/Skyline.

### Switch 1 / Switch 2 y procesamiento por título

`ConsoleMode` alterna entre *Nintendo Switch* y *Nintendo Switch 2* en `CoreSettings`, junto a `nx2_boost` y `gpu_thread_split`. `PerGameSettings` permite override de resolución, salto de frames, addons, estado de compatibilidad y notas; `Library::scan_addons` detecta subcarpetas de addons junto a cada juego. `GraphicsConfig` preserva los conceptos de Lichii: `fast_memcpy` (host MMU), cachés de pipelines y shaders, compilación asíncrona, `disable_surface_cache`, HDR, dithering, upscaler, frame generation, VSync, límite FPS y modo dock.

## Pendiente de ingeniería inversa binaria

El análisis hasta aquí se apoya en la documentación oficial del proyecto y en la superficie observable de perfiles y formatos de datos. Queda para el núcleo nativo (ver `TODO.md`):

- Volcado y comparación de la tabla de servicios HLE Horizon frente a firmware real.
- Decodificación de NCA/NPDM y verificación de firmas con `prod.keys` del usuario.
- Instrumentación de GPFIFO/DmaPusher y del anillo SPSC del *GPU thread split* (`EDEN_NX2_SPLIT=0/1/2` como conmutador A/B).
- Trazado de la cadena HDR (HDR10 PQ BT.2020 / scRGB, metadatos de pico y *reference white*) sobre Vulkan.
