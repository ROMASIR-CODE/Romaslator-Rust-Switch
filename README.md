# Romaslator

Frontend nativo de emulación para **Nintendo Switch / Switch 2** escrito en Rust (`v1.0.4`). Romaslator gestiona la sesión completa desde una única ventana: biblioteca con detección automática de `title_id`, buscador propio de carátulas e imágenes por ID, catálogo integral de opciones, iconos vectoriales contextuales, paletas boscosas, fondos configurables, Mod Store, bóveda Amiibo, actualizador desde GitHub y **lanzamiento directo en el área de trabajo** con una barra compacta integrada, sin ventanas intermedias ni marcas de terceros en la interfaz, el título o el arranque.

> Romaslator es un proyecto independiente. No está afiliado a Nintendo. **No incluye juegos, firmware ni claves**: aporta tus propios archivos desde tu consola y copias de las que dispongas legalmente.

## ¿Por qué Romaslator?

Mismo núcleo real, **otra casa**: la emulación y la compatibilidad son las del core, pero la experiencia la manda Romaslator. Si vienes de Lichii, aquí encuentras un frontend que **no depende de sus perfiles, proxy ni procesos**, aislado en su propia carpeta, sin tocar `lichii.exe` ajeno y **sin ninguna marca de terceros** en menús, título o partida.

Una sola ventana borderless con el juego embebido y una barra compacta de una fila con FPS y frame-skip reales, **detección automática del `title_id`** que hace arrancar títulos importados sin `Error 14`, **buscador propio de portadas, banners y fotos por ID**, claves propias, actualizador desde GitHub y 10 vistas cargadas de opciones, Amiibo, Mod Store y fondos. Todo verificado con 56 pruebas y un portable listo para usar.

Sincero también: es `v1.0.4`, Windows x64, frontend sobre un core externo y con el arte apoyado en APIs públicas. Joven de historial, pero ya resuelto en lo que promete. Si quieres el mismo motor con una interfaz limpia, privada y sin fricción, **esta es tu cocina**.

## Estado del build (`v1.0.4`)

| Elemento | Estado |
|---|---|
| Lenguaje / edición | Rust 2021 (`rustc 1.99.1`, `cargo 1.99.1`), manifiesto `1.0.4` |
| Interfaz | `eframe 0.38.1` + `egui 0.38.1`, backend `glow` (OpenGL); 53 iconos vectoriales propios, sin glifos Unicode |
| Distribución | `Romaslator-v1.0.4-win64-portable.zip` publicado en el [release v1.0.4](https://github.com/ROMASIR-CODE/Romaslator-Rust-Switch/releases/tag/v1.0.4), ejecutable `romaslator.exe` sin consola |
| Pruebas | `cargo test --offline` → **56 pruebas unitarias**, 0 fallos |
| Compilación | `cargo check --all-targets` y `cargo build --release --offline` limpios, 0 warnings |
| Núcleo | Binario externo configurable (`ROMASLATOR_CORE`, *Sistema y controles* o `-c`), invocado con `-c <ini> -g <juego>` y `CREATE_NO_WINDOW`; aislado en `config_dir()/core/lichii` mediante `EDEN_APPDATA_ROAMING` |
| Audio | Audio real del núcleo (Cubeb/WASAPI) con control de motor, dispositivo, volumen, silencio y segundo plano desde la barra del juego (`src/audio.rs`) |
| Actualizaciones | Comprobación y descarga de releases de GitHub desde *Herramientas → Buscar actualizaciones…* (`src/updater.rs`) |

## Capturas de pantalla

Recortadas a la ventana del programa (menú) y al área de trabajo con el juego en ejecución, sin barra de tareas ni ventanas ajenas:

| Vista | Captura |
|---|---|
| Biblioteca (4 juegos con `title_id` real) | ![Biblioteca](docs/screenshots/01_biblioteca.png) |
| Amiibo | ![Amiibo](docs/screenshots/03_amiibo.png) |
| Gráficos avanzados (frame-skip adaptativo) | ![Gráficos avanzados](docs/screenshots/04_graficos_avanzados.png) |
| Colores y fondos | ![Colores y fondos](docs/screenshots/05_colores_y_fondos.png) |
| Mod Store | ![Mod Store](docs/screenshots/06_mod_store.png) |
| Sistema y controles | ![Sistema y controles](docs/screenshots/07_sistema_y_controles.png) |
| Importar perfil | ![Importar perfil](docs/screenshots/08_importar_perfil.png) |
| Registros y sesión | ![Registros y sesión](docs/screenshots/09_registros_y_sesion.png) |
| Benchmark | ![Benchmark](docs/screenshots/10_benchmark.png) |
| **Star Fox en ejecución** (`0400E88025B1A000`, barra integrada y FPS en vivo) | ![Star Fox en ejecución](docs/screenshots/11_starfox_en_ejecucion.png) |

## Inicio rápido

```powershell
cargo build --release --offline
.\target\release\romaslator.exe
```

Opciones útiles:

```powershell
.\target\release\romaslator.exe --version
.\target\release\romaslator.exe --help
.\target\release\romaslator.exe -g "D:\Juegos\Star Fox.nup"
.\target\release\romaslator.exe -g "D:\Juegos\Titulo.nsp" -c "D:\config\romaslator.json"
```

En Windows con PowerShell 5.1 usa `;` en lugar de `&&` para encadenar comandos.

## Ventana única y lanzamiento del juego

- La ventana principal arranca **borderless ocupando el área de trabajo** (`GetMonitorInfoW` / `SM_CXWORKAREA`), sin bordes ni barra de título del sistema; **F11** alterna a ventana decorada y **Ctrl+F11** oculta o muestra la barra.
- Al doble clic en un juego o pulsar **Iniciar en pantalla completa**:
  1. Romaslator genera `%LOCALAPPDATA%\romaslator\cache\romaslator-core.ini` fusionando la configuración efectiva, los ajustes globales del catálogo, los overrides por título y el audio real (`output_engine=1` Cubeb/WASAPI, `output_device=auto`, volumen del perfil, `audio_muted=false`, `muteWhenInBackground=false`), con `fullscreen_mode=0` y `[UI] fullscreen=false` para que la geometría la controle el frontend por Win32.
  2. Lanza el núcleo con `-c <ini> -g <juego>` y `CREATE_NO_WINDOW`, cachea el `HWND` del hijo en `EMBEDDED_CORE`, localiza la ventana del juego con `EnumChildWindows` y la coloca con `SetWindowPos(..., SWP_NOACTIVATE | SWP_NOZORDER)`. El título se reescribe a `Romaslator — <título>`: no aparece ninguna marca ajena.
  3. Sobre el juego se dibuja una **barra superior compacta de una fila** integrada con la partida: nombre del juego, selector y estado del **frame-skip real** con FPS en vivo del núcleo, controles de audio, *Volver al menú*, **Esc** para volver a la biblioteca, **F11** y **Ctrl+F11**. Las opciones avanzadas viven en *Volver al menú* / **Esc**, no en ventanas flotantes sobre el juego.
- `watch_logged_title_id` lee el log aislado del núcleo (`config_dir()/core/lichii/log/eden_log.txt`) empezando detrás del registro anterior y resetea el offset si el core trunca el archivo, de modo que promueve el `title_id` del juego arrancado sin confundirlo con boots previos. Los juegos importados se promocionan solos al ID real (p. ej. `Pokemon_BD.nsp` → `0100000011D90000`, `Pokemon_SP.nsp` → `010018E011D92000`) y arrancan sin `Error 14` ni `0007-000E`.

## Independencia total de Lichii

Romaslator **no depende de perfiles, proxy, rutas ni procesos de Lichii en ejecución**:

- `EDEN_APPDATA_ROAMING` redirige todo el estado del núcleo a `config_dir()/core/lichii/...`, dentro del directorio propio de Romaslator.
- `sanitize_legacy_paths` reescribe las rutas heredadas de configuraciones antiguas y la migración se ejecuta **una sola vez**, sellada con `config_dir()/legacy_data_migrated`.
- La ingeniería inversa de los procesos de Lichii se replicó internamente en `src/core_bridge.rs`, `src/library.rs`, `src/import.rs`, `src/emulation.rs`, `src/mod_store.rs` y las vistas de UI; no se consulta ni se mata `lichii.exe` ajeno.
- *Herramientas → Claves del sistema…* (`src/keys.rs`) gestiona `prod.keys` y `title.keys` propios en `config_dir()/keys` y los sincroniza con `config_dir()/core/lichii/keys`, detecta contenedores cifrados que necesitan claves y ofrece diagnóstico de arranque.
- Cero marcas de terceros visibles en menús, títulos, arranque o barra del juego.

## Buscador propio de arte por ID

`src/artwork.rs` + `src/ui/game_artwork_view.rs` implementan un buscador independiente (sin proxy compartido) que **analiza el `title_id` y busca automáticamente** (`ArtworkRequest::AutoById`):

- **nlib** (`api.nlib.cc/nx/<TID>?lang=es`, fallback `en`) como fuente primaria de metadatos e imágenes del título.
- **Steam** (`storesearch` + `appdetails` + CDN) para carátulas, héroes, banners y capturas.
- **SteamGridDB** con **clave personal** del usuario (`OnlineSource::PersonalKey`), sin servidor proxy de terceros.
- Categorías `Iconos`, `Cuadrículas`, `Héroes`, `Banners` y **`Fotos`**, con reescalado a 600×900 para portadas 2:3 y hasta 3840×1600 para banners anchos, recorte y ajuste exactos antes de aplicarlos al juego.
- Caché en `config_dir()/artwork/romaslator/{api,img,chosen}` con TTL de 7 días; permanece entre reinicios y sirve tanto al modal *Arte del juego* como al banner de fondo del juego seleccionado.
- Transporte WinHTTP nativo con `HTTP_QUERY_FLAG_NUMBER` en `HTTP_QUERY_STATUS_CODE`, redirecciones y límites de tamaño (4 MiB JSON, 16 MiB imagen) para no bloquear la UI; las descargas corren en un worker (`ArtworkWorker`) y se aplican por `poll`.

## Actualizador

`src/updater.rs` + `src/ui/system_dialogs.rs`: consulta `/repos/ROMASIR-CODE/Romaslator-Rust-Switch/releases/latest`, compara versiones semver (`version_is_newer`), muestra el changelog y descarga el ZIP portable del release con límites y validación antes de aplicar el reemplazo. Accesible desde *Herramientas → Buscar actualizaciones…* y *Ayuda*.

## Qué incluye

### 1. Interfaz vectorial (barra de menús + barra lateral + 10 vistas)

- **Barra de menús** (`Archivo`, `Emulación`, `Ver`, `Herramientas`, `Ayuda`) y **barra de herramientas** configurable: *Añadir juegos*, *Escanear*, *Iniciar* / *Detener* / *Pausa* / *Reanudar*, *Favoritos*, *Cuadrícula* / *Lista*, tamaño de portada y buscador.
- **53 iconos vectoriales** dibujados en `src/icons.rs`, en todos los botones, menús y estados; ningún control depende de glifos Unicode ausentes en la fuente.
- **Barra lateral**: filtros *Todos / Favoritos / Recientes* con contadores, carpetas de juegos, modo de consola, acceso a opciones, Amiibo y herramientas, y carpeta de guardados.
- **Cuadrícula de portadas 2:3** con caché de texturas, **vista de lista** compacta, menú contextual con clic derecho y panel de detalles fijo.
- **Hueco visible en el fondo para banners**: el banner del juego seleccionado se pinta en `Order::Background`, sobre el wallpaper y detrás de menús, paneles, opciones y modales, con difuminado al cambiar de selección.

| Pestaña / vista | Módulo | Función |
|---|---|---|
| Biblioteca | `src/ui/library_view.rs` | Escaneo NSP/XCI/NRO/NCA/**NUP**, portadas 2:3, cuadrícula/lista, favoritos, búsqueda por nombre o ID, menú contextual, detalles y apertura de carpetas |
| Opciones del emulador | `src/ui/options_view.rs` | Catálogo completo de 14 secciones INI (más de 200 claves), navegación por secciones, buscador, widgets tipados y pestaña Jugadores 0–9 |
| Amiibo | `src/ui/amiibo_view.rs` | Bóveda NTAG215 de 540 bytes: importar, validar BCC0/BCC1, ID aleatorio, montar/desmontar, formatear con copia y restaurar copias |
| Arte del juego | `src/ui/game_artwork_view.rs` | Modal de búsqueda automática por ID, galería local, categorías (incluidas *Fotos*), reescalado y fijación de banners al fondo |
| Gráficos avanzados | `src/ui/advanced_graphics.rs` | **Frame-skip genérico global**, escalado, upscaler, frame generation, VSync, límite FPS, cachés, filtros, HDR, dithering, *GPU thread split*, *NX2 boost*, Fastmem y perfiles recomendados |
| Colores y fondos | `src/ui/appearance_view.rs` | 6 paletas boscosas (predeterminada *Pino Mate*) + editor RGB de los 11 slots de color, radio de tarjetas, brillo/glow y control total del fondo |
| Mod Store | `src/ui/mod_store_view.rs` | Catálogo JSON integrado o importado, búsqueda por categoría, instalación ZIP con SHA256 y activado global o por título |
| Sistema y controles | `src/ui/system_view.rs` | Switch 1 / Switch 2, región, idioma, mando/movimiento, autoguardado, rutas, firmware/claves y ranuras de estado 1-8 |
| Importar perfil | `src/ui/import_view.rs` | Asistente de migración única (`Keep Old Data`, `Move`, `Link`, `Start fresh`) y carpeta portátil |
| Registros y sesión | `src/ui/logs_view.rs` | Telemetría en vivo (FPS EMA, EMA ms, p95, saltos, presentados), log filtrable y editor de informe de compatibilidad |
| Benchmark | `src/ui/benchmark_view.rs` | Perfilado de sesión, lectura de FPS del título y exportación JSON/CSV |

### 2. Catálogo completo de opciones

`src/options.rs` modela las 14 secciones del INI efectivo (`UI` marcada como `applies_to_core=false`), con enumeraciones canónicas, metadatos tipados, rangos, descripciones e icono por opción. `options::apply_options` escribe cada clave modificada con `clave\default=false`, incluidos los 10 jugadores (`0..9`), y sincroniza al arrancar con las claves que el núcleo ya tiene en su perfil.

### 3. Amiibo NTAG215

`src/amiibo.rs`: bóveda en `%LOCALAPPDATA%\romaslator\amiibo`, validación estricta de 540 bytes y BCC0/BCC1, `AmiiboId` (series, versión, tipo de figura, numeración), creación de etiqueta en blanco, importación, formateo con copia de seguridad automática, restauración de la última copia y montaje junto a `Controls/random_amiibo_id`.

### 4. Fondos de pantalla

`src/wallpaper.rs` + `src/html_wallpaper.rs`:

- **Pino mate uniforme** (`render_pine`, `PINE_RGB = [25, 56, 38]`), predeterminado: textura 8×8 sin animación ni repaints.
- **Bosque nativo procedimental** (`render_forest`), opcional: textura 560×360, animación a 4 Hz con `dt` real.
- **Imagen** PNG / JPEG / WebP / BMP y **GIF animado** hasta 120 fotogramas con retardo por fotograma.
- **HTML / CSS / SVG local** (`assets/wallpaper_forest.html`, `wallpaper_matte.html`, `wallpaper_moss.html`, `wallpaper_night.html`), con recarga automática al cambiar el archivo; las URLs externas se ignoran.
- Ajustes: opacidad, desenfoque, brillo, zoom, offset X/Y, tinte + intensidad, paralaje con el ratón, velocidad de animación y *Cover / Contain / Stretch / Tile*.

### 5. Frame-skip genérico global (sin tablas por juego)

En **Gráficos avanzados**, ejecutado por `src/frameskip.rs` y alimentado por la telemetría real del núcleo:

- Ventana deslizante de tiempos reales de entrega (16–512 muestras), **EMA** y **percentil p95** recalculado cada 8 frames.
- **Histeresis** en ms + rachas de frames lentos/rápidos para subir/bajar la cadencia sin oscilación.
- **Spike boost** sobre p95, modos `Off`, `Manual`, `Auto`, `AutoAggressive`, `Eco`.
- **Compensación de delta-time**: el tiempo acumulado durante los frames saltados se entrega al frame presentado.
- **Input-latency guard**: amplía el presupuesto un 15 % cuando hay entrada activa.
- **Aprendizaje por título**: perfil EMA de saltos por `title_id` (hasta 512 títulos) usado como *warm start*.
- Límite efectivo derivado de `target_fps` y `min_fps_floor`, tope 12.

### 6. Mod Store y ciclo de sesión

`src/mod_store.rs` + `assets/mod_catalog.json`: instalación atómica en directorio `.tmp_*` con verificación SHA256, límites de tamaño y entradas, saneamiento contra *path traversal*, activado global o por `title_id`, y capa de rutas efectivas que respeta `load/<TITLE_ID>`.

`src/emulation.rs` construye `CoreSettings` (global + overrides por juego) y `src/core_bridge.rs` genera el INI, lanza el núcleo aislado sin consola, controla la geometría del hijo por Win32, gestiona los atajos y el retorno a la biblioteca sin tocar procesos ajenos.

## Estructura del repositorio

```text
romaslator/
├── Cargo.toml                    Manifiesto, versión 1.0.4, licencia GPL-3.0-only
├── Cargo.lock                    Árbol de dependencias fijado
├── README.md                     Esta guía
├── TODO.md                       Trabajo pendiente y hoja de ruta
├── LICENSE                       Aviso SPDX GPL-3.0-only
├── .gitignore                    Exclusiones de build y datos de usuario
├── assets/
│   ├── mod_catalog.json          Catálogo inicial del Mod Store (6 entradas)
│   ├── wallpaper_forest.html     Ejemplo de fondo HTML/CSS/SVG
│   ├── icon_source.jpg           Imagen base adaptada del icono
│   ├── romaslator.ico            Icono multi-tamaño (16/32/64/256/512)
│   └── romaslator_{16,32,64,256,512}.png
├── docs/
│   ├── screenshots/              Capturas recortadas de las vistas y de Star Fox en ejecución
│   ├── ARQUITECTURA.md           Flujo de datos, capas y contratos
│   ├── ARCHIVOS.md               Inventario de cada archivo y sección
│   ├── FUNCIONES.md              Inventario de cada struct, enum y función
│   └── INGENIERIA_INVERSA.md     Análisis técnico y decisiones de adaptación
└── src/
    ├── main.rs                   Punto de entrada del ejecutable, sin consola
    ├── lib.rs                    Declaración de los módulos núcleo + ui
    ├── config.rs                 Configuración persistente y rutas
    ├── core_bridge.rs            Puente al núcleo, INI fusionado, aislamiento, Win32 y watcher de ID
    ├── options.rs                Catálogo completo de opciones del INI
    ├── amiibo.rs                 Bóveda NTAG215 y montaje
    ├── artwork.rs                Buscador propio por ID (nlib, Steam, SGDB) y galería local
    ├── banner.rs                 Banners del juego seleccionado y crossfade
    ├── benchmark.rs              Perfilado y telemetría de la sesión
    ├── frameskip.rs              Motor adaptativo global de frame-skip
    ├── icons.rs                  Catálogo de 53 iconos vectoriales y widgets
    ├── theme.rs                  Paletas boscosas y estilo egui compacto
    ├── wallpaper.rs              Motor de fondos, hueco de banner y bosque procedural
    ├── html_wallpaper.rs         Rasterizador del subconjunto HTML/CSS/SVG
    ├── library.rs                Escáner y metadatos de juegos
    ├── mod_store.rs              Catálogo, instalación ZIP y overlays
    ├── import.rs                 Detección y migración única de perfiles
    ├── keys.rs                   Claves propias, sincronización y diagnóstico
    ├── updater.rs                Comprobación y aplicación de releases de GitHub
    ├── audio.rs                  Audio WASAPI/Cubeb y control en vivo
    ├── emulation.rs              Sesión, CLI y compatibilidad
    └── ui/
        ├── mod.rs                RomaslatorApp, AppTab, eframe::App
        ├── menu_bar.rs           Menús, toolbar, barra lateral, estado y acciones
        ├── game_bar.rs           Barra compacta integrada sobre el juego
        ├── game_artwork_view.rs  Modal «Arte del juego»
        ├── system_dialogs.rs     Diálogos de actualización y claves del sistema
        ├── benchmark_view.rs     Vista Benchmark
        ├── library_view.rs       Vista Biblioteca
        ├── options_view.rs       Vista del catálogo completo de opciones
        ├── amiibo_view.rs        Vista del panel Amiibo
        ├── advanced_graphics.rs  Vista Gráficos avanzados
        ├── appearance_view.rs    Vista Colores y fondos
        ├── mod_store_view.rs     Vista Mod Store
        ├── system_view.rs        Vista Sistema y controles
        ├── import_view.rs        Vista y asistente Importar perfil
        └── logs_view.rs          Vista Registros e informe
```

## Documentación

- [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md) — capas, flujo de arranque, flujo de frame, persistencia y límites.
- [`docs/ARCHIVOS.md`](docs/ARCHIVOS.md) — cada archivo, sección, constante y asset.
- [`docs/FUNCIONES.md`](docs/FUNCIONES.md) — cada struct, enum, método y función pública con su contrato.
- [`docs/INGENIERIA_INVERSA.md`](docs/INGENIERIA_INVERSA.md) — arquitectura de referencia, ingeniería inversa de procesos y decisiones de adaptación.
- [`TODO.md`](TODO.md) — trabajo pendiente y hoja de ruta.

## Datos de usuario

En Windows: `%LOCALAPPDATA%\romaslator\romaslator.json` (configuración), `%LOCALAPPDATA%\romaslator\` (saves, mods, cache, capturas, sdcard, arte, claves y bóveda Amiibo), `%LOCALAPPDATA%\romaslator\core\lichii\` (estado aislado del núcleo) y `~\Romaslator Games` (ROMs). `%APPDATA%\romaslator` queda como unión al directorio local para compatibilidad con perfiles previos, pero Romaslator no depende de ella. La configuración se guarda de forma atómica vía `.json.tmp` + renombrado; si el JSON se corrompe se respalda a `.json.bak` y se restauran los valores por defecto. `--config <ruta>` redirige toda la configuración a otro archivo.

## Licencia

`GPL-3.0-only` — ver [`LICENSE`](LICENSE). El icono se adapta a partir de la imagen pública indicada en el expediente del proyecto; el resto del código y los assets son originales de Romaslator.
