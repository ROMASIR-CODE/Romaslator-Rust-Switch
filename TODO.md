# TODO — Romaslator

Lista de trabajo abierta, ordenada por dependencia técnica. Todo lo que ya está implementado se documenta en [`docs/FUNCIONES.md`](docs/FUNCIONES.md).

## Núcleo de emulación nativo

La ejecución real de Switch 1/2 ya funciona mediante `src/core_bridge.rs`: genera `romaslator-core.ini` fusionando el perfil compatible con los ajustes de Romaslator, el catálogo completo de opciones, los overrides por título y las claves propias de audio real (Cubeb/WASAPI, volumen y tonos del sistema), y lanza el núcleo con `-c <ini> -g <juego>` sin consola (núcleo configurable en *Sistema y controles* o `ROMASLATOR_CORE`). Quedan abiertas las mejoras de integración profunda:

- [ ] **Reemplazo propio del JIT CPU/GPU**: núcleo ARM64 y renderer propios si se quiere prescindir del binario externo.
- [ ] **Núcleo GPU Maxwell / Turing (Switch 1) y Ampere-derived (Switch 2)**: decodificación de GPFIFO / DmaPusher, macros MME con HLE, registro de motores Maxwell3D / KeplerCompute / Fermi2D / DMA.
- [ ] **Renderer Vulkan**: swapchain SDR/HDR10/scRGB, caché persistente de shaders, caché de pipelines Vulkan, estado dinámico extendido (EDS2/EDS3), upscalers reales (FSR / DLSS / SGSR), AA (FXAA/SMAA) y frame generation óptico.
- [ ] **GPU thread split**: anillo SPSC `{engine, method, argument}`, hilo frontal (macros + espejo de registros) y hilo trasero (CallMethod + rasterizador), con puntos de sincronización para semáforos y MME DMA reads.
- [ ] **HLE de servicios Horizon**: `nn::os`, `nn::fs`, `nn::hid`, `nn::audio`, `nn::ncm`, `nn::ae`, `nn::socket`, `vi`, `nvdrv`, `applet`, accounts, settings y `ns`.
- [ ] **Carga de formatos**: NSP (PFS0 / HFS0 / NCA / XCI), verificación de cabeceras, títulos base + updates + DLC, y NRO para homebrew.
- [ ] **Firmware y claves**: lectura real de `prod.keys`, `title.keys`, `console.keys` y NCA de firmware; sin distribución de archivos protegidos.
- [ ] **Audio avanzado**: sincronización de reloj y velocidad variable, y selector de dispositivo por título sobre la salida WASAPI/Cubeb ya operativa.

## Integración frontend ↔ núcleo

- [ ] Protocolo de IPC bidireccional (named pipe / socket local) para estado, logs, FPS, comandos de pausa y savestates.
- [ ] Savestates binarios reales de CPU + GPU + memoria, con versionado de esquema y ranuras 1–8 (hoy las ranuras escriben metadatos JSON).
- [x] Reenvío de `--debug <puerto>`, `--null-render`, `--singlecore`, `--user` y `-u`/`-d` al núcleo hijo (`core_bridge::launch_core`); sin `-f`.
- [x] Maximización inicial por Win32 y pantalla completa controlada por Romaslator con **F11** / **Ctrl+F11** / **Esc** y barra superior, sin renombrar estilos del núcleo ni mostrar marcas ajenas; INI en `fullscreen_mode=0` y `[UI] fullscreen=false`, con audio real aplicado al final.
- [x] Salida de audio real del juego (Cubeb/WASAPI), ajustes de motor, dispositivo, volumen, silencio, segundo plano y tono del sistema en *Sistema y controles*, con menú «Audio», control rápido y atajos **Ctrl+M** / **Ctrl+−** / **Ctrl++** en la barra de emulación y volumen/silencio en vivo por sesión WASAPI (`src/audio.rs`).
- [x] Aplicación de los 14 grupos del catálogo de opciones y de los overrides por título (`custom\<TITLE_ID>.ini`) dentro del INI del núcleo; el frame-skip adaptativo de Romaslator sigue midiendo en el frontend.
- [x] Banner del juego seleccionado fijado en el hueco del fondo (`Order::Background`, sin tapar opciones ni menús) y galería local / búsqueda en línea en *Arte del juego*.

## Controles y entrada

- [ ] Mapeo de mandos, vibración, giroscopio y ratón→movimiento.
- [ ] Perfiles de entrada por jugador y atajos configurables (pausa, captura, teclas rápidas).
- [x] Emulación de Amiibo NTAG215 en bóveda propia (importar, montar, ID aleatorio, formatear con copia y restaurar).
- [ ] Lectura/escritura de datos de SD.

## Fondos e interfaz

- [ ] Subconjunto HTML más amplio: `<canvas>`, transformaciones CSS, animaciones `@keyframes`, filtros y vídeo local.
- [ ] Fondos GIF con precarga asíncrona fuera del hilo de UI para archivos grandes.
- [ ] Selector de idioma de la interfaz (hoy los textos están en español).
- [ ] Temas importables/exportables como JSON independiente.

## Mod Store y catálogo

- [ ] Servidor/índice remoto de catálogo con firma y actualización automática (`ModStoreConfig::catalog_url`).
- [ ] Verificación obligatoria de SHA256 cuando el catálogo remoto lo aporte; soporte de parches IPS/BPS y `exefs`/`romfs` estructurados.
- [ ] Integración directa con `sdmc/atmosphere` y `sdmc/ultimate/mods` para frameworks además de `load/<TITLE_ID>`.

## Compatibilidad, datos y redes

- [ ] Envío real de informes de compatibilidad al sitio comunitario con consentimiento explícito y vista previa (el editor local ya existe).
- [ ] Multijugador / salas (equivalente a `--room`), LAN y admisión de conexiones.
- [ ] Descarga e instalación de actualizaciones y DLC desde la biblioteca.
- [ ] Importación de perfiles portátiles `user/` con prioridad sobre `%APPDATA%` y opción de *Start fresh* desde CLI.

## Empaquetado

- [ ] Script de generación de iconos para Windows/Linux/macOS y manifiesto de versión embebido en `romaslator.exe`.
- [ ] Workflow de CI (build + `cargo test` + clippy) y releases con artefactos por plataforma.
