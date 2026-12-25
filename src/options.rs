//! Declarative catalogue of every configuration key exposed by the emulated
//! console core, grouped by INI section with Spanish labels and typed widgets.
//!
//! Romaslator loads the effective values from the base profile on first run,
//! persists user edits in `AppConfig::core_options` and writes them back to the
//! generated launch INI. `[UI]` is catalogued for reference but owned by the
//! Romaslator interface and never forwarded to the core.

use crate::icons::Icon;
use std::collections::HashMap;

pub const AUDIO_ENGINES: &[&str] = &["Auto", "Cubeb", "SDL3", "Null"];
pub const AUDIO_CANONICAL: &[&str] = &["auto", "cubeb", "sdl3", "null"];
pub const RESOLUTION: &[&str] = &[
    "0.25x", "0.5x", "0.75x", "1x", "1.25x", "1.5x", "2x", "3x", "4x", "5x", "6x", "7x", "8x",
];
pub const SCALING_FILTER: &[&str] = &[
    "Más cercano", "Bilineal", "Bicúbico", "Gaussiano", "Lanczos", "ScaleForce", "FSR",
    "Área", "Tangente cero", "B-Spline", "Mitchell", "Spline1", "MMPX", "SGSR", "SGSR Edge", "FSR 3",
];
pub const VSYNC: &[&str] = &["Inmediato", "Mailbox", "FIFO", "FIFO relajado"];
pub const ASPECT: &[&str] = &["16:9", "4:3", "21:9", "16:10", "Estirar"];
pub const BACKEND: &[&str] = &["OpenGL GLSL", "Vulkan", "Null", "OpenGL GLASM", "OpenGL SPIRV"];
pub const FULLSCREEN: &[&str] = &["Sin bordes", "Exclusiva"];
pub const FRAME_PACING: &[&str] = &["Automático", "30 FPS", "60 FPS", "90 FPS", "120 FPS"];
pub const VRAM_MODE: &[&str] = &["Conservador", "Agresivo"];
pub const GPU_ACCURACY: &[&str] = &["Baja", "Alta"];
pub const DMA_ACCURACY: &[&str] = &["Predeterminado", "Seguro", "Inseguro"];
pub const FENCE_BEHAVIOR: &[&str] = &["Predeterminado", "Inmediato", "Equilibrado", "Preciso"];
pub const COMPUTE_MARK: &[&str] = &["Automático", "Completo"];
pub const ASTC_DECODE: &[&str] = &["CPU", "GPU", "CPU asíncrona"];
pub const ASTC_RECOMPRESSION: &[&str] = &["Sin comprimir", "BC1", "BC3"];
pub const ASYNC_DRAWS: &[&str] = &["Esperar", "Acotado", "Omitir"];
pub const PRECACHE: &[&str] = &["Desactivado", "Preguntar", "Siempre"];
pub const UNSWIZZLE: &[&str] = &["Muy bajo", "Bajo", "Normal", "Medio", "Alto"];
pub const DYN_STATE: &[&str] = &["Desactivado", "EDS1", "EDS2", "EDS3"];
pub const MESH_SHADERS: &[&str] = &["Automático", "Nativo", "Compute"];
pub const HDR_MODE: &[&str] = &["Desactivado", "Activado", "Automático"];
pub const HDR_SWAPCHAIN: &[&str] = &["HDR10", "scrGB"];
pub const NVDEC: &[&str] = &["Desactivado", "CPU", "GPU"];
pub const DLSS_QUALITY: &[&str] = &["Automática", "Nativa", "Calidad", "Equilibrada", "Rendimiento", "Ultra rendimiento"];
pub const DLSS_PRESET: &[&str] = &["M", "NVIDIA", "E", "F", "J", "K", "L"];
pub const FRAME_GEN_TYPE: &[&str] = &["LSFG", "Flujo óptico", "NVIDIA DLSS-G", "FlyHigh"];
pub const AA: &[&str] = &["Ninguno", "FXAA", "SMAA"];
pub const OOT_AA: &[&str] = &["Del juego", "Sin nitidez"];
pub const ANISOTROPY: &[&str] = &["Automático", "Predeterminado", "2x", "4x", "8x", "16x"];
pub const CPU_BACKEND: &[&str] = &["Dynarmic", "NCE", "Hypervisor"];
pub const CPU_ACCURACY: &[&str] = &["Automática", "Precisa", "Insegura", "Paranoica", "Depuración"];
pub const MEMORY_LAYOUT: &[&str] = &["4 GB", "6 GB", "8 GB", "10 GB", "12 GB"];
pub const APPLET_MODE: &[&str] = &["HLE", "LLE", "Desactivado"];
pub const GPU_LOG_LEVEL: &[&str] = &["Desactivado", "Errores", "Estándar", "Detallado", "Todo"];
pub const IR_DEVICE: &[&str] = &["auto"];
pub const IR_CANONICAL: &[&str] = &["auto"];
pub const TOUCH_MAP: &[&str] = &["Predeterminado", "Izquierda", "Derecha", "Ambas"];
pub const TIMEZONE: &[&str] = &[
    "Automático", "Predeterminado", "CET", "CST6CDT", "Cuba", "EET", "Egipto", "Eire", "EST",
    "EST5EDT", "GB", "GB-Eire", "GMT", "GMT+0", "GMT-0", "GMT0", "Greenwich", "Hongkong", "HST",
    "Islandia", "Irán", "Israel", "Jamaica", "Japón", "Kwajalein", "Libia", "MET", "MST",
    "MST7MDT", "Navajo", "NZ", "NZ-CHAT", "Polonia", "Portugal", "PRC", "PST8PDT", "ROC", "ROK",
    "Singapur", "Turquía", "UCT", "Universal", "UTC", "W-SU", "WET", "Zulu",
];
pub const LANGUAGE: &[&str] = &[
    "Japonés", "Inglés (EE. UU.)", "Francés", "Alemán", "Italiano", "Español", "Chino", "Coreano",
    "Neerlandés", "Portugués", "Ruso", "Chino (Taiwán)", "Inglés (Reino Unido)",
    "Francés (Canadá)", "Español (Latinoamérica)", "Chino simplificado", "Chino tradicional",
    "Portugués (Brasil)", "Polaco", "Tailandés",
];
pub const REGION: &[&str] = &["Japón", "EE. UU.", "Europa", "Australia", "China", "Corea", "Taiwán"];
pub const CONFIRM_STOP: &[&str] = &["Siempre", "Según el juego", "Nunca"];
pub const UPDATE_CHANNEL: &[&str] = &["Estable", "Prueba"];

#[derive(Debug, Clone, Copy)]
pub enum OptionKind {
    Bool,
    Int { min: i64, max: i64, step: i64 },
    Float { min: f32, max: f32, step: f32 },
    Enum { labels: &'static [&'static str], canonical: &'static [&'static str] },
    Text,
}

impl OptionKind {
    pub fn en(labels: &'static [&'static str]) -> Self {
        Self::Enum { labels, canonical: &[] }
    }
}

#[derive(Debug, Clone)]
pub struct OptionSpec {
    pub section: &'static str,
    pub key: String,
    pub label: String,
    pub desc: &'static str,
    pub icon: Icon,
    pub kind: OptionKind,
}

#[derive(Debug, Clone)]
pub struct OptionGroup {
    pub name: &'static str,
    pub section: &'static str,
    pub icon: Icon,
    pub applies_to_core: bool,
    pub options: Vec<OptionSpec>,
}

pub fn opt_key(section: &str, key: &str) -> String {
    format!("{section}/{key}")
}

macro_rules! b {
    ($sec:expr, $key:expr, $label:expr, $desc:expr, $icon:expr) => {
        OptionSpec { section: $sec, key: $key.into(), label: $label.into(), desc: $desc, icon: $icon, kind: OptionKind::Bool }
    };
}
macro_rules! i {
    ($sec:expr, $key:expr, $label:expr, $desc:expr, $icon:expr, $min:expr, $max:expr, $step:expr) => {
        OptionSpec { section: $sec, key: $key.into(), label: $label.into(), desc: $desc, icon: $icon,
            kind: OptionKind::Int { min: $min, max: $max, step: $step } }
    };
}
macro_rules! f {
    ($sec:expr, $key:expr, $label:expr, $desc:expr, $icon:expr, $min:expr, $max:expr, $step:expr) => {
        OptionSpec { section: $sec, key: $key.into(), label: $label.into(), desc: $desc, icon: $icon,
            kind: OptionKind::Float { min: $min, max: $max, step: $step } }
    };
}
macro_rules! e {
    ($sec:expr, $key:expr, $label:expr, $desc:expr, $icon:expr, $vals:expr) => {
        OptionSpec { section: $sec, key: $key.into(), label: $label.into(), desc: $desc, icon: $icon,
            kind: OptionKind::en($vals) }
    };
}
macro_rules! ec {
    ($sec:expr, $key:expr, $label:expr, $desc:expr, $icon:expr, $vals:expr, $canon:expr) => {
        OptionSpec { section: $sec, key: $key.into(), label: $label.into(), desc: $desc, icon: $icon,
            kind: OptionKind::Enum { labels: $vals, canonical: $canon } }
    };
}
macro_rules! t {
    ($sec:expr, $key:expr, $label:expr, $desc:expr, $icon:expr) => {
        OptionSpec { section: $sec, key: $key.into(), label: $label.into(), desc: $desc, icon: $icon, kind: OptionKind::Text }
    };
}

fn group(name: &'static str, section: &'static str, icon: Icon, applies_to_core: bool, options: Vec<OptionSpec>) -> OptionGroup {
    OptionGroup { name, section, icon, applies_to_core, options }
}

/// Full option catalogue mirroring every key of the console's INI profile.
pub fn catalog() -> Vec<OptionGroup> {
    vec![
        // --- Renderer ---
        group("Renderizado", "Renderer", Icon::Display, true, vec![
            ec!("Renderer", "backend", "Motor gráfico", "API usada por el núcleo; Vulkan es la recomendada", Icon::Display, BACKEND, &["0", "1", "2", "3", "4"]),
            e!("Renderer", "resolution_setup", "Resolución interna", "Escala de renderizado del juego", Icon::Display, RESOLUTION),
            e!("Renderer", "scaling_filter", "Filtro de escalado", "Filtro al ampliar la imagen a pantalla completa", Icon::Contrast, SCALING_FILTER),
            e!("Renderer", "anti_aliasing", "Antialiasing", "Suavizado de bordes", Icon::Contrast, AA),
            e!("Renderer", "aspect_ratio", "Relación de aspecto", "Proporción de la imagen presentada", Icon::Display, ASPECT),
            e!("Renderer", "vsync", "Sincronización vertical", "Modo de presentación de fotogramas", Icon::Clock, VSYNC),
            i!("Renderer", "fps_limit", "Límite de FPS", "Fotogramas por segundo objetivo", Icon::Clock, 15, 240, 1),
            i!("Renderer", "nx2_frame_rate_limit", "Límite FPS Switch 2", "Tope específico para juegos de Switch 2", Icon::Clock, 30, 144, 1),
            e!("Renderer", "fullscreen_mode", "Modo de pantalla completa", "Ventana sin bordes o presentación exclusiva", Icon::Expand, FULLSCREEN),
            e!("Renderer", "frame_pacing_mode", "Ritmo de fotogramas", "Cadencia de presentación", Icon::Clock, FRAME_PACING),
            b!("Renderer", "async_presentation", "Presentación asíncrona", "Presenta fotogramas sin bloquear la CPU de emulación", Icon::Bolt),
            b!("Renderer", "use_asynchronous_gpu_emulation", "GPU asíncrona", "Ejecuta la emulación de GPU en otro hilo", Icon::Chip),
            b!("Renderer", "use_asynchronous_shaders", "Compilación asíncrona de shaders", "Evita pausas al compilar shaders por primera vez", Icon::Bolt),
            b!("Renderer", "use_disk_shader_cache", "Caché de shaders en disco", "Reutiliza shaders compilados entre sesiones", Icon::Save),
            b!("Renderer", "use_vulkan_driver_pipeline_cache", "Caché de pipelines Vulkan", "Acelera el arranque con el driver del sistema", Icon::Save),
            b!("Renderer", "pin_gpu_threads", "Fijar hilos de GPU", "Reserva hilos dedicados para la GPU", Icon::Chip),
            b!("Renderer", "render_thread", "Hilo de renderizado", "Separa el renderizado de la presentación", Icon::Chip),
            b!("Renderer", "use_graphics_pipeline_library", "Biblioteca de pipelines", "Usa pipeline library de Vulkan", Icon::Chip),
            b!("Renderer", "vertex_input_dynamic_state", "Estado dinámico de vértices", "Reduce cambios de estado Vulkan", Icon::Bolt),
            b!("Renderer", "use_reactive_flushing", "Vaciado reactivo", "Sincroniza recursos de GPU bajo demanda", Icon::Bolt),
            b!("Renderer", "barrier_feedback_loops", "Barreras en bucles de realimentación", "Corrección de barreras para efectos de pantalla", Icon::Wrench),
            b!("Renderer", "use_video_framerate", "Tasa de vídeo del juego", "Respeta la frecuencia de vídeo declarada por el juego", Icon::Clock),
            b!("Renderer", "frame_gen", "Generación de fotogramas", "Interpola fotogramas adicionales", Icon::Bolt),
            e!("Renderer", "frame_gen_type", "Método de generación", "Algoritmo de interpolación", Icon::Bolt, FRAME_GEN_TYPE),
            i!("Renderer", "frame_gen_multiplier", "Multiplicador de generación", "Fotogramas generados por cada fotograma real", Icon::Bolt, 1, 4, 1),
            i!("Renderer", "frame_gen_target_rate", "Objetivo de generación", "FPS objetivo del interpolador (0 = automático)", Icon::Clock, 0, 240, 1),
            b!("Renderer", "frame_gen_flow_scale_auto", "Escala de flujo automática", "Ajusta el vector de movimiento automáticamente", Icon::Bolt),
            i!("Renderer", "frame_gen_flow_scale", "Escala de flujo", "Intensidad del vector de movimiento", Icon::Bolt, 0, 200, 1),
            i!("Renderer", "frame_gen_queue_target", "Cola de generación", "Profundidad de la cola del interpolador", Icon::Bolt, 0, 16, 1),
            b!("Renderer", "frame_gen_flyhigh_protect_hud", "Proteger HUD (FlyHigh)", "Evita artefactos sobre la interfaz del juego", Icon::Eye),
            b!("Renderer", "frame_gen_flyhigh_precise_motion", "Movimiento preciso (FlyHigh)", "Mayor exactitud en el estimado de movimiento", Icon::Eye),
            b!("Renderer", "frame_gen_flyhigh_gpu_priority", "Prioridad de GPU (FlyHigh)", "Prioriza el interpolador en la GPU", Icon::Chip),
            b!("Renderer", "frame_gen_dump_flow", "Volcar mapa de flujo", "Diagnóstico del vector de movimiento", Icon::Logs),
            b!("Renderer", "game_dlss_network", "Red DLSS del juego", "Permite descargar el modelo DLSS del juego", Icon::Cloud),
            b!("Renderer", "nvidia_dlss", "DLSS de NVIDIA", "Activa DLSS en tarjetas compatibles", Icon::Bolt),
            e!("Renderer", "nvidia_dlss_quality", "Calidad DLSS", "Perfil de calidad de DLSS", Icon::Bolt, DLSS_QUALITY),
            e!("Renderer", "nvidia_dlss_preset", "Preajuste DLSS", "Modelo predefinido de DLSS", Icon::Bolt, DLSS_PRESET),
            i!("Renderer", "fsr_sharpening_slider", "Nitidez FSR", "Intensidad de nitidez del escalado FSR", Icon::Contrast, 0, 100, 1),
            b!("Renderer", "ocarina_fsr", "FSR para Ocarina", "Ajuste específico para ese título", Icon::Game),
            b!("Renderer", "amd_fsr4", "FSR 4 (AMD)", "Activa FSR 4 cuando el driver lo ofrece", Icon::Bolt),
            e!("Renderer", "hdr_mode", "HDR", "Modo de rango dinámico alto", Icon::Contrast, HDR_MODE),
            e!("Renderer", "hdr_swapchain", "Cadena de intercambio HDR", "Espacio de color de la cadena HDR", Icon::Contrast, HDR_SWAPCHAIN),
            f!("Renderer", "hdr_reference_white", "Blanco de referencia HDR", "Nits del blanco de referencia", Icon::Contrast, 0.0, 1000.0, 1.0),
            f!("Renderer", "hdr_peak_luminance", "Luminancia pico HDR", "Nits máximos del panel", Icon::Contrast, 0.0, 4000.0, 10.0),
            i!("Renderer", "bg_red", "Fondo rojo", "Componente roja del color de fondo", Icon::Palette, 0, 255, 1),
            i!("Renderer", "bg_green", "Fondo verde", "Componente verde del color de fondo", Icon::Palette, 0, 255, 1),
            i!("Renderer", "bg_blue", "Fondo azul", "Componente azul del color de fondo", Icon::Palette, 0, 255, 1),
            e!("Renderer", "gpu_accuracy", "Precisión de GPU", "Nivel de precisión de la emulación gráfica", Icon::Chip, GPU_ACCURACY),
            e!("Renderer", "nvdec_emulation", "Decodificación NVDEC", "Aceleración de vídeo del juego", Icon::Display, NVDEC),
            e!("Renderer", "dma_accuracy", "Precisión DMA", "Exactitud de las transferencias de memoria", Icon::Chip, DMA_ACCURACY),
            e!("Renderer", "gpu_fence_behavior", "Comportamiento de barreras GPU", "Sincronización de vallas de GPU", Icon::Chip, FENCE_BEHAVIOR),
            e!("Renderer", "native_compute_write_mark", "Marcado de escritura compute", "Optimización de escrituras compute", Icon::Chip, COMPUTE_MARK),
            e!("Renderer", "vram_usage_mode", "Uso de VRAM", "Reserva de memoria de vídeo", Icon::Chip, VRAM_MODE),
            e!("Renderer", "max_anisotropy", "Filtrado anisótropo", "Nivel máximo de anisotropía", Icon::Contrast, ANISOTROPY),
            i!("Renderer", "accelerate_astc", "Aceleración ASTC", "Descarga de compresión ASTC", Icon::Bolt, 0, 3, 1),
            e!("Renderer", "astc_recompression", "Recompresión ASTC", "Formato de recompresión de texturas", Icon::Chip, ASTC_RECOMPRESSION),
            e!("Renderer", "native_async_draws", "Draws asíncronos nativos", "Gestión de listas de dibujo asíncronas", Icon::Chip, ASYNC_DRAWS),
            i!("Renderer", "native_pipeline_wait_ms", "Espera de pipeline (ms)", "Tiempo máximo de espera antes de crear un pipeline", Icon::Clock, 0, 100, 1),
            b!("Renderer", "skip_unbuilt_mesh_draws", "Omitir draws de malla sin compilar", "Evita esperas por mallas no preparadas", Icon::Bolt),
            e!("Renderer", "precache_shaders", "Precarga de shaders", "Cuándo compilar la caché de shaders", Icon::Bolt, PRECACHE),
            b!("Renderer", "build_all_cached_shaders", "Compilar toda la caché", "Compila todos los shaders almacenados al arrancar", Icon::Bolt),
            b!("Renderer", "enable_compute_pipelines", "Pipelines compute", "Habilita pipelines compute nativos", Icon::Chip),
            e!("Renderer", "gpu_unswizzle_texture_size", "Tamaño de textura unswizzle", "Bloque de textura para desorganización", Icon::Chip, UNSWIZZLE),
            e!("Renderer", "gpu_unswizzle_stream_size", "Flujo de unswizzle", "Tamaño del flujo de desorganización", Icon::Chip, UNSWIZZLE),
            e!("Renderer", "gpu_unswizzle_chunk_size", "Fragmento de unswizzle", "Tamaño del fragmento de desorganización", Icon::Chip, UNSWIZZLE),
            b!("Renderer", "gpu_unswizzle_enabled", "Unswizzle de GPU", "Desorganización acelerada en GPU", Icon::Chip),
            e!("Renderer", "dyna_state", "Estado dinámico", "Nivel de estado dinámico de Vulkan", Icon::Chip, DYN_STATE),
            i!("Renderer", "sample_shading_fraction", "Fraction de sombreado", "Muestreo de sombreado por píxel", Icon::Contrast, 0, 4, 1),
            e!("Renderer", "mesh_shaders", "Mesh shaders", "Modo de mesh shaders", Icon::Chip, MESH_SHADERS),
            b!("Renderer", "sync_memory_operations", "Operaciones de memoria síncronas", "Fuerza barreras estrictas de memoria", Icon::Chip),
            b!("Renderer", "force_max_clock", "Reloj máximo de GPU", "Solicita el reloj máximo al driver", Icon::Bolt),
            b!("Renderer", "skip_cpu_inner_invalidation", "Omitir invalidación interna de CPU", "Reduce invalidaciones de caché", Icon::Bolt),
            b!("Renderer", "fix_bloom_effects", "Corregir bloom", "Corrección del efecto de bloom", Icon::Eye),
            b!("Renderer", "emulate_bgr565", "Emular BGR565", "Emulación exacta del formato BGR565", Icon::Eye),
            b!("Renderer", "mkw_30fps", "Mario Kart Wii 30 FPS", "Parche de 30 FPS para ese título", Icon::Game),
            b!("Renderer", "mkw_60fps", "Mario Kart Wii 60 FPS", "Parche de 60 FPS para ese título", Icon::Game),
            b!("Renderer", "mkw_60fps_fallback", "Mario Kart Wii 60 FPS fallback", "Respaldo del parche de 60 FPS", Icon::Game),
            b!("Renderer", "mkw_dynamic_fps", "Mario Kart Wii FPS dinámico", "Ajuste dinámico de FPS", Icon::Game),
            b!("Renderer", "hyrule_dynamic_fps", "Hyrule FPS dinámico", "Ajuste dinámico para ese título", Icon::Game),
            b!("Renderer", "hyrule_30fps", "Hyrule 30 FPS", "Bloqueo a 30 FPS para ese título", Icon::Game),
            e!("Renderer", "oot_anti_aliasing", "Antialiasing OoT", "Modo de antialiasing para ese título", Icon::Eye, OOT_AA),
            b!("Renderer", "post_shader_enabled", "Post-procesado", "Activa la cadena de shaders de post-procesado", Icon::Palette),
            t!("Renderer", "post_shader_chain", "Cadena de post-shaders", "Ruta del archivo de cadena de shaders", Icon::Palette),
            t!("Renderer", "post_shader_preset", "Preajuste de post-shaders", "Nombre del preajuste activo", Icon::Palette),
            b!("Renderer", "debug", "Depuración de renderizado", "Mensajes de diagnóstico de la GPU", Icon::Wrench),
            b!("Renderer", "shader_feedback", "Realimentación de shaders", "Diagnóstico de compilación de shaders", Icon::Wrench),
            b!("Renderer", "nsight_aftermath", "Nsight Aftermath", "Captura de errores de GPU de NVIDIA", Icon::Wrench),
            b!("Renderer", "disable_shader_loop_safety_checks", "Desactivar comprobación de bucles", "Omite la protección contra bucles infinitos en shaders", Icon::Wrench),
            b!("Renderer", "renderdoc_hotkey", "Atajo de RenderDoc", "Permite capturar fotogramas con RenderDoc", Icon::Wrench),
            b!("Renderer", "disable_buffer_reorder", "Desactivar reordenación de búferes", "Omite reordenación de búferes de GPU", Icon::Wrench),
            i!("Renderer", "vulkan_device", "Dispositivo Vulkan", "Índice de GPU Vulkan (0 = automático)", Icon::Chip, 0, 16, 1),
        ]),
        // --- Core ---
        group("Núcleo", "Core", Icon::Chip, true, vec![
            b!("Core", "use_multi_core", "Multinúcleo", "Ejecuta CPU y GPU en hilos separados", Icon::Chip),
            e!("Core", "memory_layout_mode", "Distribución de memoria", "Tamaño de la memoria del sistema emulado", Icon::Chip, MEMORY_LAYOUT),
            b!("Core", "use_speed_limit", "Limitar velocidad", "Mantiene la velocidad de emulación a 100%", Icon::Clock),
            i!("Core", "speed_limit", "Velocidad normal (%)", "Porcentaje de velocidad de emulación", Icon::Clock, 1, 500, 1),
            i!("Core", "slow_speed_limit", "Velocidad lenta (%)", "Velocidad al mantener la tecla lenta", Icon::Clock, 1, 500, 1),
            i!("Core", "turbo_speed_limit", "Velocidad turbo (%)", "Velocidad al mantener la tecla turbo", Icon::Clock, 1, 500, 1),
            b!("Core", "sync_core_speed", "Sincronizar velocidad del núcleo", "Sincroniza los hilos del núcleo", Icon::Clock),
        ]),
        // --- Cpu ---
        group("Procesador", "Cpu", Icon::Chip, true, vec![
            e!("Cpu", "cpu_backend", "Backend de CPU", "Intérprete/JIT de CPU", Icon::Chip, CPU_BACKEND),
            e!("Cpu", "cpu_accuracy", "Precisión de CPU", "Nivel de exactitud de la CPU emulada", Icon::Chip, CPU_ACCURACY),
            b!("Cpu", "use_custom_cpu_ticks", "Ticks de CPU personalizados", "Usa un valor manual de ticks por segundo", Icon::Clock),
            i!("Cpu", "cpu_ticks", "Ticks de CPU", "Ciclos emulados por segundo", Icon::Clock, 1000, 100000, 500),
            b!("Cpu", "cpuopt_page_tables", "Optimizar tablas de páginas", "Aceleración de traducción de direcciones", Icon::Bolt),
            b!("Cpu", "cpuopt_block_linking", "Enlace de bloques", "Enlaza bloques JIT contiguos", Icon::Bolt),
            b!("Cpu", "cpuopt_return_stack_buffer", "Pila de retornos", "Predicción de retornos en el JIT", Icon::Bolt),
            b!("Cpu", "cpuopt_fast_dispatcher", "Despachador rápido", "Despacho JIT optimizado", Icon::Bolt),
            b!("Cpu", "cpuopt_context_elimination", "Eliminación de contexto", "Reduce cargas de contexto innecesarias", Icon::Bolt),
            b!("Cpu", "cpuopt_const_prop", "Propagación de constantes", "Optimización de constantes en el JIT", Icon::Bolt),
            b!("Cpu", "cpuopt_misc_ir", "Optimizaciones IR", "Optimizaciones diversas de representación intermedia", Icon::Bolt),
            b!("Cpu", "cpuopt_reduce_misalign_checks", "Reducir comprobaciones de alineación", "Omite comprobaciones de alineación frecuentes", Icon::Bolt),
            b!("Cpu", "cpuopt_fastmem", "Memoria rápida", "Acceso directo a la memoria del huésped", Icon::Bolt),
            b!("Cpu", "cpuopt_fastmem_exclusives", "Exclusivas en memoria rápida", "Optimiza operaciones exclusivas", Icon::Bolt),
            b!("Cpu", "cpuopt_recompile_exclusives", "Recompilar exclusivas", "Recompila bloques con instrucciones exclusivas", Icon::Bolt),
            b!("Cpu", "cpuopt_ignore_memory_aborts", "Ignorar abortos de memoria", "Omite comprobaciones de aborto de memoria", Icon::Bolt),
            b!("Cpu", "cpuopt_unsafe_host_mmu", "MMU de anfitrión insegura", "Usa la MMU del sistema anfitrión", Icon::Wrench),
            b!("Cpu", "cpuopt_unsafe_unfuse_fma", "Separar FMA", "Descompone operaciones fusionadas", Icon::Wrench),
            b!("Cpu", "cpuopt_unsafe_reduce_fp_error", "Reducir error de coma flotante", "Menos comprobaciones de precisión de coma flotante", Icon::Wrench),
            b!("Cpu", "cpuopt_unsafe_ignore_standard_fpcr", "Ignorar FPSCR estándar", "Omite actualizaciones del registro de control de coma flotante", Icon::Wrench),
            b!("Cpu", "cpuopt_unsafe_inaccurate_nan", "NaN inexacto", "No distingue NaN señalizantes", Icon::Wrench),
            b!("Cpu", "cpuopt_unsafe_fastmem_check", "Comprobación rápida insegura", "Reduce comprobaciones de memoria rápida", Icon::Wrench),
            b!("Cpu", "cpuopt_unsafe_ignore_global_monitor", "Ignorar monitor global", "Omite el monitor de coherencia global", Icon::Wrench),
            b!("Cpu", "yield_backoff", "Retardo en espera", "Reduce el consumo de CPU en espera", Icon::Clock),
            b!("Cpu", "static_cpu", "CPU estática", "Desactiva cambios dinámicos de CPU", Icon::Chip),
        ]),
        // --- Audio ---
        group("Audio", "Audio", Icon::Audio, true, vec![
            ec!("Audio", "output_engine", "Motor de audio", "Backend de salida de sonido", Icon::Audio, AUDIO_ENGINES, AUDIO_CANONICAL),
            t!("Audio", "output_device", "Dispositivo de salida", "Nombre del dispositivo de audio; auto = predeterminado", Icon::Audio),
            t!("Audio", "input_device", "Dispositivo de entrada", "Nombre del micrófono; auto = predeterminado", Icon::Audio),
            i!("Audio", "volume", "Volumen (%)", "Volumen general del juego", Icon::Audio, 0, 100, 1),
            b!("Audio", "audio_muted", "Silenciar", "Silencia toda la salida de audio", Icon::Audio),
            b!("Audio", "muteWhenInBackground", "Silenciar en segundo plano", "Silencia el audio cuando la ventana no tiene foco", Icon::Audio),
        ]),
        // --- System ---
        group("Sistema", "System", Icon::Settings, true, vec![
            i!("System", "language_index", "Idioma", "Idioma del sistema emulado", Icon::Settings, 0, 19, 1),
            i!("System", "region_index", "Región", "Región del sistema emulado", Icon::Settings, 0, 6, 1),
            e!("System", "time_zone_index", "Zona horaria", "Zona horaria del reloj interno", Icon::Clock, TIMEZONE),
            t!("System", "device_name", "Nombre del dispositivo", "Nombre visible del sistema emulado", Icon::Settings),
            i!("System", "current_user", "Usuario activo", "Índice de la cuenta de usuario (0..7)", Icon::Settings, 0, 7, 1),
            b!("System", "use_docked_mode", "Modo de consola (Docked/Handheld)", "Docked 1080p o Handheld 720p", Icon::Display),
            i!("System", "fast_cpu_time", "Tiempo CPU rápido", "Aceleración del reloj de CPU del sistema", Icon::Clock, 0, 10, 1),
            i!("System", "fast_gpu_time", "Tiempo GPU rápido", "Aceleración del reloj de GPU del sistema", Icon::Clock, 0, 10, 1),
            b!("System", "custom_rtc_enabled", "Reloj personalizado", "Fija una fecha y hora manuales", Icon::Clock),
            i!("System", "custom_rtc_offset", "Desplazamiento del reloj", "Segundos de desplazamiento del reloj interno", Icon::Clock, -1000000000, 1000000000, 60),
            b!("System", "rng_seed_enabled", "Semilla aleatoria fija", "Reproducibilidad de generación de números aleatorios", Icon::Wrench),
            i!("System", "rng_seed", "Valor de semilla", "Semilla usada cuando está activada", Icon::Wrench, 0, 4294967295, 1),
            // System/sound_index is pinned to 0 by Romaslator: no UI tones on menu actions.
        ]),
        // --- Data%20Storage ---
        group("Almacenamiento", "Data%20Storage", Icon::Folder, true, vec![
            t!("Data%20Storage", "nand_directory", "Directorio NAND", "Ruta de la memoria interna emulada", Icon::Folder),
            t!("Data%20Storage", "sdmc_directory", "Directorio tarjeta SD", "Ruta de la tarjeta SD emulada", Icon::Folder),
            t!("Data%20Storage", "load_directory", "Directorio de contenido", "Ruta de actualizaciones y DLC", Icon::Folder),
            t!("Data%20Storage", "dump_directory", "Directorio de volcados", "Ruta de los volcados del juego", Icon::Folder),
            t!("Data%20Storage", "tas_directory", "Directorio TAS", "Ruta de grabaciones de entrada", Icon::Folder),
            t!("Data%20Storage", "save_directory", "Directorio de guardados", "Ruta de guardados externos", Icon::Save),
            b!("Data%20Storage", "use_virtual_sd", "Tarjeta SD virtual", "Crea una tarjeta SD dentro del directorio de datos", Icon::Folder),
            b!("Data%20Storage", "gamecard_inserted", "Tarjeta de juego insertada", "Simula un cartucho físico insertado", Icon::Game),
            b!("Data%20Storage", "gamecard_current_game", "Cartucho = juego actual", "Usa el juego cargado como cartucho", Icon::Game),
            t!("Data%20Storage", "gamecard_path", "Ruta del cartucho", "Archivo del juego insertado como cartucho", Icon::Game),
            b!("Data%20Storage", "ext_content_from_game_dirs", "Contenido externo junto al juego", "Busca actualizaciones y DLC en la carpeta del juego", Icon::FolderSync),
        ]),
        // --- Controls ---
        group("Controles", "Controls", Icon::Controller, true, vec![
            b!("Controls", "controller_navigation", "Navegación con mando", "Permite moverse por los menús con el mando", Icon::Controller),
            b!("Controls", "enable_raw_input", "Entrada sin procesar", " Lectura directa del dispositivo de entrada", Icon::Controller),
            b!("Controls", "disable_wgi_xinput", "Desactivar WGI XInput", "Usa XInput clásico en lugar de Windows.Gaming.Input", Icon::Controller),
            b!("Controls", "enable_joycon_driver", "Controlador Joy-Con", "Activa el driver de Joy-Con", Icon::Controller),
            b!("Controls", "enable_procon_driver", "Controlador Pro Controller", "Activa el driver de Pro Controller", Icon::Controller),
            b!("Controls", "enable_joycon2link_direct", "Joy-Con 2 enlace directo", "Conexión directa para Joy-Con 2", Icon::Controller),
            b!("Controls", "enable_renhdrum", "Rumble renombrado", "Compatibilidad con rumble de Joy-Con 2", Icon::Controller),
            b!("Controls", "joycon2_mouse_left", "Joy-Con 2 ratón izquierdo", "Usa el botón izquierdo del ratón del Joy-Con 2", Icon::Controller),
            i!("Controls", "joycon2_mouse_both_hands_button", "Botón ratón a dos manos", "Botón para activar el modo ratón con ambas manos", Icon::Controller, 0, 32, 1),
            b!("Controls", "vibration_enabled", "Vibración", "Activa la vibración de los mandos", Icon::Controller),
            b!("Controls", "enable_accurate_vibrations", "Vibración precisa", "Emulación exacta de los motores de vibración", Icon::Controller),
            b!("Controls", "enable_dualsense_haptics", "Hápticos DualSense", "Retroalimentación háptica de PlayStation 5", Icon::Controller),
            b!("Controls", "rumble_frequency_mapping", "Mapeo de frecuencia de rumble", "Adapta frecuencias de vibración", Icon::Controller),
            i!("Controls", "trigger_rumble_strength", "Fuerza de vibración de gatillos", "Intensidad de los gatillos adaptativos", Icon::Controller, 0, 100, 1),
            b!("Controls", "motion_enabled", "Movimiento", "Activa los sensores de movimiento", Icon::Controller),
            b!("Controls", "mouse_enabled", "Ratón como puntero", "Usa el ratón para apuntar en el juego", Icon::Controller),
            i!("Controls", "mouse_panning_x_sensitivity", "Sensibilidad X", "Sensibilidad horizontal del ratón", Icon::Controller, 0, 100, 1),
            i!("Controls", "mouse_panning_y_sensitivity", "Sensibilidad Y", "Sensibilidad vertical del ratón", Icon::Controller, 0, 100, 1),
            i!("Controls", "mouse_panning_sensitivity", "Sensibilidad de paneo", "Velocidad general de movimiento del ratón", Icon::Controller, 0, 100, 1),
            i!("Controls", "mouse_panning_deadzone_counterweight", "Zona muerta inversa", "Contrapeso de la zona muerta", Icon::Controller, 0, 100, 1),
            i!("Controls", "mouse_panning_decay_strength", "Decaimiento del paneo", "Velocidad de retorno del puntero", Icon::Controller, 0, 100, 1),
            i!("Controls", "mouse_panning_min_decay", "Decaimiento mínimo", "Valor mínimo de retorno", Icon::Controller, 0, 100, 1),
            b!("Controls", "emulate_analog_keyboard", "Teclado analógico", "Emula entradas analógicas con el teclado", Icon::Keyboard),
            b!("Controls", "keyboard_enabled", "Teclado", "Activa la entrada de teclado", Icon::Keyboard),
            b!("Controls", "debug_pad_enabled", "Mando de depuración", "Activa el mando virtual de depuración", Icon::Wrench),
            b!("Controls", "enable_udp_controller", "Mando UDP", "Acepta entradas de un servidor UDP", Icon::Network),
            t!("Controls", "udp_input_servers", "Servidores UDP", "Lista de direcciones de entrada UDP", Icon::Network),
            t!("Controls", "touch_device", "Dispositivo táctil", "Geometría de la pantalla táctil emulada", Icon::Display),
            e!("Controls", "touch_from_button_map", "Táctil desde botones", "Asignación de botones a toques", Icon::Controller, TOUCH_MAP),
            b!("Controls", "enable_ring_controller", "Ring-Con", "Activa el accesorio Ring-Con", Icon::Controller),
            b!("Controls", "enable_ir_sensor", "Sensor infrarrojo", "Activa el sensor de IR", Icon::Eye),
            ec!("Controls", "ir_sensor_device", "Dispositivo IR", "Origen del sensor infrarrojo", Icon::Eye, IR_DEVICE, IR_CANONICAL),
            b!("Controls", "random_amiibo_id", "ID de Amiibo aleatorio", "Genera un identificador único para cada uso de Amiibo", Icon::Amiibo),
            b!("Controls", "touchscreen_enabled", "Pantalla táctil", "Activa la entrada táctil", Icon::Display),
            i!("Controls", "touchscreen_angle", "Ángulo táctil", "Rotación de la pantalla táctil", Icon::Display, 0, 360, 90),
            i!("Controls", "touchscreen_diameter_x", "Diámetro táctil X", "Anchura del área táctil", Icon::Display, 1, 1000, 1),
            i!("Controls", "touchscreen_diameter_y", "Diámetro táctil Y", "Altura del área táctil", Icon::Display, 1, 1000, 1),
            b!("Controls", "tas_enable", "Grabación TAS", "Activa la grabación y reproducción de entradas", Icon::Clock),
            b!("Controls", "tas_loop", "Bucle TAS", "Repite la grabación de entradas en bucle", Icon::Clock),
            b!("Controls", "tas_show_recording_dialog", "Diálogo de grabación TAS", "Pregunta al iniciar una grabación TAS", Icon::Clock),
            b!("Controls", "pause_tas_on_load", "Pausar TAS al cargar", "Detiene la reproducción TAS al cargar estado", Icon::Clock),
            i!("Controls", "microphone_volume", "Volumen del micrófono", "Ganancia de entrada del micrófono emulado", Icon::Audio, 0, 200, 1),
        ]),
        // --- LibraryApplet ---
        group("Applets del sistema", "LibraryApplet", Icon::Game, true, vec![
            e!("LibraryApplet", "cabinet_applet_mode", "Applet de gabinete", "Modo de la applet de gabinete", Icon::Game, APPLET_MODE),
            e!("LibraryApplet", "controller_applet_mode", "Applet de mando", "Modo de configuración del mando", Icon::Controller, APPLET_MODE),
            e!("LibraryApplet", "data_erase_applet_mode", "Applet de borrado", "Modo de borrado de datos", Icon::Game, APPLET_MODE),
            e!("LibraryApplet", "error_applet_mode", "Applet de error", "Modo de pantalla de error", Icon::Game, APPLET_MODE),
            e!("LibraryApplet", "net_connect_applet_mode", "Applet de red", "Modo de conexión de red", Icon::Network, APPLET_MODE),
            e!("LibraryApplet", "player_select_applet_mode", "Applet de selección de jugador", "Modo de selección de usuario", Icon::Game, APPLET_MODE),
            e!("LibraryApplet", "swkbd_applet_mode", "Teclado en pantalla", "Modo del teclado virtual", Icon::Keyboard, APPLET_MODE),
            e!("LibraryApplet", "mii_edit_applet_mode", "Editor de Mii", "Modo del editor de personajes Mii", Icon::Game, APPLET_MODE),
            e!("LibraryApplet", "web_applet_mode", "Navegador web", "Modo de la applet web", Icon::Network, APPLET_MODE),
            e!("LibraryApplet", "shop_applet_mode", "Tienda", "Modo de la tienda eShop", Icon::Store, APPLET_MODE),
            e!("LibraryApplet", "photo_viewer_applet_mode", "Visor de fotos", "Modo del visor de capturas", Icon::Eye, APPLET_MODE),
            e!("LibraryApplet", "offline_web_applet_mode", "Web sin conexión", "Modo de páginas web locales", Icon::Network, APPLET_MODE),
            e!("LibraryApplet", "login_share_applet_mode", "Inicio de sesión", "Modo de la applet de acceso", Icon::Network, APPLET_MODE),
            e!("LibraryApplet", "wifi_web_auth_applet_mode", "Autenticación Wi-Fi", "Modo del portal cautivo", Icon::Network, APPLET_MODE),
            e!("LibraryApplet", "my_page_applet_mode", "Mi página", "Modo de la applet de perfil", Icon::Game, APPLET_MODE),
            b!("LibraryApplet", "enable_overlay", "Superposición del sistema", "Activa la superposición de la consola sobre el juego", Icon::Display),
        ]),
        // --- Services ---
        group("Servicios", "Services", Icon::Network, true, vec![
            t!("Services", "network_interface", "Interfaz de red", "Adaptador de red usado por los servicios", Icon::Network),
            b!("Services", "airplane_mode", "Modo avión", "Desactiva las conexiones de red del sistema emulado", Icon::Network),
            b!("Services", "lan_play", "Juego en LAN", "Habilita el juego local por red", Icon::Network),
            b!("Services", "nextendo_enabled", "Servicio de conexión", "Habilita el servicio de sesión en línea", Icon::Cloud),
            b!("Services", "nextendo_sync_profile", "Sincronizar perfil", "Sincroniza el perfil con el servicio", Icon::FolderSync),
            t!("Services", "nextendo_server_ip", "Servidor de sesión", "Dirección del servidor de sesión", Icon::Cloud),
            t!("Services", "nextendo_nat_ip", "Servidor NAT", "Dirección del servidor NAT", Icon::Cloud),
            t!("Services", "nextendo_client_id", "Identificador de cliente", "Identificador asignado al cliente", Icon::Shield),
            t!("Services", "nextendo_kept_accounts", "Cuentas conservadas", "Lista de cuentas conservadas", Icon::Shield),
            b!("Services", "online_service_redirect", "Redirección de servicios", "Redirige los endpoints en línea a otro servidor", Icon::Network),
            t!("Services", "online_redirect_hosts", "Hosts redirigidos", "Nombres de host de la redirección", Icon::Network),
            t!("Services", "online_redirect_server", "Servidor de redirección", "Dirección del servidor de redirección", Icon::Network),
            t!("Services", "online_redirect_ca", "Certificado CA", "Ruta de la autoridad certificadora", Icon::Shield),
            b!("Services", "online_redirect_loopback_only", "Redirección solo local", "Limita la redirección a la interfaz local", Icon::Shield),
        ]),
        // --- Debugging ---
        group("Depuración", "Debugging", Icon::Wrench, true, vec![
            b!("Debugging", "record_frame_times", "Registrar tiempos de fotograma", "Guarda mediciones de duración de fotogramas", Icon::Clock),
            i!("Debugging", "serial_battery", "Número de serie de batería", "Identificador de batería emulado", Icon::Wrench, 0, 4294967295, 1),
            i!("Debugging", "serial_unit", "Número de serie de unidad", "Identificador de consola emulado", Icon::Wrench, 0, 4294967295, 1),
            b!("Debugging", "use_gdbstub", "Stub GDB", "Permite depositar el juego con un depurador GDB", Icon::Wrench),
            i!("Debugging", "gdbstub_port", "Puerto GDB", "Puerto TCP del stub GDB", Icon::Network, 1, 65535, 1),
            t!("Debugging", "program_args", "Argumentos del programa", "Argumentos pasados al juego al arrancar", Icon::Wrench),
            b!("Debugging", "dump_exefs", "Volcar ExeFS", "Guarda los ejecutables extraídos", Icon::Save),
            b!("Debugging", "dump_nso", "Volcar NSO", "Guarda los módulos NSO descargados", Icon::Save),
            b!("Debugging", "enable_fs_access_log", "Registro de acceso a archivos", "Registra cada operación del sistema de archivos", Icon::Logs),
            b!("Debugging", "quest_flag", "Bandera de prueba", "Activa comprobaciones de desarrollo", Icon::Wrench),
            b!("Debugging", "use_dev_keys", "Claves de desarrollo", "Usa claves de consola de desarrollo", Icon::Shield),
            b!("Debugging", "use_debug_asserts", "Aserciones de depuración", "Activa aserciones internas del núcleo", Icon::Wrench),
            b!("Debugging", "use_auto_stub", "Stub automático", "Sustituye funciones no implementadas por stubs", Icon::Wrench),
            b!("Debugging", "enable_all_controllers", "Todos los mandos", "Expone todos los controladores posibles", Icon::Controller),
            b!("Debugging", "perform_vulkan_check", "Comprobar Vulkan", "Valida el soporte Vulkan al arrancar", Icon::Display),
            b!("Debugging", "disable_web_applet", "Desactivar applet web", "Omite el navegador integrado", Icon::Network),
            e!("Debugging", "gpu_log_level", "Nivel de registro de GPU", "Detalle de los mensajes de la GPU", Icon::Logs, GPU_LOG_LEVEL),
            b!("Debugging", "gpu_log_vulkan_calls", "Registrar llamadas Vulkan", "Registra cada llamada a la API de Vulkan", Icon::Logs),
            b!("Debugging", "gpu_log_shader_dumps", "Volcar shaders", "Guarda los shaders en disco", Icon::Save),
            b!("Debugging", "gpu_log_memory_tracking", "Seguimiento de memoria GPU", "Registra asignaciones de memoria de GPU", Icon::Logs),
            b!("Debugging", "gpu_log_driver_debug", "Depuración del driver", "Activa mensajes de depuración del driver", Icon::Logs),
            i!("Debugging", "gpu_log_ring_buffer_size", "Tamaño del búfer de registros", "Entradas conservadas en el búfer circular", Icon::Logs, 16, 8192, 16),
            i!("Debugging", "debug_knobs", "Ajustes de depuración", "Máscara de opciones internas de depuración", Icon::Wrench, 0, 1000000, 1),
            b!("Debugging", "disable_macro_jit", "Desactivar JIT de macros", "Interpretar macros de GPU sin JIT", Icon::Wrench),
            b!("Debugging", "disable_macro_hle", "Desactivar HLE de macros", "Desactiva la aceleración HLE de macros", Icon::Wrench),
        ]),
        // --- Miscellaneous ---
        group("Varios", "Miscellaneous", Icon::Info, true, vec![
            t!("Miscellaneous", "log_filter", "Filtro de registros", "Filtro de niveles y componentes del núcleo", Icon::Logs),
            b!("Miscellaneous", "flush_line", "Volcar línea a línea", "Escribe cada línea de registro inmediatamente", Icon::Logs),
            b!("Miscellaneous", "censor_username", "Ocultar nombre de usuario", "Redacta el nombre de usuario en los registros", Icon::Shield),
            b!("Miscellaneous", "first_launch", "Primer arranque", "Marca de inicialización del perfil", Icon::Info),
            t!("Miscellaneous", "recommended_settings_backup", "Copia de ajustes recomendados", "Ruta de la copia de la configuración recomendada", Icon::Save),
        ]),
        // --- WebService ---
        group("Servicio web", "WebService", Icon::Cloud, true, vec![
            t!("WebService", "web_api_url", "URL de la API", "Endpoint del servicio en línea", Icon::Cloud),
            t!("WebService", "eden_username", "Usuario", "Nombre de usuario del servicio", Icon::Settings),
            t!("WebService", "eden_token", "Token de acceso", "Token de autenticación del servicio", Icon::Shield),
        ]),
        // --- DisabledAddOns ---
        group("Complementos", "DisabledAddOns", Icon::Store, true, vec![
            i!("DisabledAddOns", "size", "Complementos desactivados", "Número de complementos excluidos del arranque", Icon::Store, 0, 4096, 1),
        ]),
        // --- UI (catalogued for completeness; owned by Romaslator) ---
        group("Interfaz del núcleo", "UI", Icon::Palette, false, vec![
            b!("UI", "singleWindowMode", "Ventana única", "Integra las ventanas del núcleo en una sola", Icon::Display),
            b!("UI", "fullscreen", "Pantalla completa", "Controlada por Romaslator en el lanzamiento", Icon::Expand),
            b!("UI", "preserveWindowSize", "Conservar tamaño", "Recuerda el tamaño de la ventana entre sesiones", Icon::Display),
            b!("UI", "showFilterBar", "Barra de filtros", "Muestra el filtro de la biblioteca del núcleo", Icon::Filter),
            b!("UI", "showStatusBar", "Barra de estado", "Muestra la barra inferior del núcleo", Icon::Info),
            b!("UI", "firstStart", "Primer inicio", "Indica si el perfil se ha inicializado", Icon::Info),
            b!("UI", "show_low_ram_warning", "Aviso de poca RAM", "Avisa cuando la memoria disponible es baja", Icon::Info),
            b!("UI", "enable_discord_presence", "Presencia en Discord", "Muestra el juego activo en Discord", Icon::Cloud),
            b!("UI", "showConsole", "Mostrar consola", "Abre la ventana de consola del núcleo", Icon::Logs),
            b!("UI", "confirmStop", "Confirmar detención", "Pide confirmación antes de detener el juego", Icon::Info),
            b!("UI", "pauseWhenInBackground", "Pausar en segundo plano", "Pausa la emulación al perder el foco", Icon::Pause),
            b!("UI", "hideInactiveMouse", "Ocultar ratón inactivo", "Oculta el puntero tras unos segundos sin movimiento", Icon::Eye),
            b!("UI", "select_user_on_boot", "Elegir usuario al arrancar", "Muestra el selector de usuario al iniciar", Icon::Settings),
            b!("UI", "check_for_updates", "Comprobar actualizaciones", "Busca versiones nuevas al abrir el núcleo", Icon::Refresh),
            b!("UI", "enable_gamemode", "Modo juego", "Activa optimizaciones del sistema en Linux", Icon::Bolt),
            b!("UI", "steamgriddb_auto_art", "Arte automático", "Descarga carátulas desde SteamGridDB", Icon::Palette),
            b!("UI", "system_title_bar", "Barra de título del sistema", "Usa la barra de título nativa del sistema operativo", Icon::Display),
            b!("UI", "show_shader_toast", "Aviso de shaders", "Muestra avisos durante la compilación de shaders", Icon::Info),
            b!("UI", "show_fullscreen_hint", "Aviso de pantalla completa", "Muestra el consejo de pantalla completa", Icon::Expand),
            b!("UI", "spotlight_auto_graphics_preset", "Perfil gráfico automático", "Ajusta gráficos según el juego", Icon::Bolt),
            b!("UI", "bigPictureMode", "Modo pantalla grande", "Interfaz adaptada a televisor", Icon::Display),
            b!("UI", "bigPictureBootAnimation", "Animación de arranque", "Muestra la animación inicial en pantalla grande", Icon::Play),
            i!("UI", "backgroundTone", "Tono de fondo", "Tono de la interfaz del núcleo", Icon::Palette, 0, 4, 1),
            i!("UI", "update_channel", "Canal de actualizaciones", "Canal de versiones del núcleo", Icon::Refresh, 0, 2, 1),
            i!("UI", "calloutFlags", "Avisos mostrados", "Máscara de avisos ya presentados", Icon::Info, 0, 1000000, 1),
            i!("UI", "update_remind_at", "Recordatorio de actualización", "Fecha del próximo recordatorio", Icon::Clock, 0, 2000000000, 1),
            t!("UI", "last_seen_release", "Última versión vista", "Versión registrada en el perfil", Icon::Info),
            t!("UI", "skipped_update_tag", "Actualización omitida", "Etiqueta de la versión omitida", Icon::Info),
            t!("UI", "steamgriddb_api_key", "Clave SteamGridDB", "Clave de API para descargar carátulas", Icon::Shield),
            t!("UI", "theme", "Tema del núcleo", "Tema interno del perfil", Icon::Palette),
            t!("UI", "mod_store_api_url", "URL de la tienda de mods", "Endpoint del catálogo de mods externo", Icon::Store),
        ]),
    ]
}

/// Generate the ten player profiles and their button bindings for the Controls
/// section (10 players x 11 profile keys + 10 x 40 bindings).
pub fn player_options(player: usize) -> Vec<OptionSpec> {
    let sec = "Controls";
    let p = player.to_string();
    let mut out = vec![
        i!(sec, format!("player_{p}_type"), format!("Jugador {} · Tipo", player + 1), "Tipo de controlador (0 = predeterminado)", Icon::Controller, 0, 16, 1),
        b!(sec, format!("player_{p}_connected"), format!("Jugador {} · Conectado", player + 1), "Marca el mando como conectado", Icon::Controller),
        b!(sec, format!("player_{p}_vibration_enabled"), format!("Jugador {} · Vibración", player + 1), "Activa la vibración de este jugador", Icon::Controller),
        i!(sec, format!("player_{p}_vibration_strength"), format!("Jugador {} · Fuerza de vibración", player + 1), "Intensidad de vibración (0..100)", Icon::Controller, 0, 100, 1),
        t!(sec, format!("player_{p}_profile_name"), format!("Jugador {} · Nombre del perfil", player + 1), "Nombre del perfil de mando", Icon::Controller),
        i!(sec, format!("player_{p}_body_color_left"), format!("Jugador {} · Color izquierdo", player + 1), "Color del cuerpo del Joy-Con izquierdo", Icon::Palette, 0, 16777215, 1),
        i!(sec, format!("player_{p}_body_color_right"), format!("Jugador {} · Color derecho", player + 1), "Color del cuerpo del Joy-Con derecho", Icon::Palette, 0, 16777215, 1),
        i!(sec, format!("player_{p}_button_color_left"), format!("Jugador {} · Botones izquierdos", player + 1), "Color de los botones izquierdos", Icon::Palette, 0, 16777215, 1),
        i!(sec, format!("player_{p}_button_color_right"), format!("Jugador {} · Botones derechos", player + 1), "Color de los botones derechos", Icon::Palette, 0, 16777215, 1),
    ];
    const BUTTONS: &[&str] = &[
        "a", "b", "x", "y", "lstick", "rstick", "l", "r", "zl", "zr", "plus", "minus",
        "dleft", "dup", "dright", "ddown", "slleft", "srleft", "slright", "srright",
        "stick_l_up", "stick_l_down", "stick_l_left", "stick_l_right",
        "stick_r_up", "stick_r_down", "stick_r_left", "stick_r_right",
        "lstick", "rstick", "lstick_left", "rstick_left",
    ];
    let mut seen = std::collections::HashSet::new();
    for name in BUTTONS {
        if !seen.insert(*name) { continue; }
        out.push(t!(
            sec,
            format!("player_{p}_button_{name}"),
            format!("Jugador {} · {}", player + 1, name.to_uppercase()),
            "Cadena de asignación: engine:sdl/keyboard,...",
            Icon::Keyboard
        ));
    }
    out
}

/// Read effective `section/key` -> value pairs from an INI text buffer.
pub fn read_effective(lines: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut section = String::new();
    for raw in lines {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_owned();
            continue;
        }
        if section.is_empty() || !line.contains('=') { continue; }
        if line.contains("\\default=") || line.contains("\\use_global=") { continue; }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            if !key.is_empty() && !key.contains('\\') {
                out.insert(opt_key(&section, key), v.trim().to_owned());
            }
        }
    }
    out
}

/// Apply stored option values to a generated core INI. `[UI]` values are owned
/// by Romaslator and never written into the core configuration.
pub fn apply_options(lines: &mut Vec<String>, values: &HashMap<String, String>) -> usize {
    let mut applied = 0;
    for (id, value) in values {
        let Some((section, key)) = id.split_once('/') else { continue };
        if section.eq_ignore_ascii_case("UI") { continue; }
        if key.is_empty() || value.is_empty() { continue; }
        crate::core_bridge::set_ini_value(lines, section, key, value);
        applied += 1;
    }
    applied
}

/// Human-readable label for a raw enum value (numeric index or canonical name).
pub fn display_value(kind: OptionKind, raw: &str) -> String {
    match kind {
        OptionKind::Bool => if raw.eq_ignore_ascii_case("true") || raw == "1" { "Activado".into() } else { "Desactivado".into() },
        OptionKind::Enum { labels, canonical } => {
            if !canonical.is_empty() {
                if let Some(i) = canonical.iter().position(|c| c.eq_ignore_ascii_case(raw)) {
                    return labels.get(i).copied().unwrap_or(raw).to_owned();
                }
            }
            match raw.parse::<usize>() {
                Ok(i) => labels.get(i).copied().unwrap_or(raw).to_owned(),
                Err(_) => raw.to_owned(),
            }
        }
        _ => raw.to_owned(),
    }
}

/// Normalise a canonical enum name into its numeric index, leaving numbers intact.
pub fn normalise_enum(canonical: &[&str], raw: &str) -> String {
    if canonical.is_empty() || raw.parse::<usize>().is_ok() {
        return raw.to_owned();
    }
    canonical.iter().position(|c| c.eq_ignore_ascii_case(raw))
        .map(|i| i.to_string())
        .unwrap_or_else(|| raw.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_all_core_sections() {
        let g = catalog();
        let sections: Vec<&str> = g.iter().map(|x| x.section).collect();
        for expected in [
            "Renderer", "Core", "Cpu", "Audio", "System", "Data%20Storage", "Controls",
            "LibraryApplet", "Services", "Debugging", "Miscellaneous", "WebService",
            "DisabledAddOns", "UI",
        ] {
            assert!(sections.contains(&expected), "falta sección {expected}");
        }
        assert!(g.iter().all(|group| !group.options.is_empty()));
    }

    #[test]
    fn enum_display_and_effective_read() {
        assert_eq!(display_value(OptionKind::Bool, "true"), "Activado");
        assert_eq!(display_value(OptionKind::en(BACKEND), "1"), "Vulkan");
        assert_eq!(normalise_enum(AUDIO_CANONICAL, "cubeb"), "1");
        let lines = vec!["[Renderer]".into(), "backend=1".into(), "backend\\default=false".into()];
        let eff = read_effective(&lines);
        assert_eq!(eff.get("Renderer/backend").map(String::as_str), Some("1"));
    }

    #[test]
    fn player_options_cover_ten_players() {
        for p in 0..10 {
            assert!(player_options(p).len() > 30);
        }
    }
}
