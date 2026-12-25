# Romaslator

Frontend nativo de emulación para **Nintendo Switch / Switch 2** escrito en Rust. Romaslator gestiona por completo la sesión: catálogo integral de opciones, iconos vectoriales contextuales, paletas boscosas, fondos configurables, Mod Store, bóveda Amiibo y **lanzamiento directo en pantalla completa** sin mostrar ninguna ventana intermedia ni interfaces de terceros.

> Romaslator es un proyecto independiente. No está afiliado a Nintendo. **No incluye juegos, firmware ni claves**: aporta tus propios archivos desde tu consola y copias de las que dispongas legalmente.

## Estado del build

| Elemento | Estado |
|---|---|
| Lenguaje / edición | Rust 2021 (`rustc 1.99.1`, `cargo 1.99.1`) |
| Interfaz | `eframe 0.38.1` + `egui 0.38.1`, backend `glow` (OpenGL); 53 iconos vectoriales propios, sin glifos Unicode |
| Ejecutable | `target/release/romaslator.exe` (~13,2 MB en Windows x64); copia en `C:\Users\Om ar\Desktop\romaslator.exe`, sin consola |
| Pruebas | `cargo test` → 39 pruebas unitarias, 0 fallos |
| Compilación | `cargo check --all-targets` y `cargo build --release` limpios, 0 warnings |
| Núcleo nativo CPU/GPU JIT | Delegado al binario del núcleo real; se conecta mediante INI fusionado y `-c <ini> -g <juego>` (configurable en *Sistema y controles* o `ROMASLATOR_CORE`) |
| Sonido | Silencio forzado de extremo a extremo: backend nulo, volumen 0, sin música ni paquetes de sonido |

## Inicio rápido

```powershell
cargo build --release
.\target\release\romaslator.exe
```

Opciones útiles:

```powershell
.\target\release\romaslator.exe --version
.\target\release\romaslator.exe --help
.\target\release\romaslator.exe "D:\Juegos\Titulo.nsp"
.\target\release\romaslator.exe -g "D:\Juegos\Titulo.nsp" -c "D:\config\romaslator.json"
```

En Windows con PowerShell 5.1 usa `;` en lugar de `&&` para encadenar comandos.

## Lanzamiento directo en pantalla completa

Al hacer doble clic en un juego o pulsar **Iniciar en pantalla completa**:

1. Romaslator genera `%LOCALAPPDATA%\romaslator\cache\romaslator-core.ini` fusionando la configuración efectiva del núcleo, los ajustes globales del catálogo de opciones, los overrides por título y las claves propias de audio real (`output_engine=1` Cubeb/WASAPI, `output_device=auto`, `volume` del perfil, `audio_muted=false`, `muteWhenInBackground=false`, `sound_index=1`), con `fullscreen_mode=0` y `[UI] fullscreen=false` para que el núcleo no reafirme su propio estado de ventana y Romaslator controle la geometría por Win32.
2. Lanza el núcleo real con `-c <ini> -g <juego>` (sin `-f`) y `CREATE_NO_WINDOW`, renombrando la ventana del juego a `Romaslator — <título>` para que no aparezca ninguna marca ajena. La opción `launch_fullscreen` está activada por defecto.
3. Maximiza la ventana del juego por `ShowWindow(3)` y coloca sobre ella una barra superior de emulación: **F11** alterna pantalla completa / ventana (`ShowWindow(3)` / `ShowWindow(9)` con `SWP_NOSENDCHANGING`), **Ctrl+F11** oculta o muestra la barra, **Esc** con foco en la barra vuelve a la biblioteca y el botón *Volver al menú* restaura el menú con la biblioteca cargada. La barra incluye el menú **Audio** (motor, dispositivo, volumen, silencio, segundo plano, tonos del sistema y dispositivos detectados), control rápido de volumen/silencio y atajos **Ctrl+M** / **Ctrl+−** / **Ctrl++**, aplicados en vivo a la sesión WASAPI del juego por `src/audio.rs`.

Ambos comportamientos se ajustan en la barra lateral, en el menú *Emulación* o en *Opciones del emulador → Lanzamiento*.

## Qué incluye

### 1. Interfaz vectorial (barra de menús + barra lateral + 9 vistas)

- **Barra de menús** (`Archivo`, `Emulación`, `Ver`, `Herramientas`, `Ayuda`) y **barra de herramientas** configurable: *Añadir juegos*, *Escanear*, *Iniciar* / *Detener* / *Pausa* / *Reanudar*, *Favoritos*, *Cuadrícula* / *Lista*, tamaño de portada y buscador.
- **53 iconos vectoriales** dibujados en `src/icons.rs` (pastillas de 32 px, radio 17, botones cuadrados y tarjetas de radio 18), en todos los botones, menús y estados. Ningún control depende de glifos Unicode ausentes en la fuente.
- **Barra lateral**: filtros *Todos / Favoritos / Recientes* con contadores, carpetas de juegos, modo de consola, acceso a opciones, Amiibo y herramientas, conmutadores de pantalla completa y ocultar ventana, y carpeta de guardados.
- **Cuadrícula de portadas 2:3** con caché de texturas, **vista de lista** compacta, menú contextual con clic derecho y panel de detalles fijo.
- **Hueco visible en el fondo para banners**: el banner del juego seleccionado se pinta en `Order::Background`, sobre el wallpaper y detrás de la barra de menús, paneles, opciones y modales, con difuminado al cambiar de selección. El menú *Arte del juego* permite editar la galería local y buscar arte en línea, separando siempre iconos verticales de banners anchos.

| Pestaña / vista | Módulo | Función |
|---|---|---|
| Biblioteca | `src/ui/library_view.rs` | Escaneo NSP/XCI/NRO/NCA/**NUP**, portadas 2:3, cuadrícula/lista, favoritos, búsqueda, menú contextual, detalles, ajustes por juego y apertura de carpetas |
| Opciones del emulador | `src/ui/options_view.rs` | Catálogo completo de 14 secciones INI (más de 200 claves), navegación por secciones, buscador, widgets tipados (booleano, enumeración, entero, decimal, texto), pestaña Jugadores 0–9 y sincronización en vivo con el INI del núcleo |
| Amiibo | `src/ui/amiibo_view.rs` | Bóveda NTAG215 de 540 bytes: importar, validar BCC0/BCC1, ID aleatorio, montar/desmontar, información detallada, formatear con copia y restaurar copias |
| Arte del juego | `src/ui/game_artwork_view.rs` | Galería local y búsqueda en línea de cuadrículas, heroes, banners e iconos; banners anchos fijados al hueco del fondo del juego seleccionado |
| Rendimiento | `src/ui/benchmark_view.rs` | Perfilado de sesión y lectura de FPS del título del núcleo |
| Gráficos avanzados | `src/ui/advanced_graphics.rs` | **Frame-skip genérico global**, escalado, upscaler, frame generation, VSync, límite FPS, cachés, filtros, HDR, dithering, *GPU thread split*, *NX2 boost*, Fastmem y perfiles recomendados |
| Colores y fondos | `src/ui/appearance_view.rs` | 6 paletas boscosas (predeterminada *Pino Mate*) + editor RGB de los 11 slots de color, radio de tarjetas, brillo/glow y control total del fondo |
| Mod Store | `src/ui/mod_store_view.rs` | Catálogo JSON integrado o importado, búsqueda por categoría, instalación ZIP con SHA256 y activado global o por título |
| Sistema y controles | `src/ui/system_view.rs` | Switch 1 / Switch 2, región, idioma, mando/movimiento, autoguardado, rutas, firmware/claves y ranuras de estado 1-8 |
| Importar perfil | `src/ui/import_view.rs` | Asistente de migración de datos (`Keep Old Data`, `Move`, `Link`, `Start fresh`) y carpeta portátil, con ocultación de marcas de terceros en pantalla |
| Registros y sesión | `src/ui/logs_view.rs` | Telemetría en vivo (FPS EMA, EMA ms, p95, saltos, presentados), log filtrable y editor de informe de compatibilidad |

### 2. Catálogo completo de opciones

`src/options.rs` modela las 14 secciones del INI efectivo del núcleo (`UI` marcada como `applies_to_core=false` para que el frontend no la exporte), con enumeraciones canónicas, metadatos tipados, rangos, descripciones e icono por opción. `options::apply_options` escribe cada clave modificada con `clave\default=false` para que el núcleo respete el valor seleccionado, incluidos los 10 jugadores (`0..9`). Sync automático al arrancar: las claves que el núcleo ya tiene en su perfil aparecen reflejadas en el catálogo.

### 3. Amiibo NTAG215

`src/amiibo.rs`: bóveda en `%APPDATA%\romaslator\amiibo`, validación estricta de 540 bytes y BCC0/BCC1, `AmiiboId` (series, versión, tipo de figura, numeración), creación de etiqueta en blanco, importación, formateo con copia de seguridad automática, restauración de la última copia y montaje en la ruta que consume el juego junto a `Controls/random_amiibo_id`.

### 4. Fondos de pantalla

`src/wallpaper.rs` + `src/html_wallpaper.rs`:

- **Pino mate uniforme** (`render_pine`, `PINE_RGB = [25, 56, 38]`), predeterminado: textura 8×8 sin animación ni repaints, coste prácticamente nulo.
- **Bosque nativo procedimental** (`render_forest`), opcional: textura 560×360, animación a 4 Hz con `dt` real y términos precalculados.
- **Imagen** PNG / JPEG / WebP / BMP.
- **GIF animado** hasta 120 fotogramas con retardo por fotograma.
- **HTML / CSS / SVG local** (`assets/wallpaper_forest.html`, `wallpaper_matte.html`, `wallpaper_moss.html`, `wallpaper_night.html`): variables CSS, gradientes, `url()`, `<img src>` y formas SVG; recarga automática al cambiar el archivo; las URLs externas se ignoran.
- Ajustes: opacidad, desenfoque, brillo, zoom, offset X/Y, tinte + intensidad, paralaje con el ratón, velocidad de animación y ajuste *Cover / Contain / Stretch / Tile*.

### 5. Frame-skip genérico global (sin tablas por juego)

Ubicado en **Gráficos avanzados** y ejecutado por `src/frameskip.rs`:

- Ventana deslizante de tiempos reales de entrega (16–512 muestras), **EMA** y **percentil p95** recalculado cada 8 frames.
- **Histeresis** en ms + rachas de frames lentos/rápidos para subir/bajar la cadencia sin oscilación.
- **Spike boost** sobre p95, modos `Off`, `Manual`, `Auto`, `AutoAggressive`, `Eco`.
- **Compensación de delta-time**: el tiempo acumulado durante los frames saltados se entrega al frame presentado; la simulación no se frena.
- **Input-latency guard**: amplía el presupuesto un 15 % cuando hay entrada activa.
- **Aprendizaje por título**: perfil EMA de saltos por `title_id` (hasta 512 títulos) usado como *warm start* al arrancar.
- Límite efectivo derivado de `target_fps` y `min_fps_floor` (`effective_max_skip`), tope 12.

### 6. Mod Store y sesión

`src/mod_store.rs` + `assets/mod_catalog.json` (6 entradas iniciales): instalación atómica en directorio `.tmp_*` con verificación SHA256, límites de tamaño y entradas, saneamiento contra *path traversal*, activado global o por `title_id`, y capa de rutas efectivas que respeta `load/<TITLE_ID>`.

`src/emulation.rs` construye `CoreSettings` (global + overrides por juego) y `src/core_bridge.rs` genera el INI, lanza el núcleo sin consola y gestiona el ciclo de vida del proceso, la maximización/restauración por Win32, el hook de F11/Ctrl+F11 y la vuelta a la biblioteca. `src/banner.rs` y `src/artwork.rs` fijan el banner del juego seleccionado y gestionan la galería local y en línea.

## Estructura del repositorio

```text
romaslator/
├── Cargo.toml                    Manifiesto, versión 1.0.0, licencia GPL-3.0-only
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
├── src/
│   ├── main.rs                   Punto de entrada del ejecutable, sin consola
│   ├── lib.rs                    Declaración de los módulos núcleo + ui
│   ├── config.rs                 Configuración persistente y rutas
│   ├── core_bridge.rs            Puente al núcleo, INI fusionado, Win32 y atajos
│   ├── options.rs                Catálogo completo de opciones del INI
│   ├── amiibo.rs                 Bóveda NTAG215 y montaje
│   ├── artwork.rs                Galería local y búsqueda en línea de arte
│   ├── banner.rs                 Banners del juego seleccionado y crossfade
│   ├── benchmark.rs              Perfilado y telemetría de la sesión
│   ├── icons.rs                  Catálogo de 53 iconos vectoriales y widgets
│   ├── theme.rs                  Paletas boscosas y estilo egui compacto
│   ├── wallpaper.rs              Motor de fondos, hueco de banner y bosque procedural
│   ├── html_wallpaper.rs         Rasterizador del subconjunto HTML/CSS/SVG
│   ├── frameskip.rs              Motor adaptativo global de frame-skip
│   ├── library.rs                Escáner y metadatos de juegos
│   ├── mod_store.rs              Catálogo, instalación ZIP y overlays
│   ├── import.rs                 Detección y migración de perfiles
│   ├── emulation.rs              Sesión, CLI, compatibilidad
│   └── ui/
│       ├── mod.rs                RomaslatorApp, AppTab, eframe::App
│       ├── menu_bar.rs           Menús, toolbar, barra lateral, estado y acciones
│       ├── game_bar.rs           Barra sobre el juego, F11/Ctrl+F11 y viewport
│       ├── game_artwork_view.rs  Modal «Arte del juego»
│       ├── benchmark_view.rs     Vista Rendimiento
│       ├── library_view.rs       Vista Biblioteca (cuadrícula/lista y menú contextual)
│       ├── options_view.rs       Vista del catálogo completo de opciones
│       ├── amiibo_view.rs        Vista del panel Amiibo
│       ├── advanced_graphics.rs  Vista Gráficos avanzados
│       ├── appearance_view.rs    Vista Colores y fondos
│       ├── mod_store_view.rs     Vista Mod Store
│       ├── system_view.rs        Vista Sistema y controles
│       ├── import_view.rs        Vista y asistente Importar perfil
│       └── logs_view.rs          Vista Registros e informe
└── docs/
    ├── ARQUITECTURA.md           Flujo de datos, capas y contratos
    ├── ARCHIVOS.md               Inventario de cada archivo y sección
    ├── FUNCIONES.md              Inventario de cada struct, enum y función
    └── INGENIERIA_INVERSA.md     Análisis técnico y decisiones de adaptación
```

## Documentación

- [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md) — capas, flujo de arranque, flujo de frame, persistencia y límites.
- [`docs/ARCHIVOS.md`](docs/ARCHIVOS.md) — cada archivo, sección, constante y asset.
- [`docs/FUNCIONES.md`](docs/FUNCIONES.md) — cada struct, enum, método y función pública con su contrato.
- [`docs/INGENIERIA_INVERSA.md`](docs/INGENIERIA_INVERSA.md) — arquitectura de referencia, decisiones de diseño y extras de Romaslator.
- [`TODO.md`](TODO.md) — núcleo nativo JIT, renderer, firmware, controles, redes y extras futuros.

## Datos de usuario

En Windows: `%LOCALAPPDATA%\romaslator\romaslator.json` (configuración), `%LOCALAPPDATA%\romaslator\` (saves, mods, cache, capturas, sdcard, arte y bóveda Amiibo) y `~\Romaslator Games` (ROMs). `%APPDATA%\romaslator` queda como unión al directorio local para compatibilidad con perfiles previos. La configuración se guarda de forma atómica vía `.json.tmp` + renombrado; si el JSON se corrompe se respalda a `.json.bak` y se restauran los valores por defecto. `--config <ruta>` redirige toda la configuración a otro archivo.

## Licencia

`GPL-3.0-only` — ver [`LICENSE`](LICENSE). El icono se adapta a partir de la imagen pública indicada en el expediente del proyecto; el resto del código y los assets son originales de Romaslator.
