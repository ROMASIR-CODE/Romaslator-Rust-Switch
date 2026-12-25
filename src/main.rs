//! Romaslator executable entry point.

#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui;
use romaslator::emulation::CliArgs;
use romaslator::ui::RomaslatorApp;
use tracing_subscriber::EnvFilter;

const ICON_PNG: &[u8] = include_bytes!("../assets/romaslator_256.png");

/// Attach to the parent console only for `-v` / `-h`, so a normal launch never
/// opens a terminal window.
#[cfg(windows)]
fn attach_console() {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(processId: u32) -> i32;
        fn SetStdHandle(nStdHandle: u32, hHandle: *mut c_void) -> i32;
        fn CreateFileW(
            lpFileName: *const u16,
            dwDesiredAccess: u32,
            dwShareMode: u32,
            lpSecurityAttributes: *mut c_void,
            dwCreationDisposition: u32,
            dwFlagsAndAttributes: u32,
            hTemplateFile: *mut c_void,
        ) -> *mut c_void;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = u32::MAX - 11;
    const STD_ERROR_HANDLE: u32 = u32::MAX - 12;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const OPEN_EXISTING: u32 = 3;

    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } == 0 {
        return;
    }
    let name: Vec<u16> = "CONOUT$".encode_utf16().chain(std::iter::once(0)).collect();
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if handle != usize::MAX as *mut c_void && !handle.is_null() {
        unsafe {
            SetStdHandle(STD_OUTPUT_HANDLE, handle);
            SetStdHandle(STD_ERROR_HANDLE, handle);
        }
    }
}

fn main() -> eframe::Result<()> {
    let args = CliArgs::parse();
    if args.show_help || args.show_version {
        #[cfg(windows)]
        attach_console();
        if args.show_help {
            println!("Romaslator {} — frontend Switch / Switch 2", env!("CARGO_PKG_VERSION"));
            println!("  <ruta> / -g, --game <ruta>   Cargar juego directamente");
            println!("  -c, --config <archivo>       Configuración alternativa");
            println!("  -d, --debug <puerto>         GDB stub (puerto 1..65535)");
            println!("  -f, --fullscreen             Pantalla completa");
            println!("  -n, --null-render            Backend Null");
            println!("  -s, --singlecore             Núcleo de un hilo");
            println!("  -u, --user <índice>          Índice de usuario");
            println!("  -i, --input-profile <nombre> Perfil de entrada");
            println!("  -x, --filter <filtro>        Filtro de registros");
            println!("  -v, --version                Versión");
            println!("  -h, --help                   Ayuda");
            return Ok(());
        }
        println!("Romaslator {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let filter = args
        .log_filter
        .as_deref()
        .unwrap_or("romaslator=info,warn");
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_new(filter).unwrap_or_else(|_| EnvFilter::new("info")))
        .try_init();

    let icon = image::load_from_memory(ICON_PNG).ok().map(|img| {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        std::sync::Arc::new(egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        })
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Romaslator — Switch / Switch 2")
            .with_inner_size(romaslator::ui::game_bar::menu_viewport_size())
            .with_min_inner_size([720.0, 480.0])
            .with_icon(icon.unwrap_or_else(|| {
                std::sync::Arc::new(egui::IconData {
                    rgba: vec![18, 52, 34, 255],
                    width: 1,
                    height: 1,
                })
            })),
        ..Default::default()
    };

    eframe::run_native(
        "Romaslator",
        options,
        Box::new(move |cc| {
            let mut app = RomaslatorApp::new(cc, args.config_path.clone());
            if let Some(path) = args.game_path.clone().or_else(|| std::env::args().skip(1).next().map(std::path::PathBuf::from).filter(|p| !p.starts_with("-"))) {
                if app.library.add_file(path.clone()) {
                    if let Some(idx) = app.library.games.iter().position(|g| g.path == path) {
                        app.selected_game = Some(idx);
                        app.launch_selected();
                    }
                } else if let Some(idx) = app.library.games.iter().position(|g| g.path == path) {
                    app.selected_game = Some(idx);
                    app.launch_selected();
                }
            }
            Ok(Box::new(app))
        }),
    )
}
