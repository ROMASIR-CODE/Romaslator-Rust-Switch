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
| `src/lib.rs` | 14 | Declaración de `config`, `core_bridge`, `emulation`, `frameskip`, `html_wallpaper`, `import`, `library`, `mod_store`, `theme`, `ui`, `wallpaper` |
| `src/core_bridge.rs` | 340 | `find_core`, `lichii_profile_dir`, `read_ini_lines`, `base_config_lines` (fusión `sdl2-config.ini` + `qt-config.ini`), `set_ini_value`, `find_ini_value`, `apply_title_overrides`, `map_language`, `map_region`, `backend_id`, `aa_id`, `forward_slashes`, `write_core_config`, `launch_core`, 3 tests |
| `src/config.rs` | 324 | `PathConfig`, `CONFIG_OVERRIDE`/`set_config_override`, `config_dir`, `data_dir`, `Upscaler`, `ConsoleMode`, `GraphicsConfig` (22 campos), `SystemConfig` (14), `ThemeConfig`, `ModStoreConfig`, `AppConfig` + `config_file`/`load`/`save`/`ensure_directories` |
| `src/theme.rs` | 216 | `Rgb`, `Palette` (11 slots), `presets()` (6 paletas: *Pino Mate*, *Bosque Profundo*, *Musgo y Roble*, *Claro del Bosque*, *Noche de Pinares*, *Helecho*), `default_pine`, `default_forest`, `join`, `apply`, `rgb_field` |
| `src/wallpaper.rs` | 630 | Constantes `PINE_RGB=[25,56,38]`, `MAX_W=1600`, `MAX_H=1000`, `FOREST_MAX_W=560`, `FOREST_MAX_H=360`, `MAX_GIF_FRAMES=120`; `WallpaperKind` (`Pine` por defecto), `WallpaperFit`, `WallpaperAdjust` (12 campos), `WallpaperConfig`, `render_pine`, `WallpaperEngine` (caché, GIF, reloj de bosque, mtime), `paint` (`LayerId::background()`), `load_source`, `load_gif`, `fit_dimensions`, `to_color_image`, `adjust_image`, `adjust_image_in_place`, `tile_image`, `box_blur`, `render_forest`, `mix_rgb`, `scale_rgb` |
| `src/html_wallpaper.rs` | 537 | `MAX_DIM=2048`, `Stop`, `Layer`, `SvgShape`, `SvgKind`, `render_html_wallpaper`, `x_norm`, `y_norm`, `alpha_over`, `sample_stops`, `collect_css`, `parse_css_vars`, `find_decl`, `resolve_var`, `parse_color`, `split_top_level`, `parse_background_value`, `parse_stops`, `parse_img_srcs`, `resolve_local`, `parse_svg_shapes`, `attribute`, `paint_svg_shape` |
| `src/frameskip.rs` | 449 | `FrameSkipMode` (5 modos), `FrameSkipConfig` (15 campos), `FrameDecision`, `LearnedProfile`, `AdaptiveFrameSkip`, `MAX_LEARNED=512`, `on_frame`, `percentile`, `record_learning`, 6 tests unitarios |
| `src/library.rs` | 378 | `MAX_SCAN_FILES=20_000`, `GameFormat` (NSP/XCI/NRO/NCA/Nup/Other), `PerGameSettings`, `GameEntry`, `Library`, `from_path`, `scan_roots`, `add_file`, `scan_addons`, `resolve_lichii_title_id`, `normalize_name`, helpers de cabecera (`NUP`) y carátula |
| `src/mod_store.rs` | 453 | `BUNDLED_CATALOG`, `MAX_ARCHIVE_BYTES=512 MiB`, `MAX_ENTRIES=4096`, `MAX_UNCOMPRESSED=2 GiB`; `ModCategory` (7), `CatalogEntry`, `ModCatalog`, `InstalledMod`, `ModStoreState`, `ModStore`; `install_zip`, `uninstall`, `effective_paths`, `safe_relative`, `sanitize_filename`, `slugify`, `file_sha256`, 5 tests |
| `src/import.rs` | 411 | `ImportMode` (4), `EmulatorProfile` (5: Lichii, Eden, yuzu, Sudachi, Ryujinx), `DetectedProfile`, `ImportRecord`, `ImportState`, `detect_profiles`, `execute_import`, `copy_tree`, `link_directory` (Windows/Unix), 3 tests |
| `src/emulation.rs` | 606 | `SessionState` (6), `FirmwareStatus` + `inspect_firmware`, `CoreSettings` (40 campos) + `from_config`/`write_descriptor`, `LogLine`, `CompatibilityStatus` (7), `CompatibilityReport`, `host_gpu_name`, `EmulationSession`, `SaveSlot`, `SettingsBridge`, `CliArgs`, 2 tests |

## `src/ui/` — vistas

| Archivo | Líneas | Secciones |
|---|---:|---|
| `src/ui/mod.rs` | 379 | Declaración de 8 subvistas, `AppTab` (7), `LibraryFilter`, `LibraryView`, `RomaslatorApp`, `new`, `push_log`, `mark_dirty`, `save_now`, `active_palette`, `apply_theme`, `tint_color`, `rgb_from_color`, `filtered_games`, `launch_selected`, `stop_session`, `header_card`/`header_card_static`, `section_title`/`section_title_static`, `impl eframe::App` (`logic`, `ui` con `ctx.content_rect()`) |
| `src/ui/menu_bar.rs` | 391 | `draw_menu_bar` (`egui::MenuBar` con 5 menús, toolbar configurable, FPS y acciones), `draw_sidebar` (filtros, raíces, modo consola, herramientas, guardados Lichii y autoload), `draw_status_bar`, `add_games_dialog`, `rescan_library`, `restore_pine_theme` |
| `src/ui/library_view.rs` | 421 | `draw_library` (cuadrícula 2:3 / lista con scroll acotado y panel de detalles fijo), `draw_library_grid`, `draw_library_list`, `game_context_menu`, `draw_game_details`, `cover_texture`, `truncate`, `open_in_explorer` |
| `src/ui/advanced_graphics.rs` | 221 | `draw_advanced_graphics`, `apply_recommended_graphics`, `draw_frameskip_section` (todos los controles del frame-skip global y telemetría), `draw_renderer_section`, `draw_enhancements_section` |
| `src/ui/appearance_view.rs` | 190 | `draw_appearance`, `draw_palette_editor_static`, `draw_wallpaper_controls_static` |
| `src/ui/mod_store_view.rs` | 222 | `draw_mod_store` (carga de catálogo, filtros, instalación, activado por título, desinstalación), `open_url` |
| `src/ui/system_view.rs` | 183 | `draw_system` (consola/región/idioma, audio, controles, rutas, raíces, firmware/claves, ranuras 1–8) |
| `src/ui/import_view.rs` | 200 | `draw_import` (perfiles detectados y modo), `draw_import_wizard` (modal con recuperación de importación interrumpida) |
| `src/ui/logs_view.rs` | 195 | `draw_logs` (telemetría en vivo y tabla de logs), `draw_report_editor` (informe de compatibilidad editable) |

## `docs/`

| Archivo | Contenido |
|---|---|
| `ARQUITECTURA.md` | Capas, arranque, flujo por frame, flujo de dibujo, algoritmo de frame-skip, persistencia, frontera con núcleo y límites |
| `ARCHIVOS.md` | Este inventario |
| `FUNCIONES.md` | Catálogo completo de structs, enums, constantes y funciones por archivo |
| `INGENIERIA_INVERSA.md` | Fuentes de Lichii analizadas, mapeo a Rust, decisiones de diseño y extras |
