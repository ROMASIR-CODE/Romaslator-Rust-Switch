# TODO — Romaslator

Lista de trabajo abierta, ordenada por dependencia técnica. Todo lo que ya está implementado se documenta en [`docs/FUNCIONES.md`](docs/FUNCIONES.md).

## Núcleo de emulación nativo (bloque principal)

- [ ] **`romaslator-core.exe`**: núcleo nativo de CPU ARM64 (Horizon / Dynarmic-style JIT) con `fastmem`, MMU de invitado, translation buffer y manejo de excepciones.
- [ ] **Núcleo GPU Maxwell / Turing (Switch 1) y Ampere-derived (Switch 2)**: decodificación de GPFIFO / DmaPusher, macros MME con HLE, registro de motores Maxwell3D / KeplerCompute / Fermi2D / DMA.
- [ ] **Renderer Vulkan**: swapchain SDR/HDR10/scRGB, caché persistente de shaders, caché de pipelines Vulkan,estado dinámico extendido (EDS2/EDS3), upscalers reales (FSR / DLSS / SGSR), AA (FXAA/SMAA) y frame generation óptico.
- [ ] **GPU thread split** inspirado en `NX2_GPU_THREAD_SPLIT.md`: anillo SPSC `{engine, method, argument}`, hilo frontal (macros + espejo de registros) y hilo trasero (CallMethod + rasterizador), con puntos de sincronización para semáforos y MME DMA reads.
- [ ] **HLE de servicios Horizon**: `nn::os`, `nn::fs`, `nn::hid`, `nn::audio`, `nn::ncm`, `nn::ae`, `nn::socket`, `vi`, `nvdrv`, `applet`, accounts, settings y `ns`.
- [ ] **Carga de formatos**: NSP (PFS0 / HFS0 / NCA / XCI), verificación de cabeceras, títulos base + updates + DLC, y NRO para homebrew.
- [ ] **Firmware y claves**: lectura real de `prod.keys`, `title.keys`, `console.keys` y NCA de firmware; sin distribución de archivos protegidos.
- [ ] **Audio**: backends Cubeb / SDL2 / OpenAL / Null con sincronización de reloj y velocidad variable.

## Integración frontend ↔ núcleo

- [ ] Protocolo de IPC bidireccional (named pipe / socket local) además del descriptor `launch_<TITLE_ID>.json`: estado, logs, FPS, comandos de pausa y savestates.
- [ ] Savestates binarios reales de CPU + GPU + memoria, con versionado de esquema y ranuras 1–8 (hoy las ranuras escriben metadatos JSON).
- [ ] Reenvío de `--debug <puerto>` (GDB stub), `--null-render`, `--singlecore`, `--user` e `--input-profile` al núcleo hijo; hoy se parsean y documentan en el descriptor pero no se transmiten al proceso externo.
- [ ] Aplicación de overrides por juego completos (resolución, frame-skip, addons) dentro del núcleo; `CoreSettings` ya los genera.

## Controles y entrada

- [ ] Backend SDL2 / Gamepad API con mapeo de mandos, vibración, giroscopio y ratón→movimiento.
- [ ] Perfiles de entrada por jugador y atajos configurables (pausa, captura, teclas rápidas).
- [ ] Emulación de Amiibo (NTAG215) y lectura/escritura de datos de SD.

## Fondos e interfaz

- [ ] Subconjunto HTML más amplio: `<canvas>`, transformaciones CSS, animaciones `@keyframes`, filtros y vídeo local.
- [ ] Fondos GIF con precarga asíncrona fuera del hilo de UI para archivos grandes.
- [ ] Selector de idioma de la interfaz (hoy los textos están en español).
- [ ] Temas importables/exportables como JSON independiente.

## Mod Store y catálogo

- [ ] Servidor/índice remoto de catálogo con firma y actualización automática (`ModStoreConfig::catalog_url`).
- [ ] Verificación obligatoria de SHA256 cuando el catálogo remoto lo aporte; soporte de parches IPS/BPS y `exefs`/`romfs` estructurados.
- [ ] Integración directa con `sdmc/atmosphere` y `sdmc/ultimate/mods` para frameworks (ARCropolis / Skyline) además de `load/<TITLE_ID>`.

## Compatibilidad, datos y redes

- [ ] Envío real de informes de compatibilidad al sitio comunitario con consentimiento explícito y vista previa (el editor local ya existe).
- [ ] Multijugador / salas (equivalente a `--room`), LAN y admisión de conexiones.
- [ ] Descarga e instalación de actualizaciones y DLC desde la biblioteca.
- [ ] Importación de perfiles portátiles `user/` con prioridad sobre `%APPDATA%` y opción de *Start fresh* desde CLI.

## Empaquetado

- [ ] Script de generación de iconos para Windows/Linux/macOS y manifiesto de versión embebido en `romaslator.exe`.
- [ ] Workflow de CI (build + `cargo test` + clippy) y releases con artefactos por plataforma.
