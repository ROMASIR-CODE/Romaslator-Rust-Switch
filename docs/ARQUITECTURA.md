# Arquitectura de Romaslator

**Versión documentada:** 1.0.5 · **Plataforma objetivo:** Windows x64 · **Edición:** Rust 2021

Este documento describe la estructura en capas, la secuencia de arranque, los flujos de ejecución por frame, el ciclo de vida de la sesión de emulación, el modelo de persistencia y los límites de seguridad operativa de Romaslator. Las cifras y contratos se corresponden con los 36 módulos Rust del repositorio (16 995 líneas, 56 pruebas unitarias).

---

## 1. Modelo de proceso y alcance

Romaslator es un **frontend de emulación**, no un emulador autónomo. La ejecución de Switch 1 / Switch 2 se delega a un binario externo configurable, referido en adelante como *núcleo*, que se invoca con `-c <ini> -g <juego>` y se aísla del resto del sistema mediante la variable de entorno `EDEN_APPDATA_ROAMING`.

Existen dos procesos diferenciados con responsabilidades estrictamente separadas:

| Proceso | Responsabilidad | Mecanismo de control |
|---|---|---|
| `romaslator.exe` | Interfaz, biblioteca, configuración, arte, mods, claves, actualizador, telemetría y gobernanza de ventana | `eframe::App::logic` y `eframe::App::ui` |
| Núcleo externo | Emulación de CPU/GPU, renderer Vulkan, audio del juego y estado de ejecución | INI generado (`cache/romaslator-core.ini`), CLI, Win32 (`HWND`) y sesión WASAPI del PID |

La comunicación entre ambos procesos no emplea IPC bidireccional: se realiza mediante **ficheros de configuración y log** (INI de entrada, `core/lichii/log/eden_log.txt` de salida), **geometría de ventanas Win32** y **control de volumen de sesión WASAPI**. Esta decisión evita acoplar el frontend a una versión concreta del núcleo.

---

## 2. Capas y dirección de dependencias

```text
+-----------------------------------------------------------------------------+
| BINARIO  src/main.rs                                                        |
|   CliArgs::parse -> tracing_subscriber -> IconData -> eframe::run_native     |
|   Arranque directo de juego por argumento posicional o -g                   |
+-----------------------------------------------------------------------------+
                                      |
                                      v
+-----------------------------------------------------------------------------+
| CAPA DE PRESENTACION  src/ui/*  (16 archivos; RomaslatorApp: eframe::App)   |
|   logic(dt): sesion, repaints, hotkeys, sincronizacion de ventana, workers   |
|   ui(): apply_theme -> wallpaper -> banner -> menu_bar/sidebar -> vistas     |
|   game_bar: barra superior integrada sobre la ventana incrustada del nucleo  |
+-----------------------------------------------------------------------------+
                                      |
                                      v
+-----------------------------------------------------------------------------+
| CAPA DE DOMINIO  src/lib.rs expone 19 modulos publicos                      |
|   config  core_bridge  emulation  options  keys  updater  artwork  banner    |
|   library  import  mod_store  amiibo  frameskip  audio  benchmark           |
|   theme  wallpaper  html_wallpaper  icons                                   |
+-----------------------------------------------------------------------------+
                                      |
                                      v
+-----------------------------------------------------------------------------+
| FRONTERA DE PROCESO Y SISTEMA                                               |
|   cache/romaslator-core.ini  ->  nucleo (-c ini -g juego, CREATE_NO_WINDOW)  |
|   core/lichii/log/eden_log.txt -> watch_logged_title_id                      |
|   Win32: EnumWindows / SetParent / SetWindowPos / SetWindowsHookExW          |
|   WinHTTP: nlib / Steam / SteamGridDB / GitHub Releases                      |
|   WASAPI (ole32): volumen y silencio en vivo por PID del nucleo             |
+-----------------------------------------------------------------------------+
```

La dirección de dependencias es **acíclica**: `src/ui/*` depende de los módulos de dominio; ningún módulo de dominio importa `ui`. `config` actúa como raíz de estado compartido y define `config_dir()`, `data_dir()` y la estructura `AppConfig`, de la que derivan el resto de subsistemas.

---

## 3. Secuencia de arranque

1. **Entrada del ejecutable.** `src/main.rs` declara `#![windows_subsystem = "windows"]` para suprimir la consola. `CliArgs::parse()` y `attach_console()` atienden `-h`/`--help` y `-v`/`--version` antes de abrir cualquier ventana.
2. **Trazas.** Se inicializa `tracing_subscriber` con el filtro de `-x <filtro>` o, en su defecto, `romaslator=info,warn`.
3. **Identidad visual.** `assets/romaslator_256.png` se embebe mediante `include_bytes!` y se convierte en `egui::IconData`; ante un fallo de decodificación se emplea un píxel verde como respaldo. `build.rs` genera los recursos Win32 del ejecutable con `winresource`.
4. **Ventana raíz.** `eframe::NativeOptions` configura el icono y `menu_viewport_size()`, calculado a partir del DPI del sistema y del área de trabajo (`GetMonitorInfoW` / `SM_CXWORKAREA`), con un mínimo de 720×480 puntos lógicos. La ventana principal arranca borderless sin cubrir la barra de tareas.
5. **Estado persistente.** `RomaslatorApp::new` aplica `--config` mediante `set_config_override`, carga `AppConfig` (con respaldo `.json.bak` si el archivo está corrupto), crea los directorios de datos, resuelve `config_dir()` evitando puntos de reparse y sincroniza `AppConfig::sync_core_options` con el INI efectivo del núcleo.
6. **Migración y catálogos.** `import::migrate_legacy_data_once()` transfiere los datos heredados una sola vez y sella la operación con `config_dir()/legacy_data_migrated`. Se cargan `Library` (escaneo de `library_roots`), `ModStore` (catálogo integrado o importado) e `ImportState` (con recuperación de importaciones interrumpidas).
7. **Arranque directo opcional.** Si se indicó un juego por línea de comandos, `Library::add_file` lo indexa y `RomaslatorApp::launch_selected` inicia la sesión sin pasar por la biblioteca interactiva.

---

## 4. Flujo de datos por frame (`eframe::App::logic`)

El bucle `logic(dt)` ejecuta, en orden, las siguientes operaciones:

1. **Acotación temporal.** `dt` se limita al intervalo `[0.001, 0.25]` s antes de propagarse a animaciones y filtros.
2. **Sesión activa.** Si existe `EmulationSession` en estado `Running`, se invoca `poll_core()` y `session.tick(frame_ms)`: `poll_core` comprueba `try_wait()` y, tras el margen de arranque (3 s), `core_window_alive(pid)`; si la ventana visible del juego desaparece durante 450 ms, `stop()` termina únicamente el PID del núcleo propio y se limpia `EMBEDDED_CORE`, evitando que quede un emulador invisible.
   - En modo barra de juego, `frame_ms` se deriva de `LAST_CORE_FPS` (`1000 / fps`), cargado atómicamente desde `retitle_core_window`; fuera de ese modo se usa `raw_dt_ms`.
   - `session.tick` delega en `AdaptiveFrameSkip::on_frame` con el `FrameSkipConfig` reconstruido por `SettingsBridge` desde `CoreSettings`.
   - La cadencia de repintado es de 66 ms durante los primeros 4 s, 100 ms con barra visible, 250 ms con barra oculta y 16 ms en el menú principal.
3. **Sincronización de ventana.** `sync_game_window()` recalcula el desplazamiento de la barra (`set_bar_offset_px`) y llama a `embed_core_window(pid, "Romaslator — <título>")`, que localiza y coloca la ventana del núcleo con `SetWindowPos(..., SWP_NOACTIVATE | SWP_NOZORDER)`. El rectángulo resultante se conserva en `self.game_rect`.
4. **Aplicación diferida de audio.** Si hay un plazo `audio_apply_deadline` activo, `audio::set_process_volume(pid, volumen, silencio)` reintenta sobre la sesión WASAPI del núcleo hasta que la sesión de audio esté disponible.
5. **Trabajadores asíncronos.** Se atienden `poll_benchmark()`, `poll_title_id_discovery(ctx)` y `poll_artwork_worker()`, que aplican resultados sin bloquear el hilo de interfaz.
6. **Atajos globales.** `F11Watcher` reparte `F11` (pantalla completa), `Ctrl+F11` (barra), `Esc`/`Ctrl+Q` (volver al menú), `Ctrl+M` (silencio) y `Ctrl+-`/`Ctrl++` (volumen). El hook global permanece operativo aunque el juego posea el foco del teclado.
7. **Repintados de fondo y guardado.** Con `Pine` no se solicitan repaints adicionales; con GIF o bosque procedimental se solicita según el retardo del fotograma o a 4 Hz. El tiempo jugado se persiste cada 30 s; el estado sucio (`needs_save`) se guarda tras 2 s de inactividad (`save_now()`).

---

## 5. Flujo de dibujo (`eframe::App::ui`)

1. `apply_theme` aplica la paleta activa y el estilo egui compacto (pastillas de 32 px, radio de tarjetas configurable).
2. `WallpaperEngine::paint` dibuja en `LayerId::background()` sobre `ctx.content_rect()`, con UV derivados de zoom, offset, paralaje del puntero y modo de ajuste; la caché por ruta y `mtime` evita reconstruir texturas.
3. `refresh_selected_banner` resuelve `GameEntry::banner_path()` al cambiar la selección y llama a `BannerEngine::select_path`, que fija `preferred_path`, desactiva la rotación automática y aplica un crossfade. `paint_banner_window` dibuja en `Order::Background` dentro de la banda reservada: sobre el wallpaper y por debajo de menús, paneles, popups y modales.
4. `draw_menu_bar` (5 menús, toolbar, FPS y acciones vectoriales), `draw_sidebar` y `draw_status_bar` componen la estructura fija. En modo juego, `draw_game_bar` pinta la barra superior compacta sobre la ventana incrustada.
5. `CentralPanel::no_frame().show` despacha a una de las 11 vistas registradas en `AppTab`.
6. Los modales (*Arte del juego*, asistente de importación, *Claves del sistema*, actualizador y editor de informe de compatibilidad) se presentan en `Order::Foreground`.

---

## 6. Ciclo de vida de la sesión de emulación

### 6.1. Construcción de ajustes

`CoreSettings::from_config(game, cfg, mod_paths)` agrega, en orden de precedencia:

1. Valores globales de `AppConfig` (`GraphicsConfig`, `SystemConfig`, modo de consola, audio).
2.Overrides por título (`PerGameSettings` y `config/custom/<TITLE_ID>.ini`).
3. Rutas efectivas de mods (`ModStore::effective_paths`) y jerarquía `load/<TITLE_ID>`.
4. Estado de Amiibo montado y parámetros de línea de comandos (`CliArgs`).

`keys::sync_keys_to_core()` sincroniza `prod.keys` y `title.keys` propios hacia `core/lichii/keys` antes del arranque.

### 6.2. Generación del INI efectivo

`core_bridge::write_core_config(settings)` construye `cache/romaslator-core.ini`:

- Parte de `base_config_lines()`, saneando cualquier ruta heredada con `sanitize_legacy_paths()` hacia `config_dir()`.
- Aplica los valores derivados de `CoreSettings` (renderer, resolución, CPU, Fastmem, cachés, región, idioma, Amiibo, mods).
- Fusiona las 14 secciones del catálogo (`options::apply_options`) y los overrides por título, marcando cada clave modificada con `clave\\default=false`.
- Fija `fullscreen_mode=0` y `[UI] fullscreen=false` para impedir que el núcleo reafirme su geometría al cambiar `GWL_STYLE`.
- Aplica al final `apply_audio_settings` (`output_engine=1` Cubeb/WASAPI, `output_device=auto`, volumen del perfil, `audio_muted=false`, `muteWhenInBackground=false`), `apply_frameskip_settings` y `apply_brand_settings`, de modo que ningún perfil importado pueda silenciar el juego ni reintroducir marcas ajenas.

### 6.3. Arranque, incrustación y retilado

`core_bridge::launch_core` resuelve el núcleo mediante `find_core` (configuración explícita, `ROMASLATOR_CORE`, ejecutable junto a la aplicación, rutas de `C:\Games\Switch` y directorios de programa); `prepare_core_executable` lo replica en `config_dir()/core/bin/romaslator-core.exe` junto con `qt.conf` y `plugins/`, preservando `VS_FIXEDFILEINFO` y reescribiendo `VS_VERSION_INFO` a Romaslator mediante `BeginUpdateResourceW`/`UpdateResourceW`/`EndUpdateResourceW`. A continuación fija `EDEN_APPDATA_ROAMING = config_dir()/core`, antepone el directorio del núcleo a `PATH` para resolver sus DLLs, pasa `-c <ini> -g <juego>` más `-u`/`-d` si procede y lanza el proceso con `CREATE_NO_WINDOW` y `Stdio::null()`, sin `-f`.

`BootWatcher` espera la ventana del juego y `embed_core_window` la incrusta como hijo bajo la barra compacta. `retitle_core_window` extrae los FPS del título original (`parse_caption_fps` → `LAST_CORE_FPS`) y reescribe el título a `Romaslator — <título>`, aplicando además el icono propio a las ventanas del PID.

### 6.4. Descubrimiento del `title_id` real

Los NSP cifrados sin nombre numérico se importan con un identificador sintético `CUSTOM-*`. `watch_logged_title_id(old_title_id)` abre un hilo con límite de 25 s que lee `core/lichii/log/eden_log.txt` desde el final previo al arranque, resetea el desplazamiento a cero si detecta truncado del archivo y analiza las líneas `Load: Loading ... (<16 hex>)` y `Control data for <16 hex>` mediante `parse_logged_title`. El resultado `(old_title_id, title_id, nombre)` llega por `mpsc` a `RomaslatorApp::poll_title_id_discovery`, que promueve el identificador en `Library` y dispara `ArtworkRequest::AutoById`.

### 6.5. Ajustes en caliente y finalización

- **Audio.** `RomaslatorApp::apply_live_audio` sincroniza `SystemConfig`, el INI y la sesión WASAPI del PID sin relanzar; el cambio de motor o dispositivo requiere reinicio del núcleo.
- **Frame-skip.** `apply_live_frameskip` reescribe el INI y relanza el núcleo de la sesión activa para aplicar las claves reales de ritmo.
- **Retorno y parada.** `return_to_menu` restaura la ventana principal y recarga la biblioteca; `EmulationSession::stop()` termina el proceso y su árbol (`taskkill /F /T` en Windows) y limpia los hooks registrados, sin afectar a otros procesos.

---

## 7. Motor adaptativo de frame-skip

`src/frameskip.rs` implementa un algoritmo global sin tablas por juego, alimentado por `frame_ms`:

```text
frame_ms (acotado a 0.1..=500)
  -> ventana deslizante (16..=512) + EMA (alpha = 2/(N+1))
  -> p95 recalculado cada 8 frames
  -> presupuesto = 1000 / target_fps  (+15 % si input_active)
  -> slow = ema > presupuesto + histeresis
     fast = ema < presupuesto - histeresis  o  deseado < skip_count
  -> rachas consecutive_slow / consecutive_fast -> ramp-up / ramp-down
  -> spike_boost si p95 > 1.45 * presupuesto
  -> clamp a effective_max_skip() = min(max_skip, target_fps / min_fps_floor - 1, 12)
  -> warm start desde LearnedProfile del title_id en el primer frame
  -> accumulated_ms += frame_ms ; presentar si frames_since_present > skip_count
  -> al presentar: dt_ms = accumulated_ms (compensacion) y registro de aprendizaje
```

Modos: `Off`, `Manual`, `Auto`, `AutoAggressive` y `Eco`. El aprendizaje por `title_id` admite hasta 512 entradas (`MAX_LEARNED`) y únicamente acelera la convergencia al relanzar un título ya medido.

---

## 8. Persistencia y aislamiento de rutas

| Ruta (relativa a `config_dir()` = `%LOCALAPPDATA%\romaslator`) | Productor | Formato | Estrategia |
|---|---|---|---|
| `romaslator.json` | `AppConfig::save` | JSON | `.json.tmp` + renombrado atómico; corrupto → `.json.bak` + defaults |
| `library.json` | `Library::save` | JSON | Escritura directa |
| `import_state.json` | `ImportState::save` | JSON | Historial y marca `interrupted` para recuperación |
| `mods/installed_mods.json` | `ModStoreState::save` | JSON | Escritura directa |
| `cache/romaslator-core.ini` | `core_bridge::write_core_config` | INI | Fusionado en cada arranque |
| `core/lichii/*` | Núcleo vía `EDEN_APPDATA_ROAMING` | Logs, NAND, claves, cachés | Aislado del perfil externo |
| `artwork/romaslator/{api,img,chosen}` | `artwork` | JSON / binario | Caché con TTL de 7 días |
| `amiibo/`, `amiibo/backups/`, `amiibo/mount/` | `amiibo` | NTAG215 540 B | Bóveda, copias y montaje |
| `saves/<TITLE_ID>/slot_NN.json` | `EmulationSession::save_state` | JSON | Metadatos de ranura + `learned_skip` |
| `legacy_data_migrated` | `import::migrate_legacy_data_once` | Marcador | Sello de migración única |

`config_dir()` inspecciona puntos de reparse: si `%APPDATA%\romaslator` es una unión, resuelve a `%LOCALAPPDATA%\romaslator`; si ambos presentan reparse, recurre a `romaslator_profile`. La configuración no depende de la unión heredada.

---

## 9. Límites, fail-closed y manejo de errores

Toda entrada externa se acota antes de alcanzar una llamada que pueda bloquear o fallar:

| Frontera | Límite | Comportamiento ante fallo |
|---|---|---|
| Escaneo de biblioteca | 20 000 archivos (`MAX_SCAN_FILES`) | Detiene el escaneo y conserva el índice previo |
| Respuestas JSON de arte | 4 MiB (`MAX_JSON_BYTES`) | Descarta la respuesta y usa caché o galería local |
| Imágenes de arte | 16 MiB (`MAX_IMAGE_BYTES`) | Descarta la descarga y registra el error en el worker |
| API de releases | 3 MiB (`MAX_API_BYTES`) | Aborta la comprobación sin modificar el ejecutable |
| ZIP portable de actualización | 256 MiB (`MAX_ASSET_BYTES`) | Aborta la sustitución |
| ZIP de mods | 512 MiB comprimidos, 2 GiB descomprimidos, 4 096 entradas | Extracción en `.tmp_*`; si falla SHA256 o el saneamiento, no se publica |
| GIF de fondo | 120 fotogramas | Limita la secuencia y mantiene la última textura válida |
| Texturas de fondo | 1600×1000; bosque 560×360; HTML 2048×2048 | Fallback al bosque procedural o a `Pine` |
| Registro de sesión | 2 000 líneas | Recorta las 500 más antiguas |
| Tiempos de frame | `dt` ∈ [0.001, 0.25] s; `frame_ms` ∈ [0.1, 500] ms | Acota antes de alimentar EMA y p95 |

Las lecturas fallidas no dejan datos obsoletos: un `HWND` ausente no se reutiliza, un INI inválido no se publica y una textura corrupta no sustituye a la anterior. Si no se localiza el núcleo o falla `write_core_config`, `EmulationSession` pasa a `Error` y el evento queda registrado en el visor de logs.

---

## 10. Contratos de interfaz externa

- **WinHTTP (`src/artwork.rs`, `src/updater.rs`).** Solicitudes HTTPS sin dependencias crates adicionales. Requiere `HTTP_QUERY_FLAG_NUMBER` en `HTTP_QUERY_STATUS_CODE`; sin ese indicador el código devuelto es 0 y toda consulta en línea falla. Se admiten redirecciones y se imponen límites de cuerpo.
- **Win32 (`src/core_bridge.rs`, `src/ui/game_bar.rs`).** `EnumWindows`, `EnumChildWindows`, `GetWindowThreadProcessId`, `SetParent`, `SetWindowPos`, `GetMonitorInfoW`, `SetWindowsHookExW`, `CallNextHookEx` y `UnhookWindowsHookEx`. Los hooks se desinstalan en el orden inverso al de instalación.
- **WASAPI / COM (`src/audio.rs`).** FFI directa contra `ole32` con `IAudioSessionManager2` para ajustar volumen y silencio del PID del núcleo y enumerar dispositivos de salida, sin incorporar crates de audio.
- **eframe / egui 0.38.1.** Backend `glow`; todas las vistas implementan métodos sobre `RomaslatorApp`, sin estado global mutable fuera de los `Mutex`/`AtomicU32` explícitos (`LAST_CORE_FPS`, `CONFIG_OVERRIDE`, `BenchmarkJob`).
