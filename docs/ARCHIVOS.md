# Inventario de archivos y secciones

**Versión documentada:** 1.0.5 · **Código fuente:** 36 archivos `.rs`, 16 995 líneas, 56 pruebas unitarias

Este inventario enumera la totalidad de archivos del repositorio, su función, sus secciones principales y su dimensión en líneas en el caso de los módulos Rust. La correspondencia entre tipos y funciones públicas se detalla en [`FUNCIONES.md`](FUNCIONES.md).

---

## 1. Raíz del repositorio

| Archivo | Contenido |
|---|---|
| `Cargo.toml` | `[package]` (`romaslator` **1.0.5**, edition 2021, `GPL-3.0-only`, `build = "build.rs"`) y `[dependencies]`: `eframe 0.38.1` (sin *default-features*, con `glow`, `default_fonts`, `clipboard`), `egui 0.38.1`, `image 0.25.8`, `gif 0.13.1`, `serde 1.0.219`, `serde_json 1.0.140`, `rfd 0.15.4`, `walkdir 2.5.0`, `dirs 6.0.0`, `zip 2.4.2`, `sha2 0.10.9`, `hex 0.4.3`, `tracing 0.1.41`, `tracing-subscriber 0.3.19`, `chrono 0.4.41`; `[build-dependencies]`: `winresource 0.1` |
| `Cargo.lock` | Grafo completo de dependencias con versiones resueltas |
| `README.md` | Registro técnico principal: justificación y madurez, estado del build, galería, recorrido, arquitectura funcional, estructura y documentación |
| `TODO.md` | Trabajo abierto ordenado por dependencia técnica |
| `LICENSE` | Identificador SPDX `GPL-3.0-only` y referencia al texto de la licencia |
| `.gitignore` | Exclusiones de `/target/`, datos de usuario, respaldos de configuración, IDEs y artefactos del sistema |
| `build.rs` | Generación de recursos Win32 del ejecutable mediante `winresource` |

---

## 2. Recursos (`assets/`)

| Archivo | Contenido |
|---|---|
| `mod_catalog.json` | Catálogo inicial del Mod Store (esquema 1, 6 entradas: `forest-fsr-boost`, `global-adaptive-fs`, `mx-deluxe-60`, `pokopia-hdr-tone`, `starfox-widescreen`, `arcropolis-framework`) |
| `wallpaper_forest.html`, `wallpaper_matte.html`, `wallpaper_moss.html`, `wallpaper_night.html` | Fondos HTML/CSS/SVG locales de ejemplo, interpretados por `src/html_wallpaper.rs` |
| `icon_source.jpg` | Imagen base de 350×350 adaptada para el icono del proyecto |
| `romaslator.ico` | Icono multi-resolución (16/32/64/256/512) |
| `romaslator_16.png`, `_32.png`, `_64.png`, `_256.png`, `_512.png` | Iconos PNG sueltos; `_256.png` se embebe en `src/main.rs` mediante `include_bytes!` |

---

## 3. Documentación (`docs/`)

| Archivo | Contenido |
|---|---|
| `ARQUITECTURA.md` | Modelo de proceso, capas, arranque, flujos por frame y de dibujo, ciclo de sesión, motor de frame-skip, persistencia, límites y contratos externos |
| `ARCHIVOS.md` | Este inventario |
| `FUNCIONES.md` | Catálogo de constantes, structs, enums y funciones públicas por módulo con su contrato |
| `INGENIERIA_INVERSA.md` | Análisis del comportamiento de referencia, mapa de rasgos, decisiones de adaptación y extras propios |
| `ASISTENCIA_IA.md` | Declaración de asistencia de Big Pickle, enumeración de intervenciones y registro de la planificación, revisión, optimización y bug testing de Roma |
| `screenshots/` | Diez capturas PNG validadas: `01_biblioteca`, `03_amiibo`, `04_graficos_avanzados`, `05_colores_y_fondos`, `06_mod_store`, `07_sistema_y_controles`, `08_importar_perfil`, `09_registros_y_sesion`, `10_benchmark`, `11_starfox_en_ejecucion` |

---

## 4. Núcleo de dominio (`src/`)

| Archivo | Líneas | Secciones y responsabilidades |
|---|---:|---|
| `src/main.rs` | 138 | `ICON_PNG` embebido, `attach_console()` solo para `-v`/`-h`, `main()` (CLI, `tracing`, `IconData`, `NativeOptions`, `run_native`, arranque directo de juego, `windows_subsystem = "windows"`) |
| `src/lib.rs` | 23 | Declaración de los 19 módulos públicos: `amiibo`, `artwork`, `audio`, `banner`, `benchmark`, `config`, `core_bridge`, `emulation`, `frameskip`, `html_wallpaper`, `icons`, `import`, `keys`, `library`, `mod_store`, `options`, `theme`, `updater`, `wallpaper`, más `ui` |
| `src/config.rs` | 740 | `PathConfig`, `CONFIG_OVERRIDE`/`set_config_override`, detección de puntos de reparse, `config_dir`, `data_dir`, `Upscaler`, `ConsoleMode`, `GraphicsConfig`, `SystemConfig` (7 claves propias de audio y `migrate_audio`), `BannerConfig`, `ArtworkConfig`, `UiCustomization`, `ModStoreConfig`, `AppConfig`, `sync_core_options`, `load`/`save`/`ensure_directories`, `sanitize_paths` |
| `src/core_bridge.rs` | 1743 | `LAST_CORE_FPS`, `Hotkey`, `core_data_root`, `core_keys_dir`, `find_core`, `base_config_lines`, `sanitize_legacy_paths`, `set_ini_value`, `apply_audio_settings`, `apply_frameskip_settings`, `apply_brand_settings`, `write_core_config`, `parse_caption_fps`, `retitle_core_window`, FFI Win32, `work_area_px`, `embed_core_window`, `BootWatcher`, `F11Watcher`, `launch_core` (`EDEN_APPDATA_ROAMING`, `CREATE_NO_WINDOW`), `watch_logged_title_id`, `parse_logged_title` |
| `src/emulation.rs` | 771 | `SessionState`, `FirmwareStatus`/`inspect_firmware`, `CoreSettings` (`from_config`, `write_descriptor`), `LogLine`, `CompatibilityStatus`, `CompatibilityReport`, `host_gpu_name`, `EmulationSession` (`start`, `poll_core`, `tick`, `pause`, `resume`, `stop`, `save_state`, `load_state`, `compatibility_report`), `SaveSlot`, `legacy_save_dir`, `SettingsBridge`, `CliArgs` |
| `src/options.rs` | 623 | 39 constantes de enumeraciones canónicas, `OptionKind`, `OptionSpec`, `OptionGroup`, `catalog()` (14 secciones, 289 especificaciones), `player_options(0..9)` (9 por jugador), `opt_key`, `read_effective`, `apply_options`, `display_value`, `normalise_enum` |
| `src/keys.rs` | 194 | `KEY_FILES` (`prod.keys`, `title.keys`), `owned_keys_dir`, `key_status`, `ensure_key_dirs`, `discover_key_dirs`, `import_keys_from`, `sync_keys_to_core`, `encrypted_container_needs_keys`, `launch_diagnostic` |
| `src/updater.rs` | 220 | `RELEASES_LATEST`, `MAX_API_BYTES`, `MAX_ASSET_BYTES`, `UpdateInfo`, `UpdateCheck`, `UpdateEvent`, `version_is_newer`, `check_latest`, `apply_update` (helper temporal con `CREATE_NO_WINDOW`) |
| `src/artwork.rs` | 1181 | Constantes de origen (nlib, Steam, SteamGridDB), `MAX_JSON_BYTES`, `MAX_IMAGE_BYTES`, `CACHE_TTL_SECS` (7 días), `ArtworkCategory` (5), `ArtworkItem`, `ArtworkRequest` (5 variantes), `ArtworkReply`, `ArtworkWorker`, `http_get` WinHTTP con `HTTP_QUERY_FLAG_NUMBER`, `auto_by_id`, `nlib_items`, caché, reescalado e importación local |
| `src/banner.rs` | 385 | `BannerEngine` (`new`, `select_path`, `invalidate`, `rescan`, `paint` con crossfade), `banner_for_game`, filtro de arte ancho (`w/h >= 1.35`) |
| `src/library.rs` | 467 | `MAX_SCAN_FILES = 20_000`, `GameFormat` (NSP/XCI/NRO/NCA/Nup/Other), `PerGameSettings`, `GameEntry`, `resolve_title_id_from_saves`, `cover_is_valid`, `find_cover_for_title`, `is_wide_art_path`, `Library` (`scan_roots`, `add_file`, `scan_addons`, `save`) |
| `src/import.rs` | 556 | `ImportMode` (4), `EmulatorProfile`, `DetectedProfile`, `migrate_legacy_data_once`, `detect_profiles`, `ImportRecord`, `ImportState`, `execute_import`, `copy_tree`, `link_directory` |
| `src/mod_store.rs` | 468 | `BUNDLED_CATALOG`, límites ZIP (512 MiB / 2 GiB / 4 096 entradas), `ModCategory` (7), `CatalogEntry`, `ModCatalog`, `InstalledMod`, `ModStoreState`, `ModStore` (`install_zip`, `uninstall`, `effective_paths`), `safe_relative`, `file_sha256` |
| `src/amiibo.rs` | 339 | `NTAG215_SIZE = 540`, `CC_OFFSET`, `CC_BYTES`, `AMIIBO_ID_OFFSET`, `AmiiboId`, `TagInfo`, `AmiiboState`, `AmiiboError`, `validate`, `normalise`, `blank_tag`, `import_file`, `describe`, `list_tags`, `format_tag`, `restore_latest`, `list_backups`, `mount`, `unmount`, `mounted_tag` |
| `src/frameskip.rs` | 449 | `FrameSkipMode` (5), `FrameSkipConfig` (15 campos, `effective_max_skip`), `FrameDecision`, `LearnedProfile`, `AdaptiveFrameSkip` (`MAX_LEARNED = 512`, `on_frame`, `percentile`, `record_learning`) |
| `src/audio.rs` | 329 | FFI `ole32` (`Guid`, `PropKey`, `PropVariant`), `set_process_volume`, `output_devices`; variantes no Windows con retorno neutral |
| `src/theme.rs` | 636 | `Rgb`, `Palette` (11 slots, `presets()` con 6 paletas, `from_image`, `lerp`, `join`, `apply`), `WallpaperPreset`, `WallpaperChoice` (`builtins`, `load_user`, `all`), `pokemon_presets`, `pokemon_asset_path`, `rgb_field` |
| `src/wallpaper.rs` | 692 | `PINE_RGB = [25, 56, 38]`, `MAX_W/H`, `FOREST_MAX_W/H`, `MAX_GIF_FRAMES = 120`, `WallpaperKind`, `WallpaperFit`, `WallpaperAdjust`, `WallpaperConfig`, `render_pine`, `WallpaperEngine` (`paint`, `paint_banner_window`, `select_banner`, `invalidate`), `render_forest`, filtros y ajustes |
| `src/html_wallpaper.rs` | 537 | `MAX_DIM = 2048`, `render_html_wallpaper`, `Stop`, `Layer`, `SvgShape`, `SvgKind`; variables `--*`, gradientes, `url()`, `<img>` y formas SVG |
| `src/icons.rs` | 615 | `Icon` (54 variantes vectoriales 16×16, todas implementadas en `paint`), `icon`, `icon_button`, `pill_button`, `icon_only_button`, `card_frame`, `card_header`, `option_row`, `button`, `small_button`, `checkbox`, `selectable_label`, `selectable_value`, `menu_button` |
| `src/benchmark.rs` | 318 | `BenchmarkSample`, `BenchmarkRun`, `BenchmarkComparison` (`summary`, `to_csv`), `run_comparison` |

---

## 5. Capa de interfaz (`src/ui/`)

| Archivo | Líneas | Secciones y responsabilidades |
|---|---:|---|
| `src/ui/mod.rs` | 993 | Declaración de 14 subvistas, `AppTab`, `OPTION_TABS`, `LibraryFilter`, `LibraryView`, `RomaslatorApp` (`new`, `push_log`, `apply_live_audio`, `apply_live_frameskip`, `toggle_audio_mute`, `adjust_audio`, `save_now`, `apply_theme`, `filtered_games`, `refresh_selected_banner`, `launch_selected`, `stop_session`, `go_back`, `draw_options_nav`), `impl eframe::App` |
| `src/ui/menu_bar.rs` | 483 | `draw_menu_bar` (5 menús y toolbar), `draw_sidebar`, `draw_status_bar`, `add_games_dialog`, `rescan_library`, `restore_pine_theme` |
| `src/ui/game_bar.rs` | 308 | `menu_viewport_size` (DPI-aware), `sync_bar_viewport`, `sync_menu_viewport`, `toggle_game_fullscreen`, `return_to_menu`, `draw_game_bar` (F11, Ctrl+F11, Esc, *Volver al menú*, audio, frame-skip y FPS) |
| `src/ui/game_artwork_view.rs` | 696 | `OnlineSource`, `ArtworkTarget`, `ArtworkDialogState` (`open_for`, `close`, `open_game_artwork`, `poll_artwork_worker`, `draw_game_artwork_modal`): búsqueda automática por ID, categorías, reescalado y fijación de arte |
| `src/ui/library_view.rs` | 459 | `draw_library`, cuadrícula 2:3 y lista, menú contextual, panel de detalles, caché de texturas y `open_in_explorer` |
| `src/ui/options_view.rs` | 305 | `draw_options`: navegación por las 14 secciones, buscador, widgets tipados y Jugadores 0–9 |
| `src/ui/appearance_view.rs` | 489 | `draw_appearance`: editor de 11 slots RGB, 6 paletas, parametros del fondo y banners |
| `src/ui/advanced_graphics.rs` | 236 | `draw_advanced_graphics`: frame-skip, escalado, upscaler, frame generation, VSync, HDR, Fastmem, *GPU thread split* y *NX2 boost* |
| `src/ui/system_view.rs` | 258 | `draw_system`: consola, región, idioma, controles, audio, rutas, firmware, claves y ranuras 1–8 |
| `src/ui/mod_store_view.rs` | 258 | `draw_mod_store`: carga de catálogo, filtros, instalación, activado por título y desinstalación |
| `src/ui/import_view.rs` | 256 | `draw_import` y `draw_import_wizard`: perfiles detectados, modos y recuperación de importación interrumpida |
| `src/ui/logs_view.rs` | 217 | `draw_logs` (telemetría y log filtrable) y `draw_report_editor` (informe de compatibilidad) |
| `src/ui/amiibo_view.rs` | 216 | `draw_amiibo`: bóveda, ID aleatorio, montaje, formateo con copia y restauración |
| `src/ui/system_dialogs.rs` | 213 | `start_update_check`, `start_update_install`, `poll_update_events`, `draw_keys_dialog`, `draw_updater_dialog` |
| `src/ui/benchmark_view.rs` | 184 | `BenchmarkJob`, `draw_benchmark`, `poll_benchmark`: perfilado y exportación JSON/CSV |

---

## 6. Suma de verificación

| Magnitud | Valor |
|---|---|
| Archivos `.rs` | 36 (20 en `src/`, 16 en `src/ui/`) |
| Líneas de código Rust | 16 703 |
| Módulos públicos en `lib.rs` | 19 + `ui` |
| Iconos vectoriales | 54 |
| Secciones del catálogo de opciones | 14 (289 globales + 9 × 10 jugadores) |
| Pruebas unitarias `#[test]` | 56 |
| Capturas en `docs/screenshots/` | 10 |
