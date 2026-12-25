# Catálogo de tipos y funciones públicas

**Versión documentada:** 1.0.5 · **Fuente:** declaraciones `pub` extraídas directamente de los 36 archivos de `src/`.

Cada entrada conserva la firma literal del código fuente y el número de línea. Los contratos de comportamiento, los límites y el orden de ejecución se describen en [`ARQUITECTURA.md`](ARQUITECTURA.md). Las declaraciones FFI de Win32 y COM se agrupan al final de los módulos que las contienen.

---

## `src/amiibo.rs`

Bóveda de etiquetas NTAG215 de 540 bytes. Valida la cabecera y los bytes BCC0/BCC1, calcula `AmiiboId`, importa, formatea con copia de seguridad automática, restaura copias y monta la etiqueta en la ruta esperada por el juego.

### Constantes y estáticos

- `L11: pub const NTAG215_SIZE: usize = 540`
- `L12: pub const CC_OFFSET: usize = 0x0C`
- `L13: pub const CC_BYTES: [u8; 4] = [0xF1, 0x10, 0xFF, 0xEE]`
- `L14: pub const AMIIBO_ID_OFFSET: usize = 0x54`
- `L15: pub const AMIIBO_ID_LEN: usize = 8`
- `L16: pub const MAX_TAG_BYTES: usize = 64 * 1024`

### Tipos

- `L19: pub struct AmiiboId`
- `L50: pub struct TagInfo`
- `L60: pub struct AmiiboState`
- `L67: pub enum AmiiboError`

### Funciones y métodos

- `L28: pub fn parse(bytes: &[u8; 8]) -> Self`
- `L38: pub fn hex(&self) -> String`
- `L95: pub fn uid_of(data: &[u8; NTAG215_SIZE]) -> [u8; 7]`
- `L99: pub fn validate(data: &[u8]) -> Result<(), AmiiboError>`
- `L126: pub fn normalise(data: &[u8]) -> Result<[u8; NTAG215_SIZE], AmiiboError>`
- `L135: pub fn blank_tag() -> [u8; NTAG215_SIZE]`
- `L161: pub fn amiibo_id_of(data: &[u8; NTAG215_SIZE]) -> AmiiboId`
- `L167: pub fn is_formatted(data: &[u8; NTAG215_SIZE]) -> bool`
- `L171: pub fn vault_dir() -> PathBuf`
- `L175: pub fn mount_dir() -> PathBuf`
- `L179: pub fn backup_dir() -> PathBuf`
- `L183: pub fn ensure_dirs() -> std::io::Result<()>`
- `L190: pub fn import_file(source: &Path) -> Result<TagInfo, AmiiboError>`
- `L203: pub fn describe(path: PathBuf) -> Result<TagInfo, AmiiboError>`
- `L217: pub fn list_tags() -> Vec<TagInfo>`
- `L235: pub fn format_tag(path: &Path) -> Result<PathBuf, AmiiboError>`
- `L247: pub fn restore_latest(name: &str) -> Result<PathBuf, AmiiboError>`
- `L268: pub fn list_backups() -> Vec<String>`
- `L281: pub fn mount(name: &str) -> Result<PathBuf, AmiiboError>`
- `L291: pub fn unmount()`
- `L295: pub fn mounted_tag() -> Option<PathBuf>`

---

## `src/artwork.rs`

Buscador de arte por `title_id` sin proxy compartido: nlib, Steam y SteamGridDB con clave personal. Gestiona categorías, caché con TTL de 7 días, Transporte WinHTTP nativo con `HTTP_QUERY_FLAG_NUMBER`, reescalado y worker `mpsc` para no bloquear la interfaz.

### Constantes y estáticos

- `L24: pub const SGDB_ORIGIN: &str = "https://www.steamgriddb.com"`
- `L25: pub const SGDB_API_PREFIX: &str = "/api/v2"`
- `L26: pub const NLIB_ORIGIN: &str = "https://api.nlib.cc"`
- `L27: pub const STEAM_STORE_ORIGIN: &str = "https://store.steampowered.com"`
- `L28: pub const STEAM_CDN_ORIGINS: [&str; 2] = ["https://shared.fastly.steamstatic.com/store_item_assets/steam/apps", "https://cdn.akamai.steamstatic.com/steam/apps", ]`

### Tipos

- `L46: pub enum ArtworkCategory`
- `L109: pub struct ArtworkItem`
- `L119: pub enum ArtworkRequest`
- `L128: pub enum ArtworkReply`
- `L143: pub struct ArtworkWorker`

### Funciones y métodos

- `L56: pub fn label(self) -> &'static str`
- `L66: pub fn endpoint(self) -> &'static str`
- `L76: pub fn query(self) -> &'static str`
- `L86: pub fn file_stem(self) -> &'static str`
- `L156: pub fn new() -> Self`
- `L161: pub fn is_busy(&self) -> bool`
- `L165: pub fn submit(&mut self, req: ArtworkRequest) -> bool`
- `L178: pub fn poll(&mut self) -> Option<ArtworkReply>`
- `L343: pub fn is_title_id(s: &str) -> bool`
- `L736: pub fn custom_dir(title_id: &str) -> PathBuf`
- `L740: pub fn custom_icon_path(title_id: &str) -> Option<PathBuf>`
- `L750: pub fn custom_banner_path(title_id: &str) -> Option<PathBuf>`
- `L760: pub fn chosen_game_id(title_id: &str) -> Option<u64>`
- `L765: pub fn remember_game_id(title_id: &str, game_id: u64)`
- `L847: pub fn import_local_icon(title_id: &str, src: &Path) -> Result<PathBuf, String>`
- `L855: pub fn import_local_banner(title_id: &str, src: &Path) -> Result<PathBuf, String>`
- `L864: pub fn remove_local_icon(title_id: &str)`
- `L870: pub fn remove_local_banner(title_id: &str)`
- `L906: pub fn refresh_cover_for(title_id: &str, title: &str) -> Option<PathBuf>`
- `L910: pub fn artwork_origin_label(cfg: &AppConfig) -> &'static str`
- `L919: pub fn decode_thumb(bytes: &[u8]) -> Option<egui::ColorImage>`
- `L970: pub fn http_get(url: &str, headers: &[(String, String)], limit: usize) -> Result<(u16, Vec<u8>), String>`
- `L1078: pub fn http_get(_url: &str, _headers: &[(String, String)], _limit: usize) -> Result<(u16, Vec<u8>), String>`

---

## `src/audio.rs`

Control de volumen y silencio en vivo sobre la sesión WASAPI del PID del núcleo y enumeración de dispositivos de salida mediante FFI directa contra `ole32`, sin crates adicionales.

### Constantes y estáticos

- `L21: pub const fn new(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Self`

### Tipos

- `L13: pub struct Guid`
- `L28: pub struct PropKey`
- `L36: pub struct PropVariant`

### Funciones y métodos

- `L48: pub fn CoUninitialize()`
- `L56: pub fn CoTaskMemFree(pv: *mut c_void)`
- `L198: pub fn set_process_volume(pid: u32, volume: f32, muted: bool) -> bool`
- `L257: pub fn output_devices() -> Vec<String>`
- `L312: pub fn set_process_volume(pid: u32, volume: f32, muted: bool) -> bool`
- `L317: pub fn set_process_volume(_pid: u32, _volume: f32, _muted: bool) -> bool`
- `L322: pub fn output_devices() -> Vec<String>`
- `L327: pub fn output_devices() -> Vec<String>`

### Declaraciones FFI

- `L47: pub fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32`
- `L49: pub fn CoCreateInstance(rclsid: *const Guid, punk_outer: *mut c_void, dw_cls_ctx: u32, riid: *const Guid, ppv: *mut *mut c_void, ) -> i32`

---

## `src/banner.rs`

Gestor del banner del juego seleccionado. Fija `preferred_path`, desactiva la rotación automática, aplica crossfade al cambiar de selección y acepta exclusivamente arte ancho (`w/h >= 1.35`).

### Tipos

- `L25: pub struct BannerEngine`

### Funciones y métodos

- `L45: pub fn new() -> Self`
- `L62: pub fn select_path(&mut self, path: Option<PathBuf>)`
- `L91: pub fn invalidate(&mut self)`
- `L95: pub fn count(&self) -> usize`
- `L99: pub fn rescan(&mut self)`
- `L156: pub fn paint(&mut self, ctx: &egui::Context, rect: egui::Rect, cfg: &BannerConfig, adjust: &WallpaperAdjust, dt: f32, layer: egui::LayerId, )`
- `L360: pub fn banner_for_game(game: &GameEntry) -> Option<PathBuf>`

---

## `src/benchmark.rs`

Perfilado de sesiones y comparación de resultados, con lectura de FPS del núcleo y exportación en formato CSV.

### Tipos

- `L20: pub struct BenchmarkSample`
- `L27: pub struct BenchmarkRun`
- `L45: pub struct BenchmarkComparison`

### Funciones y métodos

- `L55: pub fn summary(&self) -> String`
- `L66: pub fn to_csv(&self) -> String`
- `L229: pub fn run_comparison(settings: &CoreSettings, cli: &CliArgs, core: &Path, duration_s: f32, ) -> Result<BenchmarkComparison, String>`

---

## `src/config.rs`

Configuración persistente y resolución de rutas. Detecta puntos de reparse en `%APPDATA%\romaslator`, guarda de forma atómica (`.json.tmp`), respalda configuraciones corruptas (`.json.bak`), modela todas las secciones de `AppConfig` y sincroniza las opciones propias con el INI efectivo.

### Tipos

- `L11: pub struct PathConfig`
- `L111: pub enum Upscaler`
- `L132: pub enum ConsoleMode`
- `L147: pub struct GraphicsConfig`
- `L205: pub struct SystemConfig`
- `L381: pub struct ThemeConfig`
- `L404: pub struct BannerConfig`
- `L448: pub struct ArtworkConfig`
- `L471: pub struct UiCustomization`
- `L491: pub struct ModStoreConfig`
- `L510: pub struct AppConfig`

### Funciones y métodos

- `L43: pub fn set_config_override(path: PathBuf)`
- `L78: pub fn config_dir() -> PathBuf`
- `L104: pub fn data_dir() -> PathBuf`
- `L120: pub fn label(self) -> &'static str`
- `L138: pub fn label(self) -> &'static str`
- `L257: pub fn audio_engine_id(&self) -> u32`
- `L266: pub fn audio_engine_label(&self) -> &'static str`
- `L275: pub fn effective_audio_muted(&self) -> bool`
- `L280: pub fn owns_core_key(section: &str, key: &str) -> bool`
- `L295: pub fn apply_owned_option(&mut self, section: &str, key: &str, value: &str) -> bool`
- `L340: pub fn owned_option_value(&self, section: &str, key: &str) -> Option<String>`
- `L559: pub fn config_file() -> PathBuf`
- `L568: pub fn load() -> Self`
- `L636: pub fn save(&self) -> Result<(), String>`
- `L647: pub fn ensure_directories(&self)`
- `L666: pub fn sync_core_options(&mut self)`

---

## `src/core_bridge.rs`

Frontera con el núcleo: resolución del binario, aislamiento por `EDEN_APPDATA_ROAMING`, saneamiento de rutas heredadas, generación del INI fusionado, arranque con `CREATE_NO_WINDOW`, incrustación y retilado por Win32, hooks globales y vigilancia del log para promover el `title_id` real.

### Constantes y estáticos

- `L21: pub static LAST_CORE_FPS: AtomicU32 = AtomicU32::new(0)`

### Tipos

- `L34: pub enum Hotkey`
- `L925: pub type Hwnd = *mut c_void`
- `L926: pub type HInstance = *mut c_void`
- `L927: pub type HHook = *mut c_void`
- `L928: pub type Wparam = usize`
- `L929: pub type Lparam = isize`
- `L930: pub type Lresult = isize`
- `L936: pub struct Rect`
- `L945: pub struct MonitorInfoW`
- `L954: pub struct Point`
- `L961: pub struct Msg`
- `L973: pub struct KbdLlHookStruct`
- `L1319: pub struct BootWatcher`
- `L1361: pub struct BootWatcher`
- `L1373: pub struct F11Watcher`

### Funciones y métodos

- `L45: pub fn core_data_root() -> PathBuf`
- `L51: pub fn core_keys_dir() -> PathBuf`
- `L56: pub fn find_core(core_executable: Option<&Path>) -> Option<PathBuf>`
- `L83: pub fn prepare_core_executable(source: &Path) -> Result<PathBuf, String>`
- `L300: pub fn prepare_core_executable(source: &Path) -> Result<PathBuf, String>`
- `L344: pub fn base_config_lines() -> Vec<String>`
- `L382: pub fn set_ini_value(lines: &mut Vec<String>, section: &str, key: &str, value: &str)`
- `L517: pub fn apply_audio_settings(lines: &mut Vec<String>, audio: &SystemConfig)`
- `L540: pub fn apply_frameskip_settings(lines: &mut Vec<String>, settings: &CoreSettings)`
- `L575: pub fn apply_brand_settings(lines: &mut Vec<String>)`
- `L606: pub fn write_core_config(settings: &CoreSettings) -> Result<PathBuf, String>`
- `L775: pub fn parse_caption_fps(caption: &str) -> Option<u32>`
- `L842: pub fn retitle_core_window(pid: u32, title: &str) -> bool`
- `L917: pub fn retitle_core_window(_pid: u32, _title: &str) -> bool`
- `L986: pub fn IsWindowVisible(hWnd: Hwnd) -> c_int`
- `L1004: pub fn CallNextHookEx(hhk: HHook, nCode: c_int, wParam: Wparam, lParam: Lparam) -> Lresult`
- `L1005: pub fn UnhookWindowsHookEx(hhk: HHook) -> c_int`
- `L1006: pub fn GetModuleHandleW(lpModuleName: *const u16) -> HInstance`
- `L1007: pub fn GetCurrentThreadId() -> u32`
- `L1008: pub fn GetMessageW(lpMsg: *mut Msg, hWnd: Hwnd, wMsgFilterMin: c_uint, wMsgFilterMax: c_uint, ) -> c_int`
- `L1014: pub fn PostThreadMessageW(idThread: u32, msg: c_uint, wParam: Wparam, lParam: Lparam, ) -> c_int`
- `L1020: pub fn GetAsyncKeyState(vKey: c_int) -> u16`
- `L1021: pub fn GetClientRect(hWnd: Hwnd, lpRect: *mut Rect) -> c_int`
- `L1022: pub fn GetParent(hWnd: Hwnd) -> Hwnd`
- `L1023: pub fn SetParent(hWnd: Hwnd, hWndParent: Hwnd) -> Hwnd`
- `L1026: pub fn MonitorFromWindow(hWnd: Hwnd, dwFlags: c_uint) -> Hwnd`
- `L1027: pub fn GetMonitorInfoW(hMonitor: Hwnd, lpMonitorInfo: *mut MonitorInfoW) -> c_int`
- `L1028: pub fn GetSystemMetrics(nIndex: c_int) -> c_int`
- `L1035: pub fn work_area_px() -> Option<[i32; 4]>`
- `L1070: pub fn work_area_px() -> Option<[i32; 4]>`
- `L1152: pub fn reset_embedded_core()`
- `L1157: pub fn reset_embedded_core()`
- `L1163: pub fn core_window_alive(pid: u32) -> bool`
- `L1168: pub fn core_window_alive(_pid: u32) -> bool`
- `L1174: pub fn core_window_caption(pid: u32) -> Option<String>`
- `L1182: pub fn core_window_caption(_pid: u32) -> Option<String>`
- `L1188: pub fn game_window_rect(_pid: u32) -> Option<[f32; 4]>`
- `L1200: pub fn game_window_rect(_pid: u32) -> Option<[f32; 4]>`
- `L1205: pub fn set_bar_offset_px(px: i32)`
- `L1211: pub fn mark_launched_fullscreen()`
- `L1216: pub fn mark_launched_fullscreen()`
- `L1219: pub fn game_fullscreen() -> bool`
- `L1224: pub fn game_fullscreen() -> bool`
- `L1229: pub fn set_game_fullscreen(on: bool)`
- `L1234: pub fn set_game_fullscreen(_on: bool)`
- `L1241: pub fn embed_core_window(pid: u32, title: &str) -> Option<[f32; 4]>`
- `L1303: pub fn embed_core_window(_pid: u32, _title: &str) -> Option<[f32; 4]>`
- `L1308: pub fn reset_fullscreen_state()`
- `L1313: pub fn reset_fullscreen_state()`
- `L1326: pub fn install(pid: u32, title: String) -> Self`
- `L1365: pub fn install(_pid: u32, _title: String) -> Self`
- `L1382: pub fn install() -> Option<Self>`
- `L1500: pub fn launch_core(core: &Path, settings: &CoreSettings, ini: &Path, cli: &CliArgs, runtime_dir: Option<&Path>, ) -> Result<Child, String>`
- `L1548: pub fn watch_logged_title_id(old_title_id: String) -> std::sync::mpsc::Receiver<(String, String, String)>`

### Declaraciones FFI

- `L931: pub type EnumProc = unsafe extern "system" fn(Hwnd, Lparam) -> c_int`
- `L932: pub type HookProc = unsafe extern "system" fn(c_int, Wparam, Lparam) -> Lresult`
- `L983: pub fn EnumWindows(lpEnumFunc: Option<EnumProc>, lParam: Lparam) -> c_int`
- `L984: pub fn EnumChildWindows(hWndParent: Hwnd, lpEnumFunc: Option<EnumProc>, lParam: Lparam) -> c_int`
- `L985: pub fn GetWindowThreadProcessId(hWnd: Hwnd, lpdwProcessId: *mut u32) -> u32`
- `L987: pub fn GetWindowTextW(hWnd: Hwnd, lpString: *mut u16, nMaxCount: c_int) -> c_int`
- `L988: pub fn GetWindowRect(hWnd: Hwnd, lpRect: *mut Rect) -> c_int`
- `L989: pub fn SetWindowPos(hWnd: Hwnd, hWndInsertAfter: Hwnd, x: c_int, y: c_int, cx: c_int, cy: c_int, uFlags: c_uint, ) -> c_int`
- `L998: pub fn SetWindowsHookExW(idHook: c_int, lpfn: Option<HookProc>, hmod: HInstance, dwThreadId: u32, ) -> HHook`
- `L1024: pub fn GetWindowLongPtrW(hWnd: Hwnd, nIndex: c_int) -> isize`
- `L1025: pub fn SetWindowLongPtrW(hWnd: Hwnd, nIndex: c_int, dwNewLong: isize) -> isize`

---

## `src/emulation.rs`

Ciclo de vida de la sesión de emulación: `CoreSettings`, inspección de firmware, `EmulationSession` (arranque, sondeo, tick, pausa, reanudación, parada, ranuras de estado e informe de compatibilidad) y análisis de argumentos `CliArgs`.

### Tipos

- `L15: pub enum SessionState`
- `L38: pub struct FirmwareStatus`
- `L93: pub struct CoreSettings`
- `L210: pub struct LogLine`
- `L232: pub enum CompatibilityStatus`
- `L257: pub struct CompatibilityReport`
- `L307: pub struct EmulationSession`
- `L327: pub struct SaveSlot`
- `L687: pub struct CliArgs`

### Funciones y métodos

- `L25: pub fn label(self) -> &'static str`
- `L49: pub fn inspect_firmware(cfg: &AppConfig) -> FirmwareStatus`
- `L143: pub fn from_config(game: &GameEntry, cfg: &AppConfig, mod_paths: Vec<PathBuf>) -> Self`
- `L200: pub fn write_descriptor(&self, dir: &Path) -> Result<PathBuf, String>`
- `L217: pub fn info(msg: impl Into<String>) -> Self`
- `L220: pub fn warn(msg: impl Into<String>) -> Self`
- `L223: pub fn error(msg: impl Into<String>) -> Self`
- `L226: pub fn format(&self) -> String`
- `L243: pub fn label(self) -> &'static str`
- `L282: pub fn host_gpu_name() -> String`
- `L336: pub fn legacy_save_dir(title_id: &str) -> Option<PathBuf>`
- `L361: pub fn start(game: GameEntry, cfg: &AppConfig, mod_paths: Vec<PathBuf>, cli: &CliArgs) -> Self`
- `L465: pub fn core_running(&self) -> bool`
- `L472: pub fn poll_core(&mut self)`
- `L505: pub fn log(&mut self, line: LogLine)`
- `L513: pub fn tick(&mut self, raw_dt_ms: f32) -> bool`
- `L531: pub fn pause(&mut self)`
- `L536: pub fn resume(&mut self)`
- `L541: pub fn stop(&mut self)`
- `L570: pub fn save_state(&mut self, slot: u32, cfg: &AppConfig) -> Result<SaveSlot, String>`
- `L598: pub fn load_state(&mut self, slot: u32, cfg: &AppConfig) -> Result<(), String>`
- `L631: pub fn compatibility_report(&self) -> CompatibilityReport`
- `L702: pub fn parse() -> Self`
- `L706: pub fn from_iter<I: IntoIterator<Item = String>>(args: I) -> Self`

---

## `src/frameskip.rs`

Motor adaptativo global de frame-skip sin tablas por juego: ventana deslizante, EMA, p95, histeresis, rachas, *spike boost*, compensación de delta-time, *input-latency guard* y aprendizaje por `title_id` como *warm start*.

### Tipos

- `L11: pub enum FrameSkipMode`
- `L32: pub struct FrameSkipConfig`
- `L81: pub struct FrameDecision`
- `L92: pub struct LearnedProfile`
- `L100: pub struct AdaptiveFrameSkip`

### Funciones y métodos

- `L20: pub fn label(self) -> &'static str`
- `L73: pub fn effective_max_skip(&self) -> u32`
- `L124: pub fn new() -> Self`
- `L143: pub fn set_input_active(&mut self, active: bool)`
- `L147: pub fn reset(&mut self)`
- `L159: pub fn prior_for(&self, title_id: &str) -> Option<u32>`
- `L165: pub fn stats(&self) -> (u64, u64, u64)`
- `L170: pub fn pending_ms(&self) -> f32`
- `L175: pub fn on_frame(&mut self, raw_dt_ms: f32, title_id: Option<&str>, cfg: &FrameSkipConfig, ) -> FrameDecision`

---

## `src/html_wallpaper.rs`

Rasterizador de un subconjunto seguro de HTML/CSS/SVG local: variables `--*`, `background-color`, gradientes, `url()`, `<img src>` y formas `<rect>`/`<circle>`/`<ellipse>`; ignora URLs externas y limita la textura a 2048×2048.

### Funciones y métodos

- `L42: pub fn render_html_wallpaper(html_path: &Path, width: u32, height: u32, ) -> Result<RgbaImage, String>`

---

## `src/icons.rs`

Catálogo de 54 símbolos vectoriales dibujados en una rejilla normalizada de 16×16 y widgets egui asociados; elimina toda dependencia de glifos Unicode.

### Tipos

- `L28: pub enum Icon`

### Funciones y métodos

- `L88: pub fn paint(self, ui: &egui::Ui, rect: egui::Rect, color: Color32)`
- `L387: pub fn icon(ui: &mut egui::Ui, kind: Icon, size: f32, color: Color32) -> Response`
- `L394: pub fn icon_button(ui: &mut egui::Ui, kind: Icon, label: &str, accent: Color32) -> Response`
- `L399: pub fn pill_button(ui: &mut egui::Ui, kind: Icon, label: &str, accent: Color32, height: f32) -> Response`
- `L446: pub fn icon_only_button(ui: &mut egui::Ui, kind: Icon, tooltip: &str, accent: Color32, size: f32) -> Response`
- `L478: pub fn card_frame(panel_bg: Color32, border: Color32, _alpha: u8) -> egui::Frame`
- `L487: pub fn card_header(ui: &mut egui::Ui, kind: Icon, title: &str, subtitle: &str, accent: Color32, muted: Color32)`
- `L503: pub fn option_row<R>(ui: &mut egui::Ui, kind: Icon, label: &str, accent: Color32, widget: impl FnOnce(&mut egui::Ui) -> R) -> R`
- `L514: pub fn button(ui: &mut egui::Ui, kind: Icon, label: impl Into<egui::WidgetText>, accent: Color32) -> Response`
- `L526: pub fn small_button(ui: &mut egui::Ui, kind: Icon, label: impl Into<egui::WidgetText>, accent: Color32) -> Response`
- `L537: pub fn checkbox(ui: &mut egui::Ui, kind: Icon, value: &mut bool, label: impl Into<egui::WidgetText>, accent: Color32) -> Response`
- `L548: pub fn selectable_label(ui: &mut egui::Ui, kind: Icon, selected: bool, label: impl Into<egui::WidgetText>, accent: Color32, glow: Color32) -> Response`
- `L559: pub fn selectable_value<Value: PartialEq>(ui: &mut egui::Ui, kind: Icon, current_value: &mut Value, selected_value: Value, label: impl Into<egui::WidgetText>, accent: Color32, glow: Color32, ) -> Response`
- `L579: pub fn menu_button<R>(ui: &mut egui::Ui, kind: Icon, label: &str, accent: Color32, add_contents: impl FnOnce(&mut egui::Ui) -> R, ) -> Response`

---

## `src/import.rs`

Detección de perfiles compatibles, migración única sellada por `legacy_data_migrated`, modos de importación (`Keep Old Data`, `Move`, `Link`, `Start fresh`) y recuperación de operaciones interrumpidas.

### Tipos

- `L8: pub enum ImportMode`
- `L36: pub struct EmulatorProfile`
- `L100: pub struct DetectedProfile`
- `L221: pub struct ImportRecord`
- `L235: pub struct ImportState`

### Funciones y métodos

- `L16: pub fn label(self) -> &'static str`
- `L25: pub fn description(self) -> &'static str`
- `L45: pub fn known() -> Vec<Self>`
- `L85: pub fn candidates(&self) -> Vec<PathBuf>`
- `L134: pub fn migrate_legacy_data_once() -> usize`
- `L162: pub fn detect_profiles(portable_user: Option<&Path>) -> Vec<DetectedProfile>`
- `L241: pub fn file() -> PathBuf`
- `L245: pub fn load() -> Self`
- `L252: pub fn save(&self) -> Result<(), String>`
- `L264: pub fn execute_import(profile: &DetectedProfile, mode: ImportMode, destination_root: &Path, ) -> Result<ImportRecord, String>`

---

## `src/keys.rs`

Gestión de `prod.keys` y `title.keys` propios: descubrimiento de directorios, importación, sincronización con `core/lichii/keys`, detección de contenedores cifrados y diagnóstico de arranque.

### Constantes y estáticos

- `L11: pub const KEY_FILES: [&str; 2] = ["prod.keys", "title.keys"]`

### Funciones y métodos

- `L14: pub fn owned_keys_dir() -> PathBuf`
- `L27: pub fn key_status() -> (bool, bool)`
- `L33: pub fn ensure_key_dirs()`
- `L40: pub fn discover_key_dirs() -> Vec<PathBuf>`
- `L72: pub fn import_keys_from(src: &Path) -> Result<usize, String>`
- `L100: pub fn sync_keys_to_core() -> (bool, bool)`
- `L119: pub fn encrypted_container_needs_keys(path: &Path) -> bool`
- `L150: pub fn launch_diagnostic(path: &Path) -> Option<String>`

---

## `src/lib.rs`

Declaración pública de los 19 módulos de dominio y de la capa `ui`.

### Módulos

- `L4: pub mod amiibo`
- `L5: pub mod artwork`
- `L6: pub mod audio`
- `L7: pub mod banner`
- `L8: pub mod benchmark`
- `L9: pub mod config`
- `L10: pub mod core_bridge`
- `L11: pub mod emulation`
- `L12: pub mod frameskip`
- `L13: pub mod html_wallpaper`
- `L14: pub mod icons`
- `L15: pub mod import`
- `L16: pub mod keys`
- `L17: pub mod library`
- `L18: pub mod mod_store`
- `L19: pub mod options`
- `L20: pub mod theme`
- `L21: pub mod ui`
- `L22: pub mod updater`
- `L23: pub mod wallpaper`

---

## `src/library.rs`

Escáner de biblioteca (NSP, XCI, NRO, NCA, NUP), resolución de `title_id` desde nombres de guardados, detección de addons y selección de carátulas verticales y banners anchos.

### Tipos

- `L13: pub enum GameFormat`
- `L51: pub struct PerGameSettings`
- `L60: pub struct GameEntry`
- `L310: pub struct Library`

### Funciones y métodos

- `L23: pub fn from_ext(ext: &str) -> Self`
- `L34: pub fn label(self) -> &'static str`
- `L46: pub fn is_supported_ext(ext: &str) -> bool`
- `L77: pub fn from_path(path: &Path) -> Self`
- `L108: pub fn banner_path(&self) -> Option<PathBuf>`
- `L135: pub fn size_label(&self) -> String`
- `L198: pub fn resolve_title_id_from_saves(stem: &str) -> Option<String>`
- `L289: pub fn cover_is_valid(path: &Option<PathBuf>) -> bool`
- `L294: pub fn find_cover_for_title(title_id: &str, title: &str) -> Option<PathBuf>`
- `L305: pub fn is_wide_art_path(path: &Path) -> bool`
- `L316: pub fn file() -> PathBuf`
- `L320: pub fn load() -> Self`
- `L338: pub fn save(&self) -> Result<(), String>`
- `L348: pub fn scan_roots(&mut self, roots: &[PathBuf]) -> usize`
- `L396: pub fn add_file(&mut self, path: PathBuf) -> bool`
- `L413: pub fn scan_addons(&mut self)`

---

## `src/mod_store.rs`

Catálogo del Mod Store e instalación atómica de ZIP con SHA256, límites de tamaño y entradas, saneamiento contra *path traversal*, activación global o por `title_id` y rutas efectivas.

### Tipos

- `L16: pub enum ModCategory`
- `L41: pub struct CatalogEntry`
- `L56: pub struct ModCatalog`
- `L89: pub struct InstalledMod`
- `L104: pub struct ModStoreState`
- `L152: pub struct ModStore`

### Funciones y métodos

- `L27: pub fn label(self) -> &'static str`
- `L67: pub fn bundled() -> Self`
- `L75: pub fn from_file(path: &Path) -> Result<Self, String>`
- `L80: pub fn entries_for(&self, title_id: &str) -> Vec<&CatalogEntry>`
- `L109: pub fn file(mods_dir: &Path) -> PathBuf`
- `L113: pub fn load(mods_dir: &Path) -> Self`
- `L120: pub fn save(&self, mods_dir: &Path) -> Result<(), String>`
- `L127: pub fn active_for(&self, title_id: &str) -> Vec<&InstalledMod>`
- `L134: pub fn toggle(&mut self, index: usize)`
- `L140: pub fn toggle_for_title(&mut self, index: usize, title_id: &str)`
- `L160: pub fn new(mods_dir: PathBuf) -> Self`
- `L170: pub fn error(&self) -> Option<&str>`
- `L174: pub fn save(&self) -> Result<(), String>`
- `L178: pub fn replace_catalog(&mut self, catalog: ModCatalog)`
- `L184: pub fn install_zip(&mut self, archive_path: &Path, entry: Option<&CatalogEntry>, ) -> Result<InstalledMod, String>`
- `L319: pub fn uninstall(&mut self, index: usize) -> Result<(), String>`
- `L333: pub fn effective_paths(&self, title_id: &str) -> Vec<PathBuf>`

---

## `src/options.rs`

Catálogo de 14 secciones INI (`UI` con `applies_to_core = false`), 289 especificaciones globales y 9 por jugador para los jugadores 0–9, con tipos, rangos, enumeraciones canónicas, lectura del INI efectivo y escritura con `clave\default=false`.

### Constantes y estáticos

- `L12: pub const AUDIO_ENGINES: &[&str] = &["Auto", "Cubeb", "SDL3", "Null"]`
- `L13: pub const AUDIO_CANONICAL: &[&str] = &["auto", "cubeb", "sdl3", "null"]`
- `L14: pub const RESOLUTION: &[&str] = &["0.25x", "0.5x", "0.75x", "1x", "1.25x", "1.5x", "2x", "3x", "4x", "5x", "6x", "7x", "8x", ]`
- `L17: pub const SCALING_FILTER: &[&str] = &["Más cercano", "Bilineal", "Bicúbico", "Gaussiano", "Lanczos", "ScaleForce", "FSR", "Área", "Tangente cero", "B-Spline", "Mitchell", "Spline1", "MMPX", "SGSR", "SGSR Edge", "FSR 3", ]`
- `L21: pub const VSYNC: &[&str] = &["Inmediato", "Mailbox", "FIFO", "FIFO relajado"]`
- `L22: pub const ASPECT: &[&str] = &["16:9", "4:3", "21:9", "16:10", "Estirar"]`
- `L23: pub const BACKEND: &[&str] = &["OpenGL GLSL", "Vulkan", "Null", "OpenGL GLASM", "OpenGL SPIRV"]`
- `L24: pub const FULLSCREEN: &[&str] = &["Sin bordes", "Exclusiva"]`
- `L25: pub const FRAME_PACING: &[&str] = &["Automático", "30 FPS", "60 FPS", "90 FPS", "120 FPS"]`
- `L26: pub const VRAM_MODE: &[&str] = &["Conservador", "Agresivo"]`
- `L27: pub const GPU_ACCURACY: &[&str] = &["Baja", "Alta"]`
- `L28: pub const DMA_ACCURACY: &[&str] = &["Predeterminado", "Seguro", "Inseguro"]`
- `L29: pub const FENCE_BEHAVIOR: &[&str] = &["Predeterminado", "Inmediato", "Equilibrado", "Preciso"]`
- `L30: pub const COMPUTE_MARK: &[&str] = &["Automático", "Completo"]`
- `L31: pub const ASTC_DECODE: &[&str] = &["CPU", "GPU", "CPU asíncrona"]`
- `L32: pub const ASTC_RECOMPRESSION: &[&str] = &["Sin comprimir", "BC1", "BC3"]`
- `L33: pub const ASYNC_DRAWS: &[&str] = &["Esperar", "Acotado", "Omitir"]`
- `L34: pub const PRECACHE: &[&str] = &["Desactivado", "Preguntar", "Siempre"]`
- `L35: pub const UNSWIZZLE: &[&str] = &["Muy bajo", "Bajo", "Normal", "Medio", "Alto"]`
- `L36: pub const DYN_STATE: &[&str] = &["Desactivado", "EDS1", "EDS2", "EDS3"]`
- `L37: pub const MESH_SHADERS: &[&str] = &["Automático", "Nativo", "Compute"]`
- `L38: pub const HDR_MODE: &[&str] = &["Desactivado", "Activado", "Automático"]`
- `L39: pub const HDR_SWAPCHAIN: &[&str] = &["HDR10", "scrGB"]`
- `L40: pub const NVDEC: &[&str] = &["Desactivado", "CPU", "GPU"]`
- `L41: pub const DLSS_QUALITY: &[&str] = &["Automática", "Nativa", "Calidad", "Equilibrada", "Rendimiento", "Ultra rendimiento"]`
- `L42: pub const DLSS_PRESET: &[&str] = &["M", "NVIDIA", "E", "F", "J", "K", "L"]`
- `L43: pub const FRAME_GEN_TYPE: &[&str] = &["LSFG", "Flujo óptico", "NVIDIA DLSS-G", "FlyHigh"]`
- `L44: pub const AA: &[&str] = &["Ninguno", "FXAA", "SMAA"]`
- `L45: pub const OOT_AA: &[&str] = &["Del juego", "Sin nitidez"]`
- `L46: pub const ANISOTROPY: &[&str] = &["Automático", "Predeterminado", "2x", "4x", "8x", "16x"]`
- `L47: pub const CPU_BACKEND: &[&str] = &["Dynarmic", "NCE", "Hypervisor"]`
- `L48: pub const CPU_ACCURACY: &[&str] = &["Automática", "Precisa", "Insegura", "Paranoica", "Depuración"]`
- `L49: pub const MEMORY_LAYOUT: &[&str] = &["4 GB", "6 GB", "8 GB", "10 GB", "12 GB"]`
- `L50: pub const APPLET_MODE: &[&str] = &["HLE", "LLE", "Desactivado"]`
- `L51: pub const GPU_LOG_LEVEL: &[&str] = &["Desactivado", "Errores", "Estándar", "Detallado", "Todo"]`
- `L52: pub const IR_DEVICE: &[&str] = &["auto"]`
- `L53: pub const IR_CANONICAL: &[&str] = &["auto"]`
- `L54: pub const TOUCH_MAP: &[&str] = &["Predeterminado", "Izquierda", "Derecha", "Ambas"]`
- `L55: pub const TIMEZONE: &[&str] = &["Automático", "Predeterminado", "CET", "CST6CDT", "Cuba", "EET", "Egipto", "Eire", "EST", "EST5EDT", "GB", "GB-Eire", "GMT", "GMT+0", "GMT-0", "GMT0", "Greenwich", "Hongkong", "HST", "Islandia", "Irán", "Israel", "Jamaica", "Japón", "Kwajalein", "Libia", "MET", "MST", "MST7MDT", "Navajo", "NZ", "NZ-CHAT", "Polonia", "Portugal", "PRC", "PST8PDT", "ROC", "ROK", "Singapur", "Turquía", "UCT", "Universal", "UTC", "W-SU", "WET", "Zulu", ]`
- `L62: pub const LANGUAGE: &[&str] = &["Japonés", "Inglés (EE. UU.)", "Francés", "Alemán", "Italiano", "Español", "Chino", "Coreano", "Neerlandés", "Portugués", "Ruso", "Chino (Taiwán)", "Inglés (Reino Unido)", "Francés (Canadá)", "Español (Latinoamérica)", "Chino simplificado", "Chino tradicional", "Portugués (Brasil)", "Polaco", "Tailandés", ]`
- `L68: pub const REGION: &[&str] = &["Japón", "EE. UU.", "Europa", "Australia", "China", "Corea", "Taiwán"]`
- `L69: pub const CONFIRM_STOP: &[&str] = &["Siempre", "Según el juego", "Nunca"]`
- `L70: pub const UPDATE_CHANNEL: &[&str] = &["Estable", "Prueba"]`

### Tipos

- `L73: pub enum OptionKind`
- `L88: pub struct OptionSpec`
- `L98: pub struct OptionGroup`

### Funciones y métodos

- `L82: pub fn en(labels: &'static [&'static str]) -> Self`
- `L106: pub fn opt_key(section: &str, key: &str) -> String`
- `L150: pub fn catalog() -> Vec<OptionGroup>`
- `L489: pub fn player_options(player: usize) -> Vec<OptionSpec>`
- `L525: pub fn read_effective(lines: &[String]) -> HashMap<String, String>`
- `L548: pub fn apply_options(lines: &mut Vec<String>, values: &HashMap<String, String>) -> usize`
- `L561: pub fn display_value(kind: OptionKind, raw: &str) -> String`
- `L580: pub fn normalise_enum(canonical: &[&str], raw: &str) -> String`

---

## `src/theme.rs`

Paletas boscosas de 11 slots RGB, 6 presets, interpolación y aplicación de estilo egui; presets de wallpaper y editor de color.

### Constantes y estáticos

- `L11: pub const fn color(self) -> egui::Color32`
- `L15: pub const fn alpha(self, a: u8) -> egui::Color32`

### Tipos

- `L8: pub struct Rgb(pub u8, pub u8, pub u8)`
- `L21: pub struct Palette`
- `L463: pub struct WallpaperPreset`
- `L477: pub struct WallpaperChoice`

### Funciones y métodos

- `L36: pub fn presets() -> Vec<Palette>`
- `L158: pub fn default_pine() -> Self`
- `L162: pub fn default_forest() -> Self`
- `L167: pub fn pokemon_presets() -> Vec<WallpaperPreset>`
- `L294: pub fn from_image(path: &Path) -> Option<Palette>`
- `L359: pub fn lerp(&self, other: &Palette, t: f32) -> Palette`
- `L381: pub fn join(&self, other: &Palette) -> Palette`
- `L397: pub fn apply(&self, ctx: &egui::Context)`
- `L470: pub fn path(&self) -> PathBuf`
- `L486: pub fn user_dir() -> PathBuf`
- `L490: pub fn builtins() -> Vec<Self>`
- `L503: pub fn load_user() -> Vec<Self>`
- `L531: pub fn all(user: &[Self]) -> Vec<Self>`
- `L540: pub fn pokemon_asset_path(file: &str) -> PathBuf`
- `L570: pub fn rgb_field(ui: &mut egui::Ui, label: &str, value: &mut Rgb) -> bool`

---

## `src/ui/advanced_graphics.rs`

Vista *Gráficos avanzados*: frame-skip, escalado, upscaler, generación de fotogramas, VSync, HDR, Fastmem, *GPU thread split* y *NX2 boost*.

### Funciones y métodos

- `L11: pub fn draw_advanced_graphics(&mut self, ui: &mut egui::Ui)`

---

## `src/ui/amiibo_view.rs`

Vista *Amiibo*: bóveda, generación de ID aleatorio, montaje, formateo con copia y restauración.

### Funciones y métodos

- `L10: pub fn draw_amiibo(&mut self, ui: &mut egui::Ui)`

---

## `src/ui/appearance_view.rs`

Vista *Colores y fondos*: editor RGB de 11 slots, selección de paleta, parámetros de fondo y control de banners.

### Funciones y métodos

- `L12: pub fn draw_appearance(&mut self, ui: &mut egui::Ui)`

---

## `src/ui/benchmark_view.rs`

Vista *Benchmark*: lanzamiento de perfilado, sondeo asíncrono y exportación de resultados.

### Tipos

- `L10: pub type BenchmarkJob = Arc<Mutex<Option<Result<BenchmarkComparison, String>>>>`

### Funciones y métodos

- `L13: pub fn draw_benchmark(&mut self, ui: &mut egui::Ui)`
- `L165: pub fn poll_benchmark(&mut self)`

---

## `src/ui/game_artwork_view.rs`

Modal *Arte del juego*: fuentes en línea, búsqueda automática por ID, categorías, descarga, reescalado y aplicación de arte.

### Tipos

- `L22: pub enum OnlineSource`
- `L38: pub struct ArtworkTarget`
- `L44: pub struct ArtworkDialogState`

### Funciones y métodos

- `L61: pub fn open_for(&mut self, target: ArtworkTarget)`
- `L74: pub fn close(&mut self)`
- `L81: pub fn open_game_artwork(&mut self, idx: usize)`
- `L105: pub fn poll_artwork_worker(&mut self)`
- `L216: pub fn draw_game_artwork_modal(&mut self, ctx: &egui::Context)`

---

## `src/ui/game_bar.rs`

Geometría DPI-aware de las ventanas de menú y barra, alternancia de pantalla completa, retorno a la biblioteca y barra superior integrada sobre la partida.

### Funciones y métodos

- `L13: pub fn menu_viewport_size() -> [f32; 2]`
- `L45: pub fn sync_bar_viewport(&mut self)`
- `L78: pub fn sync_menu_viewport(&mut self)`
- `L102: pub fn toggle_game_fullscreen(&mut self)`
- `L110: pub fn return_to_menu(&mut self, tab: Option<AppTab>)`
- `L127: pub fn draw_game_bar(&mut self, ui: &mut egui::Ui)`

---

## `src/ui/import_view.rs`

Vista *Importar perfil* y asistente modal con recuperación de importaciones interrumpidas.

### Funciones y métodos

- `L10: pub fn draw_import(&mut self, ui: &mut egui::Ui)`
- `L122: pub fn draw_import_wizard(&mut self, ctx: &egui::Context)`

---

## `src/ui/library_view.rs`

Vista Biblioteca: cuadrícula 2:3, lista, menú contextual, panel de detalles y apertura de carpetas.

### Funciones y métodos

- `L11: pub fn draw_library(&mut self, ui: &mut egui::Ui)`
- `L442: pub fn open_in_explorer(path: &std::path::Path) -> Result<(), String>`

---

## `src/ui/logs_view.rs`

Vista *Registros y sesión*: telemetría en vivo, log filtrable y editor de informe de compatibilidad.

### Funciones y métodos

- `L9: pub fn draw_logs(&mut self, ui: &mut egui::Ui)`
- `L115: pub fn draw_report_editor(&mut self, ctx: &egui::Context)`

---

## `src/ui/menu_bar.rs`

Barra de menús de cinco entradas, toolbar, barra lateral, barra de estado y diálogos de añadido y reescaneo de juegos.

### Funciones y métodos

- `L11: pub fn draw_menu_bar(&mut self, root: &mut egui::Ui)`
- `L288: pub fn draw_sidebar(&mut self, ui: &mut egui::Ui)`
- `L410: pub fn draw_status_bar(&mut self, root: &mut egui::Ui)`
- `L445: pub fn add_games_dialog(&mut self)`
- `L459: pub fn rescan_library(&mut self)`
- `L465: pub fn restore_pine_theme(&mut self)`

---

## `src/ui/mod.rs`

Estado global `RomaslatorApp`, enumeraciones de navegación, arranque y parada de sesión, ajustes en caliente de audio y frame-skip, guardado diferido e implementación de `eframe::App`.

### Módulos

- `L4: pub mod advanced_graphics`
- `L5: pub mod appearance_view`
- `L6: pub mod benchmark_view`
- `L7: pub mod game_bar`
- `L8: pub mod game_artwork_view`
- `L9: pub mod import_view`
- `L10: pub mod library_view`
- `L11: pub mod amiibo_view`
- `L12: pub mod logs_view`
- `L13: pub mod menu_bar`
- `L14: pub mod mod_store_view`
- `L15: pub mod options_view`
- `L16: pub mod system_dialogs`
- `L17: pub mod system_view`

### Constantes y estáticos

- `L72: pub const OPTION_TABS: [AppTab; 9] = [AppTab::Options, AppTab::Amiibo, AppTab::AdvancedGraphics, AppTab::Appearance, AppTab::ModStore, AppTab::System, AppTab::Import, AppTab::Logs, AppTab::Benchmark, ]`

### Tipos

- `L36: pub enum AppTab`
- `L50: pub enum LibraryFilter`
- `L57: pub enum LibraryView`
- `L105: pub struct RomaslatorApp`

### Funciones y métodos

- `L63: pub fn label(self) -> &'static str`
- `L85: pub fn label(self) -> &'static str`
- `L100: pub fn option_index(self) -> Option<usize>`
- `L176: pub fn new(cc: &eframe::CreationContext<'_>, config_path: Option<std::path::PathBuf>) -> Self`
- `L294: pub fn push_log(&mut self, line: LogLine)`
- `L305: pub fn apply_live_audio(&mut self)`
- `L337: pub fn apply_live_frameskip(&mut self)`
- `L364: pub fn toggle_audio_mute(&mut self)`
- `L377: pub fn adjust_audio(&mut self, percent: i32)`
- `L387: pub fn refresh_audio_devices(&mut self)`
- `L391: pub fn mark_dirty(&mut self)`
- `L395: pub fn save_now(&mut self)`
- `L406: pub fn active_palette(&self) -> &Palette`
- `L410: pub fn apply_theme(&self, ctx: &egui::Context)`
- `L435: pub fn tint_color(&self, c: egui::Color32, alpha: u8) -> egui::Color32`
- `L441: pub fn rgb_from_color(c: egui::Color32) -> Rgb`
- `L445: pub fn filtered_games(&self) -> Vec<usize>`
- `L477: pub fn refresh_selected_banner(&mut self)`
- `L485: pub fn launch_selected(&mut self)`
- `L612: pub fn stop_session(&mut self)`
- `L622: pub fn header_card(&self, ui: &mut egui::Ui, title: &str, subtitle: &str)`
- `L626: pub fn header_card_static(ui: &mut egui::Ui, p: &crate::theme::Palette, title: &str, subtitle: &str)`
- `L640: pub fn section_title(&self, ui: &mut egui::Ui, title: &str)`
- `L644: pub fn section_title_static(ui: &mut egui::Ui, p: &crate::theme::Palette, title: &str)`
- `L650: pub fn go_back(&mut self)`
- `L669: pub fn cycle_option(&mut self, delta: isize)`
- `L678: pub fn draw_options_nav(&mut self, ui: &mut egui::Ui)`

---

## `src/ui/mod_store_view.rs`

Vista *Mod Store*: carga del catálogo, filtros, instalación, activación por título y desinstalación.

### Funciones y métodos

- `L7: pub fn draw_mod_store(&mut self, ui: &mut egui::Ui)`

---

## `src/ui/options_view.rs`

Vista *Opciones del emulador*: navegación por 14 secciones, buscador, widgets tipados y pestaña Jugadores 0–9.

### Funciones y métodos

- `L12: pub fn draw_options(&mut self, ui: &mut egui::Ui)`

---

## `src/ui/system_dialogs.rs`

Diálogos de *Claves del sistema* y *Buscar actualizaciones…*, con sondeo de eventos del actualizador.

### Funciones y métodos

- `L11: pub fn start_update_check(&mut self)`
- `L25: pub fn start_update_install(&mut self, info: UpdateInfo)`
- `L38: pub fn poll_update_events(&mut self, ctx: &egui::Context)`
- `L76: pub fn draw_keys_dialog(&mut self, ctx: &egui::Context)`
- `L163: pub fn draw_updater_dialog(&mut self, ctx: &egui::Context)`

---

## `src/ui/system_view.rs`

Vista *Sistema y controles*: consola, región, idioma, controles, audio, rutas, firmware/claves y ranuras de estado.

### Funciones y métodos

- `L10: pub fn draw_system(&mut self, ui: &mut egui::Ui)`

---

## `src/updater.rs`

Comprobación de `/releases/latest` en GitHub, comparación semver y descarga/aplicación del ZIP portable con límites de tamaño y helper temporal.

### Tipos

- `L18: pub struct UpdateInfo`
- `L28: pub enum UpdateCheck`
- `L34: pub enum UpdateEvent`

### Funciones y métodos

- `L56: pub fn version_is_newer(remote: &str, current: &str) -> bool`
- `L90: pub fn check_latest() -> Result<UpdateCheck, String>`
- `L182: pub fn apply_update(info: &UpdateInfo) -> Result<String, String>`

---

## `src/wallpaper.rs`

Motor de fondos: Pino Mate uniforme, bosque procedimental a 4 Hz, imagen, GIF animado y banner del juego en `Order::Background`, con ajustes completos y caché invalidada por `mtime`.

### Constantes y estáticos

- `L21: pub const PINE_RGB: [u8; 3] = [25, 56, 38]`

### Tipos

- `L24: pub enum WallpaperKind`
- `L49: pub enum WallpaperFit`
- `L68: pub struct WallpaperAdjust`
- `L103: pub struct WallpaperConfig`
- `L124: pub struct WallpaperEngine`

### Funciones y métodos

- `L35: pub fn label(self) -> &'static str`
- `L57: pub fn label(self) -> &'static str`
- `L120: pub fn render_pine(w: u32, h: u32) -> RgbaImage`
- `L149: pub fn new() -> Self`
- `L169: pub fn error(&self) -> Option<&str>`
- `L173: pub fn is_transitioning(&self) -> bool`
- `L177: pub fn invalidate(&mut self)`
- `L185: pub fn paint(&mut self, ctx: &egui::Context, rect: egui::Rect, cfg: &WallpaperConfig, dt: f32, pointer: Option<egui::Vec2>, )`
- `L351: pub fn select_banner(&mut self, path: Option<PathBuf>)`
- `L357: pub fn paint_banner_window(&mut self, ctx: &egui::Context, rect: egui::Rect, cfg: &WallpaperConfig, dt: f32, )`
- `L558: pub fn render_forest(w: u32, h: u32, time: f32) -> RgbaImage`

---

## Resumen de verificación

| Magnitud | Valor |
|---|---|
| Archivos `.rs`documentados | 36 |
| Pruebas unitarias `#[test]` | 56 |
| Secciones del catálogo de opciones | 14 |
| Especificaciones globales / por jugador | 289 / 9 |
| Iconos vectoriales | 54 |
