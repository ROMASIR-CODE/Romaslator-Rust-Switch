# Romaslator

**Registro técnico del proyecto — versión 1.0.5**

Romaslator es un frontend nativo para la emulación de **Nintendo Switch / Nintendo Switch 2** en Windows x64, implementado en Rust 2021 sobre `eframe 0.38.1` y `egui 0.38.1` (backend `glow`). El programa gestiona de forma integral la sesión de emulación: catálogo y biblioteca de títulos, resolución automática del `title_id`, búsqueda propia de arte por identificador, catálogo completo de opciones del núcleo, Mod Store, bóveda Amiibo, claves del sistema, actualizaciones desde GitHub y control del ciclo de vida del proceso emulador desde una única ventana, sin interfaces intermedias ni marcas de terceros.

> Romaslator es un proyecto independiente y no está afiliado a Nintendo. **No distribuye juegos, firmware ni claves**: el usuario aporta sus propios archivos y los obtains legítimamente de su consola.

## 1. Justificación y madurez del proyecto

Romaslator se apoya en un binario de núcleo externo y configurable (`EDEN_APPDATA_ROAMING`, `ROMASLATOR_CORE` o *Sistema y controles*), con el que comparte la compatibilidad, el renderer Vulkan y el rendimiento de emulación. Su valor se sitúa, por tanto, en la capa de frontend y en la gobernanza de la sesión, no en la sustitución del núcleo.

Frente al frontend de referencia con el que se realizó el análisis técnico, Romaslator aporta:

- **Aislamiento de estado.** `EDEN_APPDATA_ROAMING` confina los logs, cachés, NAND y claves del núcleo en `%LOCALAPPDATA%\romaslator\core\lichii`; la migración de datos heredados se ejecuta una única vez y queda sellada mediante `legacy_data_migrated`. No se consultan perfiles, proxy ni rutas de instalaciones externas, ni se interviene sobre otros procesos `lichii.exe`.
- **Identidad propia.** Menús, título de ventana, arranque, barra de juego y proceso del núcleo sin marcas ajenas: `prepare_core_executable` copia el binario a `config_dir()/core/bin/romaslator-core.exe` y reescribe `VS_VERSION_INFO` (`FileDescription`, `ProductName`, `CompanyName`, `InternalName`, `OriginalFilename`) a Romaslator, de modo que el Administrador de tareas y la línea de comandos muestran `romaslator-core.exe` / `Romaslator`. El título de la ventana del hijo se reescribe a `Romaslator - <título>` conservando el indicador de FPS en vivo.
- **Ventana única y presentación integrada.** Ventana raíz borderless ajustada al área de trabajo, proceso del núcleo incrustado como hijo y una barra superior compacta de una fila con telemetría real, control de audio y retorno a la biblioteca.
- **Resolución automática de identificadores.** `watch_logged_title_id` obtiene el `title_id` del arranque actual desde el log aislado, con control de truncado del archivo; los títulos importados se promocionan al identificador real y arrancan sin `Error 14` ni `0007-000E`.
- **Servicios propios.** Buscador de arte por ID (nlib, Steam y SteamGridDB con clave personal), gestión de `prod.keys` y `title.keys`, actualizador de releases de GitHub y 54 símbolos vectoriales sin dependencia de glifos Unicode.

**Estado de madurez.** La versión `1.0.5` es apta para uso sostenido sobre Windows x64: compila sin advertencias, supera 56 pruebas unitarias y cuenta con paquete portable publicado y validación manual sobre cuatro títulos reales (Star Fox a 71 FPS, Pokopia y Pokémon BD/SP). Permanece como trabajo abierto la multiplataforma, una suite de pruebas de integración automatizadas sobre partidas reales, la sincronización documental completa y la reducción de la dependencia respecto a un núcleo y a APIs públicas de metadatos. La documentación de ingeniería de este repositorio se encuentra alineada con `v1.0.5`.

## 2. Estado del build (`v1.0.5`)

| Elemento | Especificación verificada |
|---|---|
| Lenguaje / edición | Rust 2021 (`rustc 1.99.1`, `cargo 1.99.1`); `Cargo.toml` en `1.0.5`; licencia `GPL-3.0-only` |
| Volumen de código | 36 módulos Rust, 16 995 líneas |
| Interfaz | `eframe 0.38.1` + `egui 0.38.1`, backend `glow` (OpenGL); 54 iconos vectoriales propios, sin glifos Unicode |
| Verificación | `cargo test --offline` → **56 pruebas unitarias**, 0 fallos; `cargo check --all-targets` y `cargo build --release --offline` limpios, 0 advertencias |
| Distribución | `Romaslator-v1.0.5-win64-portable.zip` adjunto al [release v1.0.5](https://github.com/ROMASIR-CODE/Romaslator-Rust-Switch/releases/tag/v1.0.5); `romaslator.exe` sin consola |
| Núcleo | Binario externo configurable (`ROMASLATOR_CORE`, *Sistema y controles* o `-c`), replicado y reetiquetado como `config_dir()/core/bin/romaslator-core.exe`, invocado con `-c <ini> -g <juego>` y `CREATE_NO_WINDOW`; estado aislado en `config_dir()/core/lichii` |
| Audio | Salida real del núcleo (Cubeb/WASAPI), control de motor, dispositivo, volumen, silencio y segundo plano desde la barra del juego (`src/audio.rs`, `src/config.rs`) |
| Actualizaciones | Consulta de `/repos/ROMASIR-CODE/Romaslator-Rust-Switch/releases/latest`, comparación semver y sustitución del ejecutable desde *Herramientas → Buscar actualizaciones…* (`src/updater.rs`) |

## 3. Capturas de pantalla

Imágenes recortadas a la ventana de la aplicación y al área de trabajo durante la ejecución, validadas mediante OCR, sin barra de tareas ni ventanas ajenas:

| Vista | Captura |
|---|---|
| Biblioteca (4 títulos con `title_id` real) | ![Biblioteca](docs/screenshots/01_biblioteca.png) |
| Amiibo | ![Amiibo](docs/screenshots/03_amiibo.png) |
| Gráficos avanzados (frame-skip adaptativo) | ![Gráficos avanzados](docs/screenshots/04_graficos_avanzados.png) |
| Colores y fondos | ![Colores y fondos](docs/screenshots/05_colores_y_fondos.png) |
| Mod Store | ![Mod Store](docs/screenshots/06_mod_store.png) |
| Sistema y controles | ![Sistema y controles](docs/screenshots/07_sistema_y_controles.png) |
| Importar perfil | ![Importar perfil](docs/screenshots/08_importar_perfil.png) |
| Registros y sesión | ![Registros y sesión](docs/screenshots/09_registros_y_sesion.png) |
| Benchmark | ![Benchmark](docs/screenshots/10_benchmark.png) |
| **Star Fox en ejecución** (`0400E88025B1A000`, barra integrada y FPS en vivo) | ![Star Fox en ejecución](docs/screenshots/11_starfox_en_ejecucion.png) |

## 4. Inicio rápido

```powershell
cargo build --release --offline
.\target\release\romaslator.exe
```

Interfaces de línea de comandos admitidas:

```powershell
.\target\release\romaslator.exe --version
.\target\release\romaslator.exe --help
.\target\release\romaslator.exe -g "D:\Juegos\Star Fox.nup"
.\target\release\romaslator.exe -g "D:\Juegos\Titulo.nsp" -c "D:\config\romaslator.json"
```

En Windows con PowerShell 5.1 se utiliza `;` para encadenar comandos. `CliArgs` admite además `-d`, `-u`, `--user`, `--debug <puerto>`, `--null-render`, `--singlecore` y `-x <filtro de trazas>`.

## 5. Recorrido de ejecución

El flujo completo, descrito paso a paso en [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md), es el siguiente:

1. `src/main.rs` analiza los argumentos, configura `tracing_subscriber`, carga el icono embebido y crea la ventana `eframe::NativeOptions` adaptada al DPI.
2. `RomaslatorApp::new` resuelve `config_dir()`, carga `AppConfig`, `Library`, `ModStore` e `ImportState`, ejecuta la migración única si procede y sincroniza el catálogo de opciones con el INI efectivo.
3. La biblioteca escanea las raíces configuradas (NSP, XCI, NRO, NCA y NUP), calcula metadatos y `title_id` y carga carátulas y banners desde el arte local.
4. Al seleccionar un juego, `BannerEngine` fija su banner en el hueco de fondo y `artwork::ArtworkRequest::AutoById` puede iniciar la búsqueda automática de arte por identificador.
5. Al iniciar la partida, `CoreSettings` agrega configuración global, overrides del título, rutas de mods y claves; `prepare_core_executable` instala el núcleo propio con recursos de versión Romaslator, `core_bridge::write_core_config` genera `cache/romaslator-core.ini` y `launch_core` arranca el núcleo aislado con `CREATE_NO_WINDOW` resolviendo sus DLLs por `PATH`.
6. `embed_core_window` y `BootWatcher`/`F11Watcher` integran la ventana del hijo en el área de trabajo y gestionan atajos; `watch_logged_title_id` promueve el `title_id` real leído del log y `retitle_core_window` elimina marcas ajenas conservando los FPS.
7. Durante la sesión, `EmulationSession::poll_core` vigila la existencia del proceso y de su ventana visible: si la ventana del juego desaparece, termina el árbol de procesos propio del núcleo y devuelve la interfaz a la biblioteca; `EmulationSession::tick` alimenta el motor adaptativo de frame-skip, `src/audio.rs` ajusta el volumen en vivo y la barra integrada ofrece telemetría, frame-skip, audio y retorno a la biblioteca.

## 6. Independencia de instalaciones externas

Romaslator **no depende de perfiles, proxy, rutas ni procesos de Lichii en ejecución**:

- `core_bridge::core_data_root()` y la variable `EDEN_APPDATA_ROAMING` redirigen todo el estado del núcleo a `config_dir()/core/lichii/...`.
- `core_bridge::sanitize_legacy_paths` reescribe las rutas heredadas detectadas en el INI hacia el directorio propio; `import::migrate_legacy_data_once()` copia los datos antiguos una sola vez y sella la operación con `config_dir()/legacy_data_migrated`.
- La funcionalidad de integración descrita en [`docs/INGENIERIA_INVERSA.md`](docs/INGENIERIA_INVERSA.md) está replicada en `src/core_bridge.rs`, `src/library.rs`, `src/import.rs`, `src/emulation.rs`, `src/mod_store.rs` y `src/ui/*`; no se consulta ni se termina `lichii.exe` ajeno.
- *Herramientas → Claves del sistema…* (`src/keys.rs`, `src/ui/system_dialogs.rs`) gestiona `prod.keys` y `title.keys` propios en `config_dir()/keys`, los sincroniza con `config_dir()/core/lichii/keys`, detecta contenedores cifrados y ofrece diagnóstico de arranque.
- No aparecen marcas de terceros en menús, título, arranque ni barra de juego.

## 7. Buscador propio de arte por ID

`src/artwork.rs` y `src/ui/game_artwork_view.rs` implementan un servicio sin proxy compartido. `ArtworkRequest::AutoById` recibe un `title_id` de 16 hexadecimales y consulta:

- **nlib** (`https://api.nlib.cc/nx/<TID>?lang=es`, respaldo `en`) como fuente primaria de metadatos, portada, banner y capturas.
- **Steam** (`storesearch` + `appdetails` + CDN) y **SteamGridDB** con clave personal (`OnlineSource::PersonalKey`), sin servidor intermedio de terceros.

Las categorías son `Grid`, `Icon`, `Hero`, `Banner` y `Photos`; las portadas se reescalan a 600×900 (2:3) y los banners hasta 3840×1600 conservando la proporción. Las respuestas y descargas se cachean en `config_dir()/artwork/romaslator/{api,img,chosen}` con TTL de 7 días. El transporte es WinHTTP nativo con `HTTP_QUERY_FLAG_NUMBER` sobre `HTTP_QUERY_STATUS_CODE`, límites de 4 MiB para JSON y 16 MiB para imágenes, y ejecución asíncrona mediante `ArtworkWorker` (`std::sync::mpsc`) aplicada en el bucle de UI por `poll()`. El banner elegido se dibuja en `Order::Background`, sobre el wallpaper y detrás de menús, paneles y modales.

## 8. Actualizador

`src/updater.rs` y `src/ui/system_dialogs.rs`: consulta `/repos/ROMASIR-CODE/Romaslator-Rust-Switch/releases/latest`, valida la versión semver mediante `version_is_newer`, muestra el changelog y descarga el ZIP portable (límite 256 MiB) antes de sustituir el ejecutable mediante un helper temporal lanzado con `CREATE_NO_WINDOW`.

## 9. Componentes funcionales

### 9.1. Interfaz y vistas

Barra de menús (`Archivo`, `Emulación`, `Ver`, `Herramientas`, `Ayuda`), barra de herramientas configurable, barra lateral con filtros *Todos / Favoritos / Recientes*, cuadrícula de portadas 2:3, vista de lista y panel de detalles fijo. Los **54 símbolos vectoriales** de `src/icons.rs` cubren botones, menús y estados sin glifos Unicode.

| Pestaña / vista | Módulo | Función |
|---|---|---|
| Biblioteca | `src/ui/library_view.rs` | Escaneo NSP/XCI/NRO/NCA/NUP, favoritos, búsqueda por nombre o ID, menú contextual y detalles |
| Opciones del emulador | `src/ui/options_view.rs` | 14 secciones INI, 289 especificaciones globales, buscador, widgets tipados y pestaña Jugadores 0–9 |
| Amiibo | `src/ui/amiibo_view.rs` | Bóveda NTAG215 de 540 bytes: importar, validar BCC0/BCC1, ID aleatorio, montar, formatear con copia y restaurar |
| Arte del juego | `src/ui/game_artwork_view.rs` | Búsqueda automática por ID, galería local, categorías, reescalado y fijación de banners |
| Gráficos avanzados | `src/ui/advanced_graphics.rs` | Frame-skip adaptativo, escalado, upscaler, frame generation, VSync, límite FPS, HDR, *GPU thread split*, *NX2 boost* y Fastmem |
| Colores y fondos | `src/ui/appearance_view.rs` | 6 paletas boscosas, editor RGB de 11 slots, radio de tarjetas, glow y control del fondo |
| Mod Store | `src/ui/mod_store_view.rs` | Catálogo JSON, instalación ZIP con SHA256, activación global o por `title_id` |
| Sistema y controles | `src/ui/system_view.rs` | Switch 1 / Switch 2, región, idioma, mando, audio, rutas, firmware/claves y ranuras 1–8 |
| Importar perfil | `src/ui/import_view.rs` | Asistente de migración única (`Keep Old Data`, `Move`, `Link`, `Start fresh`) y carpeta portátil |
| Registros y sesión | `src/ui/logs_view.rs` | Telemetría en vivo (FPS EMA, ms EMA, p95, saltos, presentados), log filtrable e informe de compatibilidad |
| Benchmark | `src/ui/benchmark_view.rs` | Perfilado de sesión, comparación y exportación JSON/CSV |

### 9.2. Catálogo de opciones

`src/options.rs` modela **14 secciones** del INI (`UI` marcada con `applies_to_core = false`), con **289 especificaciones globales** y **9 especificaciones por jugador** para los jugadores 0–9 (379 entradas configurables). Cada especificación declara tipo, valores canónicos, rango, descripción e icono. `apply_options` escribe `clave\\default=false` en cada valor modificado para que el núcleo respete la configuración efectiva, y `AppConfig::sync_core_options` sincroniza el catálogo con el INI existente al arrancar.

### 9.3. Amiibo NTAG215

`src/amiibo.rs` gestiona una bóveda de etiquetas de 540 bytes con validación de cabecera, `CC_BYTES` y BCC0/BCC1, cálculo de `AmiiboId` (series, versión, tipo de figura y numeración), creación de etiqueta en blanco, importación, montaje en la ruta esperada por el juego, formateo con copia automática y restauración de la copia más reciente.

### 9.4. Fondos de pantalla

`src/wallpaper.rs` y `src/html_wallpaper.rs` soportan: **Pino Mate uniforme** (`PINE_RGB = [25, 56, 38]`, textura 8×8 sin repaints), **bosque procedimental** (560×360 a 4 Hz), **imagen** PNG/JPEG/WebP/BMP, **GIF animado** hasta 120 fotogramas y **HTML/CSS/SVG local** (2048×2048, sin URLs externas). Ajustes de opacidad, desenfoque, brillo, zoom, offset, tinte, paralaje, velocidad y ajuste *Cover / Contain / Stretch / Tile*, con caché invalidada por `mtime`.

### 9.5. Frame-skip genérico global

`src/frameskip.rs` opera sobre la telemetría real del núcleo sin tablas por juego: ventana deslizante de 16–512 muestras, EMA y p95 recalculado cada 8 frames, histeresis en ms y rachas de frames lentos/rápidos, *spike boost* sobre p95, modos `Off`, `Manual`, `Auto`, `AutoAggressive` y `Eco`, compensación de delta-time, *input-latency guard* (+15 %), aprendizaje por `title_id` (hasta 512 títulos) como *warm start* y tope efectivo de 12 saltos. `core_bridge::apply_frameskip_settings` traduce la selección a claves reales del núcleo y `RomaslatorApp::apply_live_frameskip` permite aplicarla en caliente.

### 9.6. Mod Store y ciclo de sesión

`src/mod_store.rs` instala ZIP en directorio `.tmp_*` con verificación SHA256, límites de 512 MiB comprimidos / 2 GiB descomprimidos / 4096 entradas y saneamiento contra *path traversal*; admite activación global o por `title_id` y respeta la jerarquía `load/<TITLE_ID>`. `src/emulation.rs` construye `CoreSettings` y vigila la ventana/proceso del núcleo en `poll_core`; `src/core_bridge.rs` gobierna la identidad del ejecutable del núcleo, el INI fusionado, el arranque aislado, la geometría Win32, los atajos y el retorno a la biblioteca.

## 10. Estructura del repositorio

```text
romaslator/
├── Cargo.toml                    Manifiesto 1.0.5, edición 2021, GPL-3.0-only
├── Cargo.lock                    Grafo de dependencias fijado
├── README.md                     Registro técnico principal
├── TODO.md                       Trabajo pendiente y hoja de ruta
├── LICENSE                       Aviso SPDX GPL-3.0-only
├── .gitignore                    Exclusiones de compilación y datos de usuario
├── build.rs                      Recursos WIN32 del ejecutable (winresource)
├── assets/
│   ├── mod_catalog.json          Catálogo inicial del Mod Store (6 entradas)
│   ├── wallpaper_{forest,matte,moss,night}.html   Fondos HTML/CSS/SVG
│   ├── icon_source.jpg           Imagen base adaptada del icono
│   ├── romaslator.ico            Icono multi-resolución (16/32/64/256/512)
│   └── romaslator_{16,32,64,256,512}.png
├── docs/
│   ├── screenshots/              Diez capturas validadas de vistas y partida
│   ├── ARQUITECTURA.md           Capas, arranque, ciclo por frame y persistencia
│   ├── ARCHIVOS.md               Inventario de archivos, líneas y secciones
│   ├── FUNCIONES.md              Catálogo de tipos y funciones públicas
│   ├── INGENIERIA_INVERSA.md     Análisis de referencia y decisiones de adaptación
│   └── ASISTENCIA_IA.md          Registro de intervención del modelo Big Pickle
└── src/
    ├── main.rs                   Punto de entrada sin consola, CLI y tracing
    ├── lib.rs                    Declaración de los 19 módulos públicos + ui
    ├── config.rs                 Configuración persistente y rutas
    ├── core_bridge.rs            INI fusionado, aislamiento, Win32 y watcher de ID
    ├── options.rs                Catálogo de 14 secciones y 379 entradas
    ├── emulation.rs              Sesión, CoreSettings, CLI e informe de compatibilidad
    ├── keys.rs                   Claves propias, sincronización y diagnóstico
    ├── updater.rs                Comprobación y aplicación de releases
    ├── artwork.rs                Buscador por ID (nlib, Steam, SGDB) y caché
    ├── banner.rs                 Banner fijado al juego seleccionado y crossfade
    ├── library.rs                Escáner, formatos, `title_id` y portadas
    ├── import.rs                 Detección y migración única de perfiles
    ├── mod_store.rs              Catálogo, instalación ZIP y rutas efectivas
    ├── amiibo.rs                 Bóveda NTAG215 y montaje
    ├── frameskip.rs              Motor adaptativo global de frame-skip
    ├── audio.rs                  Control WASAPI en vivo y dispositivos
    ├── theme.rs                  Paletas boscosas y estilo egui
    ├── wallpaper.rs              Motor de fondos y hueco de banner
    ├── html_wallpaper.rs         Rasterizador del subconjunto HTML/CSS/SVG
    ├── icons.rs                  54 símbolos vectoriales y widgets
    ├── benchmark.rs              Perfilado y exportación de resultados
    └── ui/                       16 archivos: aplicación, barra de menús,
                                  barra del juego, diálogos y 11 vistas
```

## 11. Documentación

- [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md) — capas, arranque secuencial, flujos de frame y dibujo, ciclo de sesión, persistencia y límites.
- [`docs/ARCHIVOS.md`](docs/ARCHIVOS.md) — inventario de cada archivo, número de líneas y secciones.
- [`docs/FUNCIONES.md`](docs/FUNCIONES.md) — catálogo de tipos, constantes y funciones públicas con su contrato.
- [`docs/INGENIERIA_INVERSA.md`](docs/INGENIERIA_INVERSA.md) — análisis del comportamiento de referencia, mapeo a Rust y decisiones de diseño.
- [`docs/ASISTENCIA_IA.md`](docs/ASISTENCIA_IA.md) — declaración de uso del modelo **Big Pickle** y enumeración de los puntos concretos de intervención.
- [`TODO.md`](TODO.md) — trabajo abierto ordenado por dependencia técnica.

## 12. Asistencia de IA

El desarrollo de Romaslator contó con asistencia del modelo **Big Pickle** en tareas delimitadas de arquitectura, implementación, depuración, verificación y documentación. La enumeración detallada de los módulos, decisiones, incidencias resueltas y pruebas asociadas consta en [`docs/ASISTENCIA_IA.md`](docs/ASISTENCIA_IA.md). La planificación general y el proceso de ingeniería inversa fueron ideados por **Roma**, quien revisó la estructuración y el código, editó puntos concretos para mejorar el rendimiento del frontend Rust y ejecutó el bug testing completo sobre ejecuciones reales, además de la publicación.

## 13. Datos de usuario

En Windows: `%LOCALAPPDATA%\romaslator\romaslator.json` (configuración), `%LOCALAPPDATA%\romaslator\` (saves, mods, cache, capturas, sdcard, arte, claves y bóveda Amiibo), `%LOCALAPPDATA%\romaslator\core\lichii\` (estado aislado del núcleo) y `~\Romaslator Games` (ROMs). `%APPDATA%\romaslator` permanece como punto de reparse para compatibilidad con perfiles previos, pero `config_dir()` detecta la condición y resuelve a `%LOCALAPPDATA%\romaslator`, sin depender de la unión. La configuración se guarda de forma atómica mediante `.json.tmp` + renombrado; si el JSON se corrompe, se respalda a `.json.bak` y se restauran los valores por defecto. `--config <ruta>` redirige la configuración a otro archivo.

## 14. Licencia

`GPL-3.0-only` — ver [`LICENSE`](LICENSE). El icono se adapta a partir de la imagen pública indicada en el expediente del proyecto; el resto del código y los recursos son originales de Romaslator.
