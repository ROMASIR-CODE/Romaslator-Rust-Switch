# Romaslator

Frontend nativo de emulación para **Nintendo Switch / Switch 2** escrito en Rust, adaptado desde la ingeniería inversa y el estudio de las funcionalidades de **Lichii** (fork de Eden / yuzu / Sudachi / Eglantine). Interfaz estilo Lichii en **pino mate** personalizable, fondos configurables, Mod Store, importación de perfiles y **frame-skip genérico global adaptativo** integrado en *Gráficos avanzados*.

> Romaslator es un proyecto independiente. No está afiliado a Nintendo ni a Lichii. **No incluye juegos, firmware ni claves**: debes aportar tus propios archivos desde una consola y copias de las que dispongas legalmente.

## Estado del build

| Elemento | Estado |
|---|---|
| Lenguaje / edición | Rust 2021 (`rustc 1.99.1`, `cargo 1.99.1`) |
| Interfaz | `eframe 0.38.1` + `egui 0.38.1`, backend `glow` (OpenGL, sin Vulkan SDK para compilar) |
| Ejecutable | `target/release/romaslator.exe` (~11,4 MB en Windows x64) |
| Pruebas | `cargo test` → 20 pruebas unitarias, 0 fallos |
| Compilación | `cargo check --all-targets` y `cargo build --release` limpios, 0 warnings |
| Núcleo nativo CPU/GPU JIT | **No incluido**: se documenta en [`TODO.md`](TODO.md) y se conecta por descriptor JSON a `romaslator-core.exe` |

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
.\target\release\romaslator.exe -g "D:\Juegos\Titulo.nsp" -c "D:\config\romaslator.json" -f
```

En Windows con PowerShell 5.1 usa `;` en lugar de `&&` para encadenar comandos.

## Qué incluye

### 1. Interfaz estilo Lichii (barra de menús + barra lateral + 7 vistas)

- **Barra de menús** (`Archivo`, `Emulación`, `Ver`, `Herramientas`, `Ayuda`) y **barra de herramientas** configurable: `＋ Añadir juegos`, `↻ Escanear`, `▶ Iniciar` / `■ Detener` / `⏸ Pausa` / `▶ Reanudar`, `★ Favoritos`, `▦ Cuadrícula` / `☰ Lista`, tamaño de portada y buscador.
- **Barra lateral** inspirada en Lichii: filtros *Todos / Favoritos / Recientes* con contadores, atajos a las carpetas de juegos (con botón de adición y escaneo), modo de consola, acceso a herramientas, carpeta de guardados de Lichii y *Cargar guardados al lanzar*.
- **Cuadrícula de portadas 2:3** con caché de texturas, **vista de lista** compacta, menú contextual con clic derecho (*Iniciar*, favorito, guardados, mods, carpeta del juego, informe) y panel de detalles fijo en la parte inferior.

| Pestaña / vista | Módulo | Función |
|---|---|---|
| Biblioteca | `src/ui/library_view.rs` | Escaneo NSP/XCI/NRO/NCA/**NUP**, portadas 2:3, cuadrícula/lista, favoritos, búsqueda, menú contextual, detalles, ajustes por juego y apertura de carpetas |
| Gráficos avanzados | `src/ui/advanced_graphics.rs` | **Frame-skip genérico global**, escalado, upscaler (DLSS/FSR/Bilineal/Más cercano), frame generation, VSync, límite FPS, cachés, filtros, HDR, dithering, *GPU thread split*, *NX2 boost*, Fastmem, perfiles recomendados |
| Colores y fondos | `src/ui/appearance_view.rs` | 6 paletas boscosas (predeterminada *Pino Mate*) + editor RGB de los 11 slots de color, radio de tarjetas, brillo/glow, y control total del fondo |
| Mod Store | `src/ui/mod_store_view.rs` | Catálogo JSON integrado o importado, búsqueda por categoría, instalación ZIP con SHA256, activado por título, desinstalación |
| Sistema y controles | `src/ui/system_view.rs` | Switch 1 / Switch 2, región, idioma, audio, mando/movimiento, autoguardado, rutas, firmware/claves, ranuras de estado 1–8 |
| Importar perfil | `src/ui/import_view.rs` | Asistente de migración desde Lichii, Eden, yuzu, Sudachi y Ryujinx (`Keep Old Data`, `Move`, `Link`, `Start fresh`) |
| Registros y sesión | `src/ui/logs_view.rs` | Telemetría en vivo (FPS EMA, EMA ms, p95, saltos, presentados), log filtrable, editor de informe de compatibilidad |

### 2. Fondos de pantalla

`src/wallpaper.rs` + `src/html_wallpaper.rs`:

- **Pino mate uniforme** (`render_pine`, `PINE_RGB = [25, 56, 38]`), predeterminado: textura 8×8 sin animación ni repaints, coste prácticamente nulo y fondo enteramente verde pino mate.
- **Bosque nativo procedimental** (`render_forest`), opcional: textura 560×360, animación a 4 Hz con `dt` real y términos precalculados.
- **Imagen** PNG / JPEG / WebP / BMP.
- **GIF animado** hasta 120 fotogramas con retardo por fotograma.
- **HTML / CSS / SVG local** (`assets/wallpaper_forest.html` de ejemplo): variables CSS, `background-color`, `linear-gradient`, `radial-gradient`, `url()`, `<img src>` y `<rect>`/`<circle>`/`<ellipse>`; recarga automática al cambiar el archivo; las URLs externas se ignoran.
- Ajustes: opacidad, desenfoque, brillo, zoom, offset X/Y, tinte + intensidad, paralaje con el ratón, velocidad de animación y ajuste *Cover / Contain / Stretch / Tile*.

### 3. Frame-skip genérico global (sin tablas por juego)

Ubicado en **Gráficos avanzados** y ejecutado por `src/frameskip.rs`:

- Ventana deslizante de tiempos reales de entrega (16–512 muestras), **EMA** y **percentil p95** recalculado cada 8 frames.
- **Histeresis** en ms + rachas de frames lentos/rápidos para subir/bajar la cadencia sin oscilación.
- **Spike boost** sobre p95, modos `Off`, `Manual`, `Auto`, `AutoAggressive`, `Eco`.
- **Compensación de delta-time**: el tiempo acumulado durante los frames saltados se entrega al frame presentado; la simulación no se frena.
- **Input-latency guard**: amplía el presupuesto un 15 % cuando hay entrada activa.
- **Aprendizaje por título**: perfil EMA de saltos por `title_id` (hasta 512 títulos) usado como *warm start* al arrancar.
- Límite efectivo derivado de `target_fps` y `min_fps_floor` (`effective_max_skip`), tope 12.

### 4. Mod Store

`src/mod_store.rs` + `assets/mod_catalog.json` (6 entradas iniciales): categorías Gráficos, Rendimiento, Jugabilidad, Traducción, Trucos, Framework y Audio; instalación atómica en directorio `.tmp_*` con verificación SHA256, límite de 512 MB comprimidos / 2 GB descomprimidos / 4096 entradas, saneamiento de rutas contra *path traversal*, activado global o por `title_id`, y capa de rutas efectivas que respeta también la estructura `load/<TITLE_ID>` de Lichii/Eden.

### 5. Sesión de emulación

`src/emulation.rs` construye `CoreSettings` (global + overrides por juego) y escribe `cache/launch_<TITLE_ID>.json`. Si `romaslator-core.exe` está junto al ejecutable, lo lanza con `--descriptor`; si no, arranca el arnés integrado de ritmo y perfilado (que ejercita el motor de frame-skip y la telemetría). Incluye inspección de firmware/claves, ranuras de guardado JSON, informe de compatibilidad y parsing de CLI equivalente al de Lichii.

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
│   ├── main.rs                   Punto de entrada del ejecutable
│   ├── lib.rs                    Declaración de los 11 módulos núcleo + ui
│   ├── config.rs                 Configuración persistente y rutas
│   ├── core_bridge.rs            Puente al núcleo nativo, INI fusionado y lanzamiento
│   ├── theme.rs                  Paletas boscosas y estilo egui
│   ├── wallpaper.rs              Motor de fondos y bosque procedural
│   ├── html_wallpaper.rs         Rasterizador del subconjunto HTML/CSS/SVG
│   ├── frameskip.rs              Motor adaptativo global de frame-skip
│   ├── library.rs                Escáner y metadatos de juegos
│   ├── mod_store.rs              Catálogo, instalación ZIP y overlays
│   ├── import.rs                 Detección y migración de perfiles
│   ├── emulation.rs              Sesión, descriptor, CLI, compatibilidad
│   └── ui/
│       ├── mod.rs                RomaslatorApp, AppTab, eframe::App
│       ├── menu_bar.rs           Menús, toolbar, barra lateral, estado y acciones
│       ├── library_view.rs       Vista Biblioteca (cuadrícula/lista y menú contextual)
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
    └── INGENIERIA_INVERSA.md     Análisis de Lichii y adaptación a Rust
```

## Documentación

- [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md) — capas, flujo de arranque, flujo de frame, persistencia y límites.
- [`docs/ARCHIVOS.md`](docs/ARCHIVOS.md) — cada archivo, sección, constante y asset.
- [`docs/FUNCIONES.md`](docs/FUNCIONES.md) — cada struct, enum, método y función pública con su contrato.
- [`docs/INGENIERIA_INVERSA.md`](docs/INGENIERIA_INVERSA.md) — referencias de Lichii, decisiones de adaptación y extras.
- [`TODO.md`](TODO.md) — núcleo nativo JIT, renderer, firmware, controles, redes y extras futuros.

## Datos de usuario

En Windows: `%APPDATA%\romaslator\romaslator.json` (configuración), `%LOCALAPPDATA%\romaslator\` (saves, mods, cache, capturas, sdcard) y `~\Romaslator Games` (ROMs). La configuración se guarda de forma atómica vía `.json.tmp` + renombrado; si el JSON se corrompe se respalda a `.json.bak` y se restauran los valores por defecto. `--config <ruta>` redirige toda la configuración a otro archivo.

## Licencia

`GPL-3.0-only` — ver [`LICENSE`](LICENSE). El icono se adapta a partir de la imagen pública indicada en el expediente del proyecto; el resto del código y los assets son originales de Romaslator.
