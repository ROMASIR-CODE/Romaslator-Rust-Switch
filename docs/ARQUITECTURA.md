# Arquitectura de Romaslator

## Capas

```text
┌─────────────────────────────────────────────────────────────────────┐
│ binario: src/main.rs                                                │
│   CliArgs::parse → tracing → IconData → eframe::run_native           │
│   arranque directo de juego (posicional / -g)                        │
├─────────────────────────────────────────────────────────────────────┤
│ UI: src/ui/*  (RomaslatorApp implementa eframe::App)                 │
│   logic(dt) → tick de sesión, repaint, autoguardado diferido         │
│   ui()      → apply_theme → wallpaper → banner del juego →           │
│               menu_bar + sidebar → vista / barra sobre el juego      │
├─────────────────────────────────────────────────────────────────────┤
│ Núcleo de datos (src/lib.rs expone 17 módulos públicos):             │
│   config · theme · wallpaper · html_wallpaper · banner · artwork     │
│   frameskip · library · mod_store · import · emulation · options     │
│   amiibo · icons · core_bridge · benchmark                           │
├─────────────────────────────────────────────────────────────────────┤
│ Frontera de proceso (opcional):                                      │
│   cache/romaslator-core.ini → núcleo (-c ini -g juego)               │
│   o arnés integrado de ritmo/perfilado dentro de EmulationSession    │
└─────────────────────────────────────────────────────────────────────┘
```

La dirección de dependencias es acíclica: `ui` depende de los módulos núcleo; ningún módulo núcleo depende de `ui`. `config` es la raíz de estado compartido y referencia a `frameskip`, `theme` y `wallpaper`.

## Arranque

1. `main` invoca `CliArgs::parse()` y atiende `-h`/`-v` antes de abrir ventana.
2. Inicializa `tracing_subscriber` con `-x <filtro>` o `romaslator=info,warn`.
3. Decodifica `assets/romaslator_256.png` embebido en el binario como `egui::IconData`; si falla, usa un píxel verde.
4. Construye `eframe::NativeOptions` con `menu_viewport_size()` adaptada al DPI del sistema (mínimo 720×480 puntos lógicos) e icono embebido, sin consola en el arranque normal.
5. `RomaslatorApp::new` aplica `--config` mediante `set_config_override`, carga `AppConfig`, crea directorios, aplica la paleta a `egui::Context`, carga `Library` y escanea `library_roots`, abre `ModStore`, carga `ImportState` y detecta perfiles externos.
6. Si se pasó un juego por CLI, `library.add_file` lo indexa y `launch_selected` construye `EmulationSession`.

## Flujo por frame (`eframe::App::logic`)

- `dt = frame_watch.elapsed().clamp(0.001, 0.25)` → `raw_dt_ms`.
- Si hay sesión `Running`: `session.tick(raw_dt_ms)` delega en `AdaptiveFrameSkip::on_frame` con el `FrameSkipConfig` reconstruido desde `CoreSettings` (`SettingsBridge`) y solicita repintado cada 16 ms.
- Si el fondo es GIF o bosque animado: repintado a la cadencia del GIF o 250 ms (4 Hz) para el bosque; con `Pine` no se solicitan repaints.
- Si hay sesión `Running`, se acumula tiempo jugado y se persiste cada 30 s.
- Si `needs_save` y han pasado ≥2 s desde el último guardado: `save_now()` persiste config, biblioteca y estado del Mod Store.

## Flujo de dibujo (`eframe::App::ui`)

1. `apply_theme` aplica estilo visual egui compacto de la paleta activa.
2. `wallpaper_engine.paint` dibuja en `LayerId::background()` sobre `ctx.content_rect()` con UV calculados a partir de zoom, offset, paralaje y fit; el caché por `cache_key` + `mtime` evita recomputar texturas y cubre todo el viewport.
3. Si cambió `selected_game`, `refresh_selected_banner` resuelve `banner_path()` y fija `BannerEngine::select_path`; `paint_banner_window` pinta el banner del juego seleccionado en `Order::Background` dentro de la banda reservada, con crossfade, por encima del wallpaper y por debajo de menús, opciones, popups y modales.
4. `draw_menu_bar` (`egui::MenuBar` + toolbar), `draw_sidebar` y `draw_status_bar`. En modo juego, `draw_game_bar` pinta la barra superior sobre la ventana del núcleo.
5. `CentralPanel::no_frame().show` despacha a una de las 11 vistas; *Biblioteca* reserva la banda del banner y el panel de detalles fijo.
6. Ventanas modales opcionales: *Arte del juego*, asistente de importación y editor de informe de compatibilidad, todas en `Order::Foreground`.

## Flujo de frame-skip adaptativo

```text
raw_dt_ms (0.1..=500)
  → ventana deslizante (16..=512) + EMA (alpha = 2/(N+1))
  → p95 cada 8 frames  →  budget = 1000/target_fps (+15 % si input_active)
  → slow = ema > budget + hyst  ;  fast = ema < budget - hyst o desired < skip_count
  → rachas consecutive_slow / consecutive_fast → ramp-up / ramp-down
  → spike_boost (p95 > 1.45*budget), AutoAggressive / Eco
  → clamp a effective_max_skip() = min(max_skip, target_fps/min_fps_floor - 1, 12)
  → warm-start desde LearnedProfile del title_id en el primer frame
  → accumulated_ms += dt ; present = frames_since_present > skip_count
  → si present: dt_ms = accumulated_ms (delta compensation) y se registra aprendizaje
```

Sin tablas por juego: el algoritmo es global y cualquier título se adapta por sus propios tiempos de entrega. El aprendizaje por `title_id` (máx. 512 entradas) sólo acelera la convergencia al relanzar el mismo juego.

## Persistencia

| Archivo | Productor | Formato | Estrategia |
|---|---|---|---|
| `%LOCALAPPDATA%\romaslator\romaslator.json` | `AppConfig::save` | JSON pretty | `.json.tmp` + `rename`; corrupto → `.json.bak` + default |
| `%LOCALAPPDATA%\romaslator\library.json` | `Library::save` | JSON | escritura directa |
| `%LOCALAPPDATA%\romaslator\mods\installed_mods.json` | `ModStoreState::save` | JSON | escritura directa |
| `%LOCALAPPDATA%\romaslator\import_state.json` | `ImportState::save` | JSON | historial + `interrupted` para recuperación |
| `%LOCALAPPDATA%\romaslator\cache\romaslator-core.ini` | `core_bridge::write_core_config` | INI | INI fusionado del núcleo, ventana gobernada por Win32 y salida de audio real |
| `%LOCALAPPDATA%\romaslator\artwork\sgdb\api\<16hex>.json` | `artwork::fetch_gallery` | JSON | caché de galería en línea |
| `%LOCALAPPDATA%\romaslator\saves\<TITLE_ID>\slot_NN.json` | `EmulationSession::save_state` | JSON | metadatos de ranura + `learned_skip` |

`%APPDATA%\romaslator` es una unión (junction) a `%LOCALAPPDATA%\romaslator`.

## Frontera con el núcleo

`EmulationSession::start` resuelve el núcleo con `core_bridge::find_core`: primero `cfg.core_executable`, luego `ROMASLATOR_CORE`, `romaslator-core.exe` junto al ejecutable, `~\Games\Switch\romaslator-core.exe`, `C:\Games\Switch\romaslator-core.exe` y las rutas de Program Files / LOCALAPPDATA. `core_bridge::write_core_config` parte de la configuración efectiva del perfil heredado (INI de entrada fusionado, excepto `[UI]`), aplica los ajustes globales del catálogo de opciones y encima los overrides de `custom\<TITLE_ID>.ini`, forzando `clave\default=false` en cada clave tocada; deja `fullscreen_mode=0` y `[UI] fullscreen=false` para que el núcleo no reafirme su estado de ventana al cambiar `GWL_STYLE`, y aplica `apply_audio_settings` al final (`output_engine=1` Cubeb, `output_device=auto`, `volume` del perfil, `audio_muted=false`, `muteWhenInBackground=false`, `sound_index=1`) para que nada pueda silenciar el juego. Escribe `%LOCALAPPDATA%\romaslator\cache\romaslator-core.ini`. Después lanza el núcleo con `-c <ini> -g <juego>` más `-u` y `-d` según CLI, con `CREATE_NO_WINDOW` y `Stdio::null()`, sin `-f`.

`retitle_core_window` lee el título original para extraer FPS (`LAST_CORE_FPS`) y lo reescribe a `Romaslator — <título>`, sin marcas de terceros. `ensure_game_maximized` maximiza reintentando `ShowWindow(3)` hasta `IsZoomed`; `toggle_game_fullscreen` alterna `ShowWindow(3)` / `ShowWindow(9)` con `SetWindowPos(..., SWP_NOSENDCHANGING)` para evitar que el núcleo reafirme su geometría; `F11Watcher` reparte F11, Ctrl+F11, Ctrl+M, Ctrl+− y Ctrl++ con foco en la barra. El botón *Volver al menú* y Esc restauran la ventana de Romaslator con la biblioteca cargada. `src/audio.rs` ajusta volumen y mute en vivo sobre la sesión WASAPI del PID del núcleo, y enumera los dispositivos de salida; `apply_live_audio` sincroniza sesión, INI y perfil persistente. `stop()` mata el proceso y su árbol (`taskkill /F /T` en Windows, `kill` en Unix). Si no hay núcleo o falla la generación del INI, la sesión pasa a `Error` y lo registra en el log.

La biblioteca carga iconos verticales desde `%LOCALAPPDATA%\romaslator\artwork` y los banners anchos desde `artwork/banner`, `artwork/hero` o `artwork/custom/<TITLE_ID>/banner.*`. `BannerEngine::select_path` bloquea la rotación automática al banner del juego seleccionado y lo difumina al cambiar de selección.

## Límites y fail-closed

- Escaneo de biblioteca: tope de 20 000 archivos.
- GIF: máximo 120 frames; texturas de fondo limitadas a 1600×1000 (bosque 560×360, pino 8×8); HTML a 2048×2048.
- ZIP de mods: 512 MB comprimidos, 2 GB descomprimidos, 4096 entradas; rutas saneadas y extracción en `.tmp_*` antes de publicar.
- Logs de sesión: 2000 líneas máximo, recorte de las 500 más antiguas.
- `dt` y `raw_dt_ms` acotados antes de alimentar EMA y filtros; las lecturas fallidas no dejan datos obsoletos en el descriptor ni en la textura (fallback al bosque procedural).
