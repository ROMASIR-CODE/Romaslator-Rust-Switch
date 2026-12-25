# Trabajo abierto — Romaslator v1.0.5

**Registro de ingeniería** · Lista ordenada por dependencia técnica. Las capacidades ya implementadas se documentan en [`docs/FUNCIONES.md`](docs/FUNCIONES.md), con los contratos y límites en [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md) y la correspondencia con el núcleo de referencia en [`docs/INGENIERIA_INVERSA.md`](docs/INGENIERIA_INVERSA.md). El estado verificado de `v1.0.5` consta en [`README.md`](README.md).

## 1. Estado verificado de la versión 1.0.5

| Ámbito | Implementación cerrada |
|---|---|
| Arranque y frontera de proceso | `core_bridge::launch_core` con `-c <ini> -g <juego>`, `EDEN_APPDATA_ROAMING = config_dir()/core`, `CREATE_NO_WINDOW`, sin `-f`; `write_core_config` fusiona `base_config_lines`, `sanitize_legacy_paths`, catálogo de 14 secciones, overrides por título, claves de audio, frame-skip y marca propia al final |
| Identidad y ventana única | `retitle_core_window` (`Romaslator — <título>` y FPS en vivo), `embed_core_window`, barra superior integrada, `F11` / `Ctrl+F11` / `Esc`, sin marcas ajenas y sin intervención sobre `lichii.exe` ajeno |
| Audio | Salida Cubeb/WASAPI del juego, motor, dispositivo, volumen, silencio y segundo plano en *Sistema y controles*, menú *Audio* y atajos `Ctrl+M` / `Ctrl+-` / `Ctrl++`, volumen y silencio en vivo por sesión WASAPI del PID (`src/audio.rs`), `System/sound_index=0` |
| Frame-skip | Motor adaptativo global (`src/frameskip.rs`) con 5 modos, EMA, p95, histeresis, rachas, *spike boost*, compensación de delta-time y *warm start* por `title_id`; traducido a claves reales del núcleo por `apply_frameskip_settings` y aplicable en caliente con `apply_live_frameskip` |
| Opciones | 289 especificaciones globales y 9 por jugador para 0–9 en 14 secciones INI, con `clave\\default=false` en cada valor modificado y sincronización al arrancar |
| Identificación de títulos | `watch_logged_title_id` promueve `CUSTOM-*` al `title_id` real del log aislado y dispara `ArtworkRequest::AutoById` |
| Arte y banner | Búsqueda por ID (nlib, Steam, SteamGridDB con clave personal), 5 categorías, caché de 7 días, WinHTTP con `HTTP_QUERY_FLAG_NUMBER`, banner del juego seleccionado en `Order::Background` con crossfade |
| Datos y servicios propios | Migración única sellada por `legacy_data_migrated`, bóveda Amiibo NTAG215, Mod Store con ZIP atómico y SHA256, `prod.keys`/`title.keys` propios sincronizados al núcleo, actualizador semver desde GitHub Releases |
| Verificación | `cargo test --offline`: 56/56; `cargo check --all-targets` y `cargo build --release --offline` sin advertencias; paquete `Romaslator-v1.0.5-win64-portable.zip` publicado en el release `v1.0.5`; validación manual sobre Star Fox (71 FPS), Pokopia y Pokémon BD/SP |

## 2. Núcleo de emulación nativo

La ejecución de Switch 1/2 se delega hoy al binario externo configurable (`ROMASLATOR_CORE`, *Sistema y controles* o ejecutable junto a la aplicación). Queda abierta la sustitución progresiva de ese binario por un núcleo propio:

- [ ] **Reemplazo propio del JIT CPU/GPU**: núcleo ARM64 y renderer propios para prescindir del binario externo.
- [ ] **Núcleo GPU Maxwell / Turing (Switch 1) y Ampere-derived (Switch 2)**: decodificación de GPFIFO / DmaPusher, macros MME con HLE y registro de motores Maxwell3D / KeplerCompute / Fermi2D / DMA.
- [ ] **Renderer Vulkan**: swapchain SDR/HDR10/scRGB, caché persistente de shaders y pipelines, estado dinámico extendido (EDS2/EDS3), upscalers (FSR / DLSS / SGSR), AA (FXAA/SMAA) y frame generation óptico.
- [ ] **GPU thread split**: anillo SPSC `{engine, method, argument}`, hilo frontal (macros + espejo de registros) y trasero (CallMethod + rasterizador), con puntos de sincronización para semáforos y MME DMA reads.
- [ ] **HLE de servicios Horizon**: `nn::os`, `nn::fs`, `nn::hid`, `nn::audio`, `nn::ncm`, `nn::ae`, `nn::socket`, `vi`, `nvdrv`, `applet`, accounts, settings y `ns`.
- [ ] **Carga de formatos**: verificación de cabeceras PFS0/HFS0/NCA/XCI, títulos base + updates + DLC y NRO para homebrew.
- [ ] **Firmware y claves**: lectura de `prod.keys`, `title.keys`, `console.keys` y NCA de firmware; sin distribución de archivos protegidos.
- [ ] **Audio avanzado**: sincronización de reloj y velocidad variable, selector de dispositivo por título sobre la salida WASAPI/Cubeb operativa.

## 3. Integración frontend ↔ núcleo

- [ ] **Protocolo de IPC bidireccional** (named pipe / socket local) para estado, logs, FPS, comandos de pausa y savestates; el intercambio actual se realiza mediante INI, log y Win32.
- [ ] **Savestates binarios reales** de CPU + GPU + memoria con versionado de esquema y ranuras 1–8 (las ranuras actuales persisten metadatos JSON en `saves/<TITLE_ID>/slot_NN.json`).
- [ ] **Sincronización fina del retilado**: propagación del título y del banner del juego cargado al hijo sin sondeo de ventana cuando el núcleo exponga una API estable.

## 4. Controles y entrada

- [ ] Mapeo de mandos, vibración, giroscopio y ratón→movimiento.
- [ ] Perfiles de entrada por jugador y atajos configurables (pausa, captura, teclas rápidas).
- [ ] Lectura/escritura de datos de `sdcard` y `sdmc` desde la interfaz.

## 5. Fondos e interfaz

- [ ] Subconjunto HTML ampliado: `<canvas>`, transformaciones CSS, animaciones `@keyframes`, filtros y vídeo local.
- [ ] Precarga asíncrona de GIF fuera del hilo de UI para archivos grandes.
- [ ] Selector de idioma de la interfaz (los textos actuales están en español).
- [ ] Temas importables/exportables como JSON independiente.

## 6. Mod Store y catálogo

- [ ] Índice remoto firmado y actualización automática (`ModStoreConfig::catalog_url`).
- [ ] Verificación obligatoria de SHA256 cuando el catálogo remoto lo aporte; soporte de parches IPS/BPS y `exefs`/`romfs` estructurados.
- [ ] Integración directa con `sdmc/atmosphere` y `sdmc/ultimate/mods` además de `load/<TITLE_ID>`.

## 7. Compatibilidad, datos y redes

- [ ] Envío de informes de compatibilidad al sitio comunitario con consentimiento explícito y vista previa (el editor local ya existe).
- [ ] Multijugador / salas (equivalente a `--room`), LAN y admisión de conexiones.
- [ ] Descarga e instalación de actualizaciones y DLC desde la biblioteca.
- [ ] Importación de perfiles portátiles `user/` con prioridad sobre `%LOCALAPPDATA%` y opción de *Start fresh* desde CLI.

## 8. Verificación, empaquetado y distribución

- [ ] Suite de pruebas de integración automatizadas sobre partidas reales y regresión de arranque por `title_id`.
- [ ] Multiplataforma: Linux y macOS (actualmente Windows x64; `src/audio.rs` y `src/core_bridge.rs` tienen ramas no Windows neutrales).
- [ ] Script de generación de iconos para Windows/Linux/macOS y manifiesto de versión embebido en `romaslator.exe`.
- [ ] Workflow de CI (`build` + `cargo test` + `clippy`) y releases con artefactos por plataforma.
