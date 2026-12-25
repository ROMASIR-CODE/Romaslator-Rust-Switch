# Inventario de archivos y secciones

Cada archivo del repositorio, su cometido y las secciones que lo componen.

## Raíz

| Archivo | Secciones / contenido |
|---|---|
| `Cargo.toml` | `[package]` (`romaslator` 1.0.0, edition 2021, GPL-3.0-only) y `[dependencies]` (`eframe 0.38.1` sin default-features con `glow`, `default_fonts`, `clipboard`; `egui 0.38.1`; `image 0.25.8`; `gif 0.13.1`; `serde`, `serde_json`, `rfd`, `walkdir`, `dirs`, `zip`, `sha2`, `hex`, `tracing`, `tracing-subscriber`, `chrono`) |
| `Cargo.lock` | Versiones exactas resueltas del grafo de dependencias |
| `README.md` | Presentación, estado del build, inicio rápido, features, árbol, docs, rutas de datos, licencia |
| `TODO.md` | Tareas abiertas: núcleo JIT, renderer Vulkan, GPU thread split, HLE, controles, catálogo remoto, redes, empaquetado |
| `LICENSE` | SPDX `GPL-3.0-only` y enlace al texto completo |
| `.gitignore` | `/target/`, datos de usuario, respaldos de config, IDEs y artefactos de SO |

## `assets/`

| Archivo | Contenido |
|---|---|
| `mod_catalog.json` | Esquema 1, fecha `2026-12-24`, 6 entradas: `forest-fsr-boost`, `global-adaptive-fs`, `mx-deluxe-60`, `pokopia-hdr-tone`, `starfox-widescreen`, `arcropolis-framework` |
| `wallpaper_forest.html` | Fondo HTML de ejemplo con `:root`, `background-color`, `radial-gradient`, `linear-gradient` y `<svg>` con `<rect>`, `<circle>`, `<ellipse>` |
| `icon_source.jpg` | JPEG 350×350 base del icono adaptado |
| `romaslator.ico` | ICO multi-resolución con borde verde bosque redondeado |
| `romaslator_16.png`, `_32.png`, `_64.png`, `_256.png`, `_512.png` | Iconos PNG sueltos; `_256.png` está embebido en `src/main.rs` |

## `src/` — núcleo

| Archivo | Líneas | Secciones |
|---|---:|---|
| `src/main.rs` | 86 | `ICON_PNG` embebido, `main()` (CLI, tracing, `IconData`, `NativeOptions`, `run_native`, arranque directo de juego) |
| `src/lib.rs` | 17 | Declaración de `amiibo`, `config`, `core_bridge`, `emulation`, `frameskip`, `html_wallpaper`, `icons`, `import`, `library`, `mod_store`, `options`, `theme`, `ui`, `wallpaper` |
| `src/core_bridge.rs` | 492 | `find_core`, `ruta del perfil heredado`, `read_ini_lines`, `base_config_lines` (fusión `sdl2-config.ini` + `qt-config.ini`), `set_ini_value`, `find_ini_value`, `apply_title_overrides`, `map_language`, `map_region`, `backend_id`, `aa_id`, `forward_slashes`, `write_core_config` (catálogo de opciones, Amiibo y `fullscreen=true`/`fullscreen_mode=1` forzados), `retitle_core_window` (Elimina marcas del título de la ventana del juego), `launch_core` (`-f`), 3 tests |
| `src/config.rs` | 374 | `PathConfig`, `CONFIG_OVERRIDE`/`set_config_override`, `config_dir`, `data_dir`, `Upscaler`, `ConsoleMode`, `GraphicsConfig` (22 campos), `SystemConfig` (14), `ThemeConfig`, `ModStoreConfig`, `AmiiboConfig`, `AppConfig` (`launch_fullscreen`, `hide_window_on_launch`, `core_options`) + `sync_core_options`, `config_file`/`load`/`save`/`ensure_directories` |
| `src/options.rs` | 623 | Catálogo de 14 secciones INI (`UI` con `applies_to_core=false`), `OptionKind` (Bool/Enum/Int/Float/Text), `OptionSpec`, `OPTION_GROUPS`, `player_options(0..9)`, `opt_key`, `read_effective`, `apply_options`, `display_value`, `normalise_enum`, 3 tests |
| `src/amiibo.rs` | 339 | `NTAG215_BYTES=540`, `AmiiboError`, `AmiiboId`, `TagInfo`, `blank_tag`, `import_file`, `parse_tag`, `describe`, `list_tags`, `format_tag` (con copia), `restore_latest`, `list_backups`, `mount`, `unmount`, `mounted_tag`, `ensure_dirs`, 4 tests |
| `src/icons.rs` | 518 | `Icon` (53 símbolos vectoriales 16×16), `Icon::paint`, `icon`, `icon_button`, `pill_button`, `icon_only_button`, `card_frame`, `card_header`, `option_row`, `tint`, `rect_outline`, 1 test |
| `src/theme.rs` | 216 | `Rgb`, `Palette` (11 slots), `presets()` (6 paletas: *Pino Mate*, *Bosque Profundo*, *Musgo y Roble*, *Claro del Bosque*, *Noche de Pinares*, *Helecho*), `default_pine`, `default_forest`, `join`, `apply`, `rgb_field` |
| `src/wallpaper.rs` | 630 | Constantes `PINE_RGB=[25,56,38]`, `MAX_W=1600`, `MAX_H=1000`, `FOREST_MAX_W=560`, `FOREST_MAX_H=360`, `MAX_GIF_FRAMES=120`; `WallpaperKind` (`Pine` por defecto), `WallpaperFit`, `WallpaperAdjust` (12 campos), `WallpaperConfig`, `render_pine`, `WallpaperEngine` (caché, GIF, reloj de bosque, mtime), `paint` (`LayerId::background()`), `load_source`, `load_gif`, `fit_dimensions`, `to_color_image`, `adjust_image`, `adjust_image_in_place`, `tile_image`, `box_blur`, `render_forest`, `mix_rgb`, `scale_rgb` |
| `src/html_wallpaper.rs` | 537 | `MAX_DIM=2048`, `Stop`, `Layer`, `SvgShape`, `SvgKind`, `render_html_wallpaper`, `x_norm`, `y_norm`, `alpha_over`, `sample_stops`, `collect_css`, `parse_css_vars`, `find_decl`, `resolve_var`, `parse_color`, `split_top_level`, `parse_background_value`, `parse_stops`, `parse_img_srcs`, `resolve_local`, `parse_svg_shapes`, `attribute`, `paint_svg_shape` |
| `src/frameskip.rs` | 449 | `FrameSkipMode` (5 modos), `FrameSkipConfig` (15 campos), `FrameDecision`, `LearnedProfile`, `AdaptiveFrameSkip`, `MAX_LEARNED=512`, `on_frame`, `percentile`, `record_learning`, 6 tests unitarios |
| `src/library.rs` | 401 | `MAX_SCAN_FILES=20_000`, `GameFormat` (NSP/XCI/NRO/NCA/Nup/Other), `PerGameSettings`, `GameEntry`, `Library`, `from_path`, `scan_roots`, `add_file`, `scan_addons`, resolución de `title_id` desde guardados, `normalize_name`, helpers de cabecera (`NUP`) y carátula |
| `src/mod_store.rs` | 453 | `BUNDLED_CATALOG`, `MAX_ARCHIVE_BYTES=512 MiB`, `MAX_ENTRIES=4096`, `MAX_UNCOMPRESSED=2 GiB`; `ModCategory` (7), `CatalogEntry`, `ModCatalog`, `InstalledMod`, `ModStoreState`, `ModStore`; `install_zip`, `uninstall`, `effective_paths`, `safe_relative`, `sanitize_filename`, `slugify`, `file_sha256`, 5 tests |
| `src/import.rs` | 627 | `ImportMode` (4), `EmulatorProfile` (5 perfiles compatibles detectados sin mostrar marcas), `DetectedProfile`, `ImportRecord`, `ImportState`, `detect_profiles`, `auto_adopt`, `execute_import`, `copy_tree`, `link_directory` (Windows/Unix), 3 tests |
| `src/emulation.rs` | 731 | `SessionState` (6), `FirmwareStatus` + `inspect_firmware`, `CoreSettings` (44 campos, incl. `core_options`, `amiibo_mount`, `launch_fullscreen`, `hide_window_on_launch`) + `from_config`/`write_descriptor`, `LogLine`, `CompatibilityStatus` (7), `CompatibilityReport`, `host_gpu_name`, `EmulationSession` + `core_running`/`poll_core`/`stop`, `legacy_save_dir`, `SaveSlot`, `SettingsBridge`, `CliArgs`, 2 tests |

## `src/ui/` — vistas

| Archivo | Líneas | Secciones |
|---|---:|---|
| `src/ui/mod.rs` | 521 | Declaración de 10 subvistas, `AppTab` (9), `OPTION_TABS` (8), `LibraryFilter`, `LibraryView`, `RomaslatorApp` (con `ctx`, `options_search`, `options_section`, `options_player`, `amiibo_selected`, `window_hidden_for_game`), `new`, `launch_selected` (pantalla completa y oculta ventana), `sync_game_window`, `stop_session`, `draw_options_nav`, `impl eframe::App` |
| `src/ui/menu_bar.rs` | 443 | `draw_menu_bar` (`egui::MenuBar` con 5 menús, toolbar configurable, FPS y acciones vectoriales), `draw_sidebar` (filtros, raíces, modo consola, opciones, Amiibo, lanzamiento en pantalla completa/ocultar ventana, guardados y autoload), `draw_status_bar`, `add_games_dialog`, `rescan_library`, `restore_pine_theme` |
| `src/ui/options_view.rs` | 287 | `draw_options` (navegación por 14 secciones, buscador, widgets tipados y pestaña Jugadores 0–9), `draw_option_widget`, `options_key` |
| `src/ui/amiibo_view.rs` | 216 | `draw_amiibo` (bóveda, ID aleatorio, montaje/desmontaje, info, formateo con copia, restauración y lista de copias), `options_key` |
| `src/ui/library_view.rs` | 484 | `draw_library` (cuadrícula 2:3 / lista con scroll acotado y panel de detalles fijo), `draw_library_grid`, `draw_library_list`, `game_context_menu`, `draw_game_details`, `cover_texture`, `banner_texture`, `truncate`, `open_in_explorer` |
| `src/ui/advanced_graphics.rs` | 221 | `draw_advanced_graphics`, `apply_recommended_graphics`, `draw_frameskip_section` (todos los controles del frame-skip global y telemetría), `draw_renderer_section`, `draw_enhancements_section` |
| `src/ui/appearance_view.rs` | 190 | `draw_appearance`, `draw_palette_editor_static`, `draw_wallpaper_controls_static` |
| `src/ui/mod_store_view.rs` | 222 | `draw_mod_store` (carga de catálogo, filtros, instalación, activado por título, desinstalación), `open_url` |
| `src/ui/system_view.rs` | 183 | `draw_system` (consola/región/idioma, audio, controles, rutas, raíces, firmware/claves, ranuras 1–8) |
| `src/ui/import_view.rs` | 258 | `draw_import` (perfiles detectados y modo), `draw_import_wizard` (modal con recuperación de importación interrumpida), `clean_brands` (oculta marcas en pantalla) |
| `src/ui/logs_view.rs` | 195 | `draw_logs` (telemetría en vivo y tabla de logs), `draw_report_editor` (informe de compatibilidad editable) |

## `docs/`

| Archivo | Contenido |
|---|---|
| `ARQUITECTURA.md` | Capas, arranque, flujo por frame, flujo de dibujo, algoritmo de frame-skip, persistencia, frontera con núcleo y límites |
| `ARCHIVOS.md` | Este inventario |
| `FUNCIONES.md` | Catálogo completo de structs, enums, constantes y funciones por archivo |
| `INGENIERIA_INVERSA.md` | Arquitectura de referencia analizada, mapeo a Rust, decisiones de diseño y extras |
