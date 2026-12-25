# Catálogo de funciones, tipos y constantes

Inventario completo de cada `struct`, `enum`, `const`, `static`, `trait` y función del proyecto, agrupado por archivo. Las firmas son las del código fuente compilado (`cargo test` 39/39).

---

## `src/main.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `ICON_PNG` | `const &[u8]` | PNG 256×256 embebido desde `assets/romaslator_256.png` para `egui::IconData`. |
| `attach_console` | `fn()` (Windows) | Enlaza la consola padre solo para `--version`/`--help`; el arranque normal usa `windows_subsystem = "windows"` y no abre terminal. |
| `main` | `fn main() -> eframe::Result<()>` | Parsea CLI, atiende `-h`/`-v` con `attach_console`, inicializa `tracing_subscriber`, construye `NativeOptions` con `menu_viewport_size()` adaptada al DPI (mínimo 720×480), icono y título, llama `eframe::run_native` y, si hay ruta de juego, lo añade a la biblioteca y lanza `launch_selected`. |

## `src/lib.rs`

Declaraciones públicas: `amiibo`, `artwork`, `banner`, `benchmark`, `config`, `core_bridge`, `emulation`, `frameskip`, `html_wallpaper`, `icons`, `import`, `library`, `mod_store`, `options`, `theme`, `ui`, `wallpaper`.

---

## `src/config.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `CONFIG_OVERRIDE` | `static Mutex<Option<PathBuf>>` | Ruta alternativa fijada por `--config`. |
| `PathConfig` | `struct` | 8 `PathBuf`: `roms_dir`, `firmware_dir`, `keys_dir`, `saves_dir`, `mods_dir`, `cache_dir`, `screenshots_dir`, `sd_card_dir`. Por defecto ROMs en `~/Romaslator Games` y el resto bajo `config_dir()`. |
| `set_config_override` | `pub fn(path: PathBuf)` | Guarda la ruta de `--config` antes de `AppConfig::load`. |
| `config_dir` | `pub fn() -> PathBuf` | Directorio padre del `--config`, o `%APPDATA%\romaslator`. |
| `data_dir` | `pub fn() -> PathBuf` | `%LOCALAPPDATA%\romaslator`. |
| `Upscaler` | `enum { None, DLSS, FSR, Bilinear, Nearest }` | `label(self) -> &'static str` devuelve el nombre en interfaz. |
| `ConsoleMode` | `enum { Switch1, Switch2 }` | `label(self)` → `"Nintendo Switch"` / `"Nintendo Switch 2"`. |
| `GraphicsConfig` | `struct` | 22 campos: `resolution_scale`, `upscaler`, `frame_generation`, `vsync`, `fps_limit`, `async_shader_compilation`, `pipeline_cache`, `shader_cache`, `texture_filter`, `anisotropic_filtering`, `anti_aliasing`, `gpu_thread_split`, `nx2_boost`, `cpu_thread_count`, `fast_memcpy`, `disable_surface_cache`, `renderer_backend`, `hdr`, `dithering`, `docked_mode`, `show_performance_overlay`, `frameskip: FrameSkipConfig`. Default: FSR, 1.0×, 60 FPS, GPU split y NX2 boost activos, `FrameSkipConfig::default()`. |
| `SystemConfig` | `struct` | 20 campos: los 14 originales más `audio_device`, `audio_muted`, `mute_when_in_background`, `system_sound_index`, `audio_configured`. Única fuente de verdad de las 7 claves propias de audio (`audio_engine_id`, `audio_engine_label`, `effective_audio_muted`, `owns_core_key`, `apply_owned_option`, `owned_option_value`). Default: Switch 2, Europe, Español, motor `Auto` (Cubeb/WASAPI), dispositivo `auto`, volumen `1.0`, sin silencio, tonos del sistema `1`. `migrate_audio` adapta perfiles antiguos con motor nulo o volumen 0. |
| `ThemeConfig` | `struct` | `preset` (*Pino Mate* por defecto), `palette: Palette`, `wallpaper: WallpaperConfig`, `card_radius`, `show_header_glow`, `dim_inactive_cards`. |
| `ModStoreConfig` | `struct` | `catalog_url`, `auto_check_updates`, `installed`, `enabled`. |
| `BannerConfig` | `struct` | `enabled`, `interval_seconds`, `crossfade_seconds`, `banner_height`, `inset`, `blur`, `dim`, `show_in_library`, `show_in_any_wallpaper` y ajustes de color. |
| `ArtworkConfig` | `struct` | Claves y proxy opcionales para búsqueda en línea, `show_library_banner`, `banner_height` y `allow_online_lookup`. |
| `UiCustomization` | `struct` | `banners: BannerConfig` y `artwork: ArtworkConfig`. |
| `AmiiboState` | `struct` | Estado persistente de la bóveda Amiibo. |
| `AppConfig` | `struct` | Raíz: `paths`, `graphics`, `system`, `theme`, `mod_store`, `library_roots`, `favorite_titles`, `accent_override: Option<Rgb>`, `log_level`, `core_executable`, `launch_fullscreen`, `hide_window_on_launch`, `core_options`, `amiibo`, `customization`. |
| `AppConfig::config_file` | `pub fn() -> PathBuf` | `--config` o `config_dir()/romaslator.json`. |
| `AppConfig::load` | `pub fn() -> Self` | Si el JSON está corrupto, copia a `.json.bak` y devuelve `default()`. |
| `AppConfig::save` | `pub fn(&self) -> Result<(), String>` | Escritura atómica a `.json.tmp` + `rename`. |
| `AppConfig::ensure_directories` | `pub fn(&self)` | Crea las 8 rutas de `PathConfig` y `config_dir()`. |

---

## `src/theme.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `Rgb` | `struct Rgb(pub u8, pub u8, pub u8)` | `color(self) -> egui::Color32`; `alpha(self, a: u8) -> egui::Color32` premultiplicado. |
| `Palette` | `struct` | 11 slots editables: `name`, `window_bg`, `panel_bg`, `card_bg`, `menu_accent`, `button_bg`, `selected_bg`, `text`, `muted_text`, `border`, `glow`. |
| `Palette::presets` | `pub fn() -> Vec<Palette>` | 6 paletas boscosas: *Pino Mate* (predeterminada), *Bosque Profundo*, *Musgo y Roble*, *Claro del Bosque*, *Noche de Pinares*, *Helecho*. |
| `Palette::default_pine` | `pub fn() -> Self` | Primera paleta (*Pino Mate*): `window_bg [21,47,32]`, `panel_bg [27,56,39]`, `card_bg [34,66,46]`, `glow [152,212,162]`. |
| `Palette::default_forest` | `pub fn() -> Self` | delega en `default_pine()`. |
| `Palette::join` | `pub fn(&self, other: &Palette) -> Palette` | Combina nombre y slots de `other` sobre la base. |
| `Palette::apply` | `pub fn(&self, ctx: &egui::Context)` | Construye `egui::Visuals` oscuro con colores del bosque, selección, botones, bordes y espaciado. |
| `rgb_field` | `pub fn(ui: &mut egui::Ui, label: &str, value: &mut Rgb) -> bool` | Editor `color_edit_button_srgb` + hexadecimal; devuelve `true` si cambió. |

---

## `src/wallpaper.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `PINE_RGB` | `const [u8; 3]` | `[25, 56, 38]`: verde pino mate uniforme del fondo predeterminado. |
| `MAX_W`, `MAX_H`, `FOREST_MAX_W`, `FOREST_MAX_H`, `MAX_GIF_FRAMES` | `const u32`, `const u32`, `const u32`, `const u32`, `const usize` | 1600, 1000, 560, 360, 120. |
| `WallpaperKind` | `enum { Pine, Forest, Image, Gif, Html, None }` | `label(self) -> &'static str`. |
| `WallpaperFit` | `enum { Cover, Contain, Stretch, Tile }` | `label(self) -> &'static str`. |
| `WallpaperAdjust` | `struct` | `opacity`, `blur`, `brightness`, `zoom`, `offset_x`, `offset_y`, `tint: Rgb`, `tint_strength`, `parallax`, `animation_speed`, `fit`, `animate_forest`. Default: opacidad 1.0, tinte pino al 0 %, sin paralaje ni animación. |
| `WallpaperConfig` | `struct` | `kind`, `path: Option<PathBuf>`, `adjust`. Default: `WallpaperKind::Pine` (pino mate). |
| `render_pine` | `pub fn(w: u32, h: u32) -> RgbaImage` | Textura uniforme 8×8 de `PINE_RGB`, sin ruido ni animación. |
| `WallpaperEngine` | `struct` | `texture`, `cache_key`, `gif_frames`, `gif_delays`, `gif_index`, `gif_timer`, `forest_clock`, `last_error`, `last_reload`, `source_mtime`. |
| `WallpaperEngine::new` / `Default` | `pub fn() -> Self` | Motor sin textura cargada, `last_reload` hace 10 s. |
| `WallpaperEngine::error` | `pub fn(&self) -> Option<&str>` | Último error de carga. |
| `WallpaperEngine::invalidate` | `pub fn(&mut self)` | Limpia caché y frames GIF para recargar. |
| `WallpaperEngine::paint` | `pub fn(&mut self, ctx: &egui::Context, rect: egui::Rect, cfg: &WallpaperConfig, dt: f32, pointer: Option<egui::Vec2>)` | Dibuja en `LayerId::background()` a pantalla completa: para `Pine` genera una textura 8×8 cacheada sin repaints, anima GIF o bosque a 4 Hz, detecta cambios por `mtime`/`cache_key`, aplica ajustes, paralaje y UV de zoom; en error hace fallback al bosque. |
| `load_source` | `fn(&mut self, cfg: &WallpaperConfig, target: (u32, u32)) -> Result<RgbaImage, String>` | Despacha bosque, imagen/GIF/HTML; recarga HTML vía `render_html_wallpaper`. |
| `load_gif` | `fn(&mut self, path: &PathBuf, target: (u32, u32)) -> Result<RgbaImage, String>` | Decodifica hasta 120 frames con `gif::DecodeOptions` y sus retardos. |
| `fit_dimensions` | `fn(w: u32, h: u32, max_w: u32, max_h: u32) -> (u32, u32)` | Escala manteniendo proporción sin ampliar. |
| `to_color_image` | `fn(&RgbaImage) -> egui::ColorImage` | Conversión a `ColorImage::from_rgba_unmultiplied`. |
| `adjust_image` | `fn(&RgbaImage, &WallpaperAdjust) -> RgbaImage` | Aplica `box_blur`, brillo y tinte por píxel. |
| `tile_image` | `fn(&RgbaImage, w: u32, h: u32) -> RgbaImage` | Repite la imagen en mosaico. |
| `box_blur` | `fn(&RgbaImage, radius: i32, passes: usize) -> RgbaImage` | Desenfoque de caja separable por pasadas. |
| `render_forest` | `pub fn(w: u32, h: u32, time: f32) -> RgbaImage` | Genera el bosque procedural (cielo, bruma, sol/luna, capas de árboles, hierba y motas animadas por `time`). |
| `mix_rgb`, `scale_rgb` | `fn([u8;3], [u8;3], f32) -> [u8;3]` / `fn([u8;3], f32) -> [u8;3]` | Interpolación y escalado de color para el bosque. |

---

## `src/html_wallpaper.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `MAX_DIM` | `const u32 = 2048` | Tope de ancho/alto del rasterizado HTML. |
| `Stop`, `Layer`, `SvgShape`, `SvgKind` | tipos internos | Paradas de gradiente; capas `Solid`, `Linear`, `Radial`, `Image`; formas `Rect`, `Circle`, `Ellipse`. |
| `render_html_wallpaper` | `pub fn(html_path: &Path, width: u32, height: u32) -> Result<RgbaImage, String>` | Punto de entrada: lee HTML local, compone capas CSS, pinta `<img>` y `<svg>`; ignora URLs externas. |
| `x_norm`, `y_norm` | `fn(u32, u32) -> f32` | Normalización de coordenadas de píxel a 0..1. |
| `alpha_over` | `fn(Rgba<u8>, Rgba<u8>) -> Rgba<u8>` | Composición alfa estándar. |
| `sample_stops` | `fn(&[Stop], f32) -> Rgba<u8>` | Interpolación de gradiente; verde bosque por defecto si no hay paradas. |
| `collect_css`, `parse_css_vars` | `fn(&str) -> String` / `fn(&str) -> HashMap<String, String>` | Extraen bloques `<style>` y variables `--nombre`. |
| `find_decl`, `resolve_var` | `fn(&str, &str) -> Option<&str>` / `fn(&str, &HashMap<..>) -> String` | Buscan declaraciones CSS y sustituyen `var(--x)`. |
| `parse_color` | `fn(&str, &HashMap<..>) -> Option<Rgba<u8>>` | `#RGB`, `#RRGGBB`, `#RRGGBBAA`, `rgb()`, `rgba()` y `transparent`. |
| `split_top_level` | `fn(&str) -> Vec<String>` | Divide listas CSS respetando paréntesis. |
| `parse_background_value` | `fn(&str, &HashMap<..>, &Path) -> Vec<Layer>` | Interpreta `background` / `background-image` (gradientes y `url()`). |
| `parse_stops`, `parse_img_srcs`, `resolve_local`, `parse_svg_shapes`, `attribute`, `paint_svg_shape` | helpers privados | Paradas de gradiente, `<img src>`, resolución local segura, geometría SVG y rasterizado. |

---

## `src/frameskip.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `FrameSkipMode` | `enum { Off, Manual, Auto, AutoAggressive, Eco }` | `label(self) -> &'static str`. |
| `FrameSkipConfig` | `struct` | 15 campos: `enabled`, `mode`, `target_fps`, `min_fps_floor`, `manual_skip`, `max_skip`, `hysteresis_ms`, `sample_window`, `consecutive_slow`, `consecutive_fast`, `delta_compensation`, `learn_per_game`, `spike_boost`, `spike_percentile`, `input_latency_guard`. Default: `Auto`, 60 FPS, suelo 25, máx 6, histeresis 1.2 ms, ventana 90, rachas 4/16, compensación y aprendizaje activos. |
| `FrameSkipConfig::effective_max_skip` | `pub fn(&self) -> u32` | `min(max_skip, target_fps/min_fps_floor - 1, 12)` con suelo ≥10. |
| `FrameDecision` | `struct` | `present: bool`, `skip_count: u32`, `dt_ms: f32`, `frame_time_ema_ms: f32`, `p95_ms: f32`, `estimated_fps: f32`, `reason: &'static str`. |
| `LearnedProfile` | `struct` | `avg_skip: f32`, `avg_frame_ms: f32`, `frames: u64`, `last_seen: DateTime<Utc>`. |
| `AdaptiveFrameSkip` | `struct` | `samples: VecDeque<f32>`, `ema_ms`, `p95_ms`, `skip_count`, `slow_streak`, `fast_streak`, `frames_since_present`, `accumulated_ms`, contadores totales, `input_active`, `frame_index`, `learned: HashMap<String, LearnedProfile>`. |
| `new` / `Default` | `pub fn() -> Self` | EMA inicial 16,67 ms, sin saltos. |
| `set_input_active` | `pub fn(&mut self, active: bool)` | Activa el guardia de latencia de entrada (+15 % de presupuesto). |
| `reset` | `pub fn(&mut self)` | Limpia ventana, EMA, rachas y cadencia (conserva `learned`). |
| `prior_for` | `pub fn(&self, title_id: &str) -> Option<u32>` | Salto medio aprendido redondeado y acotado a 0..12. |
| `stats` | `pub fn(&self) -> (u64, u64, u64)` | `(total_frames, total_presented, total_skipped)`. |
| `pending_ms` | `pub fn(&self) -> f32` | Tiempo acumulado pendiente de entrega al próximo frame presentado. |
| `on_frame` | `pub fn(&mut self, raw_dt_ms: f32, title_id: Option<&str>, cfg: &FrameSkipConfig) -> FrameDecision` | Motor completo: acota dt, actualiza EMA y p95, calcula cadencia con histeresis/rachas/spike/modos, aplica warm-start aprendido, acumula delta-time y decide presentar o saltar. |
| `percentile` | `fn(&self, q: f32) -> f32` | Percentil ordenado de la ventana de muestras. |
| `record_learning` | `fn(&mut self, title_id: &str, skip: f32, frame_ms: f32)` | EMA incremental del perfil por `title_id`, tope `MAX_LEARNED = 512`. |
| Tests | 6 | `fast_game_never_skips`, `overloaded_game_ramps_skip_and_respects_floor`, `skip_decays_when_frame_time_recovers`, `delta_compensation_preserves_total_elapsed_time`, `manual_mode_is_exact_and_bounded`, `per_game_learning_warm_starts`. |

---

## `src/library.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `MAX_SCAN_FILES` | `const usize = 20_000` | Tope de archivos por escaneo. |
| `GameFormat` | `enum { Nsp, Xci, Nro, Nca, Nup, Other }` | `from_ext(&str) -> Self`; `label(self) -> &'static str` (`Nup` → `NUP`). |
| `PerGameSettings` | `struct` | `enabled_addons`, `frameskip_override`, `resolution_scale_override`, `compatibility`, `notes`. |
| `GameEntry` | `struct` | `title_id`, `title`, `path`, `format`, `size_bytes`, `publisher`, `version`, `playtime_minutes`, `last_played`, `favorite`, `per_game`, `cover_path`, `detected_container`. |
| `GameEntry::from_path` | `pub fn(path: &Path) -> Self` | Extrae título limpio, `title_id` de 16 hexadecimales o resolución desde guardados heredados, si no hash estable `CUSTOM-*`, versión `[v…]`, magic de cabecera (`NUP` incluido) y carátula `<TITLE_ID>.jpg/png`. |
| `GameEntry::size_label` | `pub fn(&self) -> String` | `"X.XX GB"` o `"X.X MB"`. |
| `clean_title`, `extract_title_id`, `extract_bracket`, `stable_hash`, `inspect_magic`, `find_cover` | helpers privados | Normalización de nombres `Title [ID] [v1.0]`, detección de magic `PFS0`/`HFS0`/`XCI`/`NRO`/`NCA`, búsqueda de portada. |
| `Library` | `struct` | `games: Vec<GameEntry>`, `addons: HashMap<String, Vec<String>>`. |
| `Library::file` / `load` / `save` | `pub fn` | `data_dir()/library.json`, lectura tolerante, escritura JSON pretty. |
| `Library::scan_roots` | `pub fn(&mut self, roots: &[PathBuf]) -> usize` | Recorre raíces con `WalkDir` hasta `MAX_SCAN_FILES`, añade formatos soportados y devuelve cuántos nuevos/indexados encontró. |
| `Library::add_file` | `pub fn(&mut self, path: PathBuf) -> bool` | Añade un archivo si no existe ya por ruta; false si no es archivo o es duplicado. |
| `Library::scan_addons` | `pub fn(&mut self)` | Detecta subcarpetas de mods/addons junto a cada juego y las agrupa en `addons` por `title_id`. |

---

## `src/mod_store.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `BUNDLED_CATALOG` | `const &str` | `include_str!("../assets/mod_catalog.json")`. |
| `MAX_ARCHIVE_BYTES`, `MAX_ENTRIES`, `MAX_UNCOMPRESSED` | `const` | 512 MiB, 4096, 2 GiB. |
| `ModCategory` | `enum` (7) | `Graphics`, `Performance`, `Gameplay`, `Translation`, `Cheats`, `Framework`, `Audio`; `label(self)`. |
| `CatalogEntry` | `struct` | `id`, `name`, `version`, `author`, `category`, `description`, `title_ids`, `file_name`, `sha256: Option<String>`, `source_url`, `notes`. |
| `ModCatalog` | `struct` | `schema: u32`, `updated: String`, `entries: Vec<CatalogEntry>`; `bundled()`, `from_file(&Path)`, `entries_for(&str)`. |
| `InstalledMod` | `struct` | `id`, `name`, `version`, `category`, `title_ids`, `folder`, `enabled`, `sha256`, `size_bytes`, `installed_at`, `enabled_for: Vec<String>`. |
| `ModStoreState` | `struct` | `installed: Vec<InstalledMod>`; `file(mods_dir)` → `installed_mods.json`, `load`, `save`, `active_for(title_id)`, `toggle(index)`, `toggle_for_title(index, title_id)`. |
| `ModStore` | `struct` | `catalog`, `state`, `mods_dir`, `last_error`; `new`, `error`, `save`, `replace_catalog`. |
| `ModStore::install_zip` | `pub fn(&mut self, archive_path: &Path, entry: Option<&CatalogEntry>) -> Result<InstalledMod, String>` | Verifica tamaño y SHA256, extrae a `.tmp_<folder>` saneando rutas, publica por `rename`, registra el mod; rechaza el ZIP completo ante cualquier error. |
| `ModStore::uninstall` | `pub fn(&mut self, index: usize) -> Result<(), String>` | Borra carpeta y registro. |
| `ModStore::effective_paths` | `pub fn(&self, title_id: &str) -> Vec<PathBuf>` | Rutas activas de mods del store + subcarpetas de `mods_dir` y `load/<TITLE_ID>` estilo Romaslator/núcleo compatible. |
| `safe_relative`, `sanitize_filename`, `slugify`, `file_sha256` | helpers privados | Bloquean `..` y rutas absolutas, generan nombres de carpeta `id_<sha8>` y calculan SHA256 en bloques de 64 KiB. |
| Tests | 5 | `bundled_catalog_parses`, `path_sanitisation_blocks_traversal`, `installed_state_roundtrip`, `duplicate_title_ids_are_handled_for_toggle`, `slug_and_filename_sanitisers`. |

---

## `src/import.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `ImportMode` | `enum { KeepOldData, Move, Link, StartFresh }` | `label(self)`, `description(self)`. |
| `EmulatorProfile` | `struct` | `id`, `name`, `appdata_name`, `unix_name`, `data_dirs`. `known()` devuelve 5 perfiles compatibles (los nombres de marca se ocultan en la UI); `candidates(&self)` explora `%APPDATA%` y `~/.local/share`, `~/.config`, `~/.cache`. |
| `DetectedProfile` | `struct` | `id`, `name`, `path`, `file_count`, `size_bytes`, `has_saves`, `has_config`, `has_sdmc`, `has_portable_user`. |
| `detect_profiles` | `pub fn(portable_user: Option<&Path>) -> Vec<DetectedProfile>` | Detecta el primer perfil válido por emulador y cuenta hasta 50 000 archivos. |
| `dir_stats` | `fn(&Path, usize) -> (usize, u64)` | Conteo acotado de archivos y bytes. |
| `ImportRecord` | `struct` | `profile_id`, `profile_name`, `source`, `mode`, `destination`, `backup`, `source_backup`, `completed_at`, `copied_files`, `copied_bytes`. |
| `ImportState` | `struct` | `history: Vec<ImportRecord>`, `interrupted: Option<ImportRecord>`; `file()` → `data_dir()/import_state.json`, `load`, `save`. |
| `execute_import` | `pub fn(profile: &DetectedProfile, mode: ImportMode, destination_root: &Path) -> Result<ImportRecord, String>` | `StartFresh` crea el destino; `Link` crea enlace/junción; `KeepOldData`/`Move` respaldan destino existente con timestamp, registran `interrupted`, copian hasta 200 000 archivos / 32 GiB y en `Move` renombran el origen a `*.bak-<stamp>`. |
| `copy_tree` | `fn(&Path, &Path, usize, u64) -> Result<(usize, u64), String>` | Copia recursiva con límites y preservación de estructura. |
| `link_directory` | `fn(&Path, &Path) -> Result<(), String>` | Versión Windows (`mklink /J` vía `cmd`) y Unix (`symlink`). |
| Tests | 3 | `known_profiles_have_expected_entries`, `copy_tree_preserves_nested_structure`, `import_modes_have_labels`. |

---

## `src/core_bridge.rs`

| Símbolo | Firma / forma | Contrato |
|---|---|---|
| `find_core(core_executable)` | `pub fn(Option<&Path>) -> Option<PathBuf>` | Resuelve `cfg.core_executable`, `ROMASLATOR_CORE`, binario junto al ejecutable y rutas de instalación comunes. |
| `base_config_lines()` | `pub fn() -> Vec<String>` | Carga el INI efectivo del perfil heredado, excluyendo `[UI]`. |
| `set_ini_value` / `find_ini_value` | `pub fn(...) -> ...` | Escribe/lee `sección\clave=value` dejando `clave\default=false`. |
| `apply_title_overrides` | `pub fn(&mut Vec<String>, &str)` | Aplica `config/custom/<TITLE_ID>.ini` sobre la configuración base. |
| `apply_audio_settings(lines, audio)` | `pub fn(&mut Vec<String>, &SystemConfig)` | Fija al final de la fusión las 7 claves propias de audio real (`Audio/output_engine`, `output_device`, `input_device`, `volume`, `audio_muted`, `muteWhenInBackground`, `System/sound_index`) para que ningún perfil, catálogo ni override por título pueda silenciar el juego. |
| `write_core_config(settings)` | `pub fn(&CoreSettings) -> Result<PathBuf, String>` | Aplica ajustes globales, catálogo `options::apply_options`, Amiibo y overrides; fija `fullscreen_mode=0` y `[UI] fullscreen=false` y aplica `apply_audio_settings` al final; escribe `cache/romaslator-core.ini`. |
| `find_game_hwnd(pid)` | `pub fn(u32) -> Option<isize>` | Enumera ventanas visibles del PID con `GetWindowTextW` sobre un buffer real de 512 `u16`. |
| `retitle_core_window(pid, title)` | `pub fn(u32, &str) -> bool` | Guarda FPS del título original en `LAST_CORE_FPS` y aplica `SetWindowTextW` (`Romaslator — <título>`) para borrar marcas ajenas. |
| `core_window_caption`, `parse_caption_fps`, `LAST_CORE_FPS` | `pub fn` / `static` | Lectura y análisis del título del núcleo para telemetría de FPS. |
| `ensure_game_maximized(pid)` | `pub fn(u32) -> Option<[f32; 4]>` | Reintenta `ShowWindow(3)` hasta `IsZoomed` y devuelve el rectángulo. |
| `toggle_game_fullscreen(pid)` | `pub fn(u32) -> Option<[f32; 4]>` | Alterna `ShowWindow(3)` / `ShowWindow(9)` con `SetWindowPos(..., SWP_NOSENDCHANGING)` para impedir que el núcleo revierta el estado. |
| `F11Watcher` | `struct` (Windows) | Hook `WH_KEYBOARD_LL` que reparte `Hotkey::{Fullscreen, Bar, Mute, VolumeUp, VolumeDown}` (F11, Ctrl+F11, Ctrl+M, Ctrl+−, Ctrl++ / pad) por `mpsc::Receiver<Hotkey>` aunque el juego tenga el foco. |
| `launch_core(core, settings, ini, cli)` | `pub fn(&Path, &CoreSettings, &Path, &CliArgs) -> Result<Child, String>` | Lanza el núcleo con `-c <ini> -g <juego>` más `-u`/`-d` según CLI, `CREATE_NO_WINDOW` y `Stdio::null()`, sin `-f`. |

## `src/audio.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `set_process_volume(pid, volume, muted)` | `pub fn(u32, f32, bool) -> bool` | FFI `ole32` sin crates adicionales; localiza la sesión WASAPI del PID del núcleo en el dispositivo de render por defecto y aplica `ISimpleAudioVolume::SetMasterVolume` / `SetMute` en vivo. Devuelve `true` al actualizar al menos una sesión. |
| `output_devices()` | `pub fn() -> Vec<String>` | Enumera los puntos finales de render activos por `IMMDeviceEnumerator` + `IPropertyStore` (`PKEY_DeviceFriendlyName`), sin duplicados. |

## `src/artwork.rs`, `src/banner.rs`, `src/benchmark.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `artwork::ArtworkItem`, `ArtworkWorker` | `struct` | Cliente WinHTTP FFI sin crates adicionales; normaliza el prefijo `/api/v2` sin duplicarlo, cachea respuestas en `artwork/<proveedor>/api/<16hex>.json`, y descarga y decodifica imágenes por worker `mpsc`. |
| `artwork::custom_dir`, `custom_icon_path`, `custom_banner_path`, `import_local_icon`, `import_local_banner`, `remove_local_icon`, `remove_local_banner`, `refresh_cover_for` | `pub fn` | Importación y retirada local de iconos verticales y banners anchos por `title_id`, con resolución de portada. |
| `artwork::chosen_game_id`, `remember_game_id`, `seed_chosen_from_profile`, `decode_thumb` | `pub fn` | Asociación persistente `title_id` ↔ identificador de galería y decodificación de miniaturas. |
| `banner::BannerEngine::select_path`, `activate_preferred`, `rescan`, `paint` | `pub fn` | Fija `preferred_path` al banner del juego seleccionado, desactiva la rotación automática y pinta con difuminado en la capa indicada. |
| `banner::banner_for_game` | `pub fn(&GameEntry) -> Option<PathBuf>` | Resuelve arte ancho para el banner; los iconos verticales nunca se reciclan como banners. |
| `benchmark::BenchmarkSample`, `BenchmarkRun`, `BenchmarkComparison`, `run_comparison` | `struct` / `pub fn` | Perfilado y comparación de sesiones leyendo FPS del título del núcleo (`LAST_CORE_FPS`). |

## `src/emulation.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `SessionState` | `enum { Idle, Booting, Running, Paused, Stopped, Error }` | `label(self) -> &'static str`. |
| `FirmwareStatus` | `struct` | `firmware_dir`, `keys_dir`, `firmware_files`, `prod_keys`, `title.keys`, `console_keys`, `missing`, `ready`. |
| `inspect_firmware` | `pub fn(cfg: &AppConfig) -> FirmwareStatus` | Lista hasta 256 archivos de firmware, comprueba `prod.keys`/`title.keys` (también `~/.switch`) y `console.keys`, marca `ready` si no faltan firmware ni `prod.keys`. |
| `CoreSettings` | `struct` | Describe por completo un lanzamiento: juego, `title_id`, modo consola, rutas, `mod_paths`, `enabled_addons`, gráficos, región, frame-skip, `core_options`, `amiibo_mount`, `launch_fullscreen` y `debug_port`. |
| `CoreSettings::from_config` | `pub fn(game: &GameEntry, cfg: &AppConfig, mod_paths: Vec<PathBuf>) -> Self` | Mezcla configuración global + `PerGameSettings` (`resolution_scale_override`, `enabled_addons`) y deriva `frameskip_max_skip` de `effective_max_skip()`. |
| `CoreSettings::write_descriptor` | `pub fn(&self, dir: &Path) -> Result<PathBuf, String>` | Escritura opcional de `dir/launch_<TITLE_ID>.json`; `EmulationSession::start` ya no la invoca en el arranque rápido. |
| `LogLine` | `struct` | `time`, `level`, `message`; `info`, `warn`, `error`, `format()` → `HH:MM:SS [NIVEL] mensaje`. |
| `CompatibilityStatus` | `enum` (7) | `Perfect`, `Great`, `Playable`, `Intro`, `Menus`, `Boots`, `Crashes`; `label(self)`. |
| `CompatibilityReport` | `struct` | Esquema 1, título, estado, FPS medios/mínimos, p95, saltos medios, minutos, consola, gráficos, addons, OS, CPU/GPU y notas. |
| `host_gpu_name` | `pub fn() -> String` | `wmic path win32_VideoController get name` en Windows, `lspci` en Unix, `"Desconocida"` si falla. |
| `EmulationSession` | `struct` | `game`, `state`, `settings`, `frame_skip: AdaptiveFrameSkip`, `started`, `last_decision`, `fps_ema`, `frame_ms_ema`, `frames_rendered`, `logs`, `saves`, `external_pid`. |
| `EmulationSession::start` | `pub fn(game: GameEntry, cfg: &AppConfig, mod_paths: Vec<PathBuf>, cli: &CliArgs) -> Self` | Genera el INI fusionado y lanza el núcleo con `-c <ini> -g <juego>` sin `-f` ni descriptor previo, registrando el proceso hijo para `poll_core()`/`stop()`. |
| `EmulationSession::core_running` | `pub fn(&self) -> bool` | `true` mientras la sesión está en `Running` y el proceso hijo sigue vivo. |
| `EmulationSession::log` | `pub fn(&mut self, line: LogLine)` | Añade línea con recorte a 2000 (drain de las 500 más antiguas). |
| `EmulationSession::tick` | `pub fn(&mut self, raw_dt_ms: f32) -> bool` | Avanza un frame mediante `AdaptiveFrameSkip::on_frame`, actualiza `fps_ema` y `frame_ms_ema`, devuelve si se presentó. |
| `poll_core`, `pause`, `resume`, `stop` | `pub fn(&mut self)` | `poll_core` detecta salida del hijo y en Windows reescribe el título de la ventana del juego con `retitle_core_window`; `stop` mata el núcleo y su árbol (`taskkill /F /T` / `kill`) y registra resumen. |
| `save_state` | `pub fn(&mut self, slot: u32, cfg: &AppConfig) -> Result<SaveSlot, String>` | Escribe `saves/<TITLE_ID>/slot_NN.json` con tiempo de juego y `learned_skip`. |
| `load_state` | `pub fn(&mut self, slot: u32, cfg: &AppConfig) -> Result<(), String>` | Valida el JSON de la ranura y registra la carga. |
| `compatibility_report` | `pub fn(&self) -> CompatibilityReport` | Clasifica `Perfect`/`Great`/`Playable`/`Boots` por `fps_ema` y rellena telemetría de hardware. |
| `SettingsBridge` | `trait` + `impl for CoreSettings` | `frameskip_mode_config(&self) -> FrameSkipConfig` reconstruye el motor desde `CoreSettings`. |
| `CliArgs` | `struct` | `game_path`, `config_path`, `debug_port`, `fullscreen`, `null_render`, `single_core`, `user_index`, `input_profile`, `log_filter`, `show_version`, `show_help`. `parse()` y `from_iter()`. |
| Tests | 2 | `cli_parses_all_flags`, `core_settings_applies_per_game_overrides`. |

---

## `src/options.rs`

| Símbolo | Firma / forma | Contrato |
|---|---|---|
| `OptionKind` | `enum { Bool, Enum { labels, canonical }, Int { min, max, step }, Float { min, max, step }, Text }` | Tipo y metadatos de cada clave del INI. |
| `OptionSpec` | `struct` | `section`, `key`, `label`, `description`, `default_value`, `kind`, `icon`, `applies_to_core`. |
| `OPTION_GROUPS` | `[OptionGroup; 14]` | Secciones del INI efectivo (`UI` con `applies_to_core=false`). |
| `options()` / `player_options(player)` | `pub fn(...) -> Vec<OptionSpec>` | Catálogo completo y variante parametrizada para Jugadores 0–9. |
| `opt_key(section, key)` | `pub fn(&str, &str) -> String` | Clave estable `section\key` del catálogo. |
| `read_effective(raw_ini)` | `pub fn(&str) -> HashMap<String, String>` | Parsea el INI efectivo en claves del catálogo. |
| `apply_options(values)` | `pub fn(&HashMap<String, String>) -> Vec<String>` | Genera `clave=value` y `clave\default=false` para las claves aplicables al núcleo. |
| `display_value(kind, raw)` / `normalise_enum(canonical, raw)` | `pub fn(...) -> ...` | Presentación localizada y normalización de enumeraciones canónicas. |

## `src/amiibo.rs`

| Símbolo | Firma / forma | Contrato |
|---|---|---|
| `NTAG215_BYTES` | `540` | Tamaño estricto de una etiqueta NTAG215. |
| `AmiiboId` / `TagInfo` | `struct` | Identidad (series, versión, tipo de figura, numeración) y metadatos de archivo. |
| `blank_tag()` / `import_file(path)` | `pub fn(...) -> Result<[u8; 540], AmiiboError>` | Crea etiqueta en blanco o valida prefijo, BCC0 y BCC1 al importar. |
| `describe(bytes)` / `list_tags()` | `pub fn(...) -> ...` | Descripción legible e inventario de la bóveda. |
| `format_tag(path)` / `restore_latest(name)` | `pub fn(...) -> Result<PathBuf, AmiiboError>` | Formateo con copia de seguridad automática y restauración de la copia más reciente. |
| `mount` / `unmount` / `mounted_tag` | `pub fn(...) -> ...` | Montaje en la ruta que consume el núcleo, desmontaje y consulta del tag montado. |

## `src/icons.rs`

| Símbolo | Firma / forma | Contrato |
|---|---|---|
| `Icon` | `enum` de 53 variantes | Catálogo vectorial 16×16 dibujado con primitivas `egui::Shape`, sin glifos Unicode. |
| `Icon::paint(self, ui, rect, color)` | `pub fn(&egui::Ui, egui::Rect, egui::Color32)` | Dibuja el símbolo escalado dentro de `rect`. |
| `icon` / `icon_button` / `pill_button` / `icon_only_button` | `pub fn(&mut egui::Ui, ...) -> egui::Response` | Widgets con icono: símbolo suelto, pastilla 32 px (radio 17), pastilla con altura explícita y botón cuadrado. |
| `card_frame` / `card_header` / `option_row` / `tint` / `rect_outline` | `pub fn(...)` | Tarjeta radio 18, cabecera con icono, fila de opción y utilidades de color. |

## `src/ui/mod.rs`

| Símbolo | Firma / tipo | Contrato |
|---|---|---|
| `AppTab` | `enum` (10) | `Library`, `Options`, `Amiibo`, `AdvancedGraphics`, `Appearance`, `ModStore`, `System`, `Import`, `Logs`, `Benchmark`; `label(self)`. |
| `LibraryFilter` | `enum` (3) | `All`, `Favorites`, `Recent`; `label(self) -> &'static str`. |
| `LibraryView` | `enum` (2) | `Grid`, `List`: portadas 2:3 o filas compactas. |
| `RomaslatorApp` | `struct` | Estado compartido de la UI: `cfg`, `library`, `mod_store`, `wallpaper_engine`, `session`, `tab`, `selected_game`, `selected_banner_for`, `selected_banner_path`, `game_bar_mode`, filtros, asistentes, banderas de guardado y `frame_watch`. |
| `new` | `pub fn(cc: &eframe::CreationContext<'_>, config_path: Option<PathBuf>) -> Self` | Aplica `--config`, carga y valida estado, escanea biblioteca, aplica paleta, prepara asistente de importación. |
| `push_log` | `pub fn(&mut self, line: LogLine)` | Añade a la sesión activa o refleja en `status_message`. |
| `mark_dirty`, `save_now` | `pub fn(&mut self)` | Marcan cambios y persisten config + biblioteca + mods. |
| `active_palette`, `apply_theme`, `tint_color`, `rgb_from_color` | `pub fn` | Helpers de paleta y conversión de color. |
| `filtered_games` | `pub fn(&self) -> Vec<usize>` | Índices de juegos que coinciden con `search` por título o `title_id`. |
| `refresh_selected_banner`, `selected_banner_for`, `selected_banner_path` | `pub fn` / campos | Resuelven `GameEntry::banner_path()` del juego seleccionado y fijan el banner en `BannerEngine` crossfadeando al cambiar de juego. |
| `launch_selected`, `stop_session` | `pub fn(&mut self)` | Inician `EmulationSession::start` con `mod_store.effective_paths` antes de guardar biblioteca e instalar el hook, o detienen la sesión. |
| `header_card`, `header_card_static`, `section_title`, `section_title_static` | `pub fn` | Tarjetas y títulos de sección con la paleta activa; las variantes `_static` permiten dibujar sin `&self`. |
| `eframe::App::logic` | `fn(&mut self, ctx, frame)` | Reloj de frames, `session.tick`, eventos de `F11Watcher`, `ensure_game_maximized`, repaints, autoguardado y tiempo jugado. |
| `eframe::App::ui` | `fn(&mut self, ui, frame)` | Aplica tema, pinta fondo y banda del banner en `Order::Background`, barra de menús/toolbar, panel lateral o barra de juego, despacha vista y modales. |

## Vistas `src/ui/`

| Archivo | Función | Contrato |
|---|---|---|
| `menu_bar.rs` | `draw_menu_bar(&mut self, root: &mut egui::Ui)` | `egui::MenuBar` (`Archivo`, `Emulación`, `Ver`, `Herramientas`, `Ayuda`), toolbar configurable, FPS, acciones de sesión. |
| | `draw_sidebar(&mut self, ui)` | Panel lateral estilo Romaslator: filtros con contadores, raíces de juegos, modo de consola, opciones, Amiibo, lanzamiento en pantalla completa/ocultar ventana, guardados y autoload. |
| | `draw_status_bar(&mut self, root)` | Línea de estado: mensaje, frame-skip, FPS, mods y juegos. |
| | `add_games_dialog`, `rescan_library`, `restore_pine_theme` | Diálogo de juegos (`nsp/xci/nro/nca/nup`), reescaneo y restauración del tema pino mate. |
| `library_view.rs` | `draw_library(&mut self, ui)` | Cabecera de filtro, cuadrícula/lista con scroll limitado y panel de detalles fijo abajo. |
| | `draw_library_grid`, `draw_library_list`, `game_context_menu` | Portadas 2:3 con `cover_texture` cacheada, filas compactas y menú contextual (iniciar, favorito, guardados, mods, carpeta, informe). |
| | `draw_game_details(&mut self, ui)` | Favorito, lanzar en pantalla completa, abrir carpetas de guardados y mods, override de resolución, addons y notas por juego. |
| | `cover_texture`, `truncate(&str, usize) -> String`, `open_in_explorer(&Path) -> Result<(), String>` | Caché de texturas por `title_id:ruta`, recorte de texto y `explorer`/`xdg-open`. |
| `advanced_graphics.rs` | `draw_advanced_graphics(&mut self, ui)` | Cabecera con *Restablecer gráficos* y *Aplicar recomendados*, y tres secciones. |
| | `apply_recommended_graphics(&mut self)` | Restaura perfil recomendado incluyendo `FrameSkipConfig::default()`. |
| | `draw_frameskip_section(&mut self, ui)` | **Frame-skip genérico global**: modo, activar, target FPS, suelo, máximo, histeresis, ventana, rachas, spike boost, compensación, aprendizaje, guardia de entrada y telemetría. |
| | `draw_renderer_section(&mut self, ui)` | Escala, upscaler, frame generation, VSync, límite FPS, backend, HDR, dithering, modo dock. |
| | `draw_enhancements_section(&mut self, ui)` | GPU thread split, NX2 boost, hilos CPU, fastmem, cachés, compilación asíncrona, overlay de rendimiento. |
| `appearance_view.rs` | `draw_appearance(&mut self, ui)` | Selector de paleta + editor + controles de fondo. |
| | `draw_palette_editor_static(ui, p, pal, ...)` | Edición RGB de los 11 slots y radio/brillo de tarjetas. |
| | `draw_wallpaper_controls_static(ui, p, wp) -> bool` | Selección de tipo y archivo, y todos los ajustes de `WallpaperAdjust`. |
| `mod_store_view.rs` | `draw_mod_store(&mut self, ui)` | Carga de catálogo JSON, filtros/categorías, instalación ZIP, activado por título, desinstalación y apertura de carpetas. |
| | `open_url(&str) -> Result<(), String>` | `cmd /C start` / `xdg-open`. |
| `game_bar.rs` | `menu_viewport_size() -> [f32; 2]`, `sync_bar_viewport`, `sync_menu_viewport`, `toggle_game_fullscreen`, `return_to_menu`, `draw_game_bar` | Barra superior sobre el juego, viewport adaptada al DPI, F11 / Ctrl+F11 / Esc y *Volver al menú* con biblioteca cargada. |
| `game_artwork_view.rs` | `draw_game_artwork(&mut self, ui)` | Modal «Arte del juego»: galería local, pestañas Cuadrícula/Hero/Banner/Icono, búsqueda en línea/API, aplicar/quitar arte e invalidación del banner. |
| `benchmark_view.rs` | `draw_benchmark(&mut self, ui)` | Vista Rendimiento y comparación de sesiones. |
| `system_view.rs` | `draw_system(&mut self, ui)` | Consola/región/idioma, controles, rutas editables, raíces de biblioteca, firmware/claves y ranuras 1–8. |
| `import_view.rs` | `draw_import(&mut self, ui)` | Lista de perfiles detectados, selección de modo y ejecución de `execute_import`. |
| | `draw_import_wizard(&mut self, ctx)` | Modal de primera ejecución y recuperación de importación interrumpida. |
| `logs_view.rs` | `draw_logs(&mut self, ui)` | Telemetría de sesión (FPS EMA, EMA ms, p95, saltos, presentados/total, GPU, PID), controles vectoriales y log filtrable. |
| | `draw_report_editor(&mut self, ctx)` | Modal para revisar y editar el `CompatibilityReport` antes de enviarlo. |
| `options_view.rs` | `draw_options(&mut self, ui)` | Navegación por 14 secciones, buscador, widgets tipados y pestaña Jugadores 0–9 del catálogo completo. |
| `amiibo_view.rs` | `draw_amiibo(&mut self, ui)` | Bóveda NTAG215, importar, ID aleatorio, montar/desmontar, info, formatear con copia, restaurar y lista de copias. |
