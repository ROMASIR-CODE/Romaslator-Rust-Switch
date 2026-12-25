//! Romaslator executable entry point.

use eframe::egui;
use romaslator::emulation::CliArgs;
use romaslator::ui::RomaslatorApp;
use tracing_subscriber::EnvFilter;

const ICON_PNG: &[u8] = include_bytes!("../assets/romaslator_256.png");

fn main() -> eframe::Result<()> {
    let args = CliArgs::parse();
    if args.show_help {
        println!("Romaslator 1.0.0 — frontend Switch / Switch 2");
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
    if args.show_version {
        println!("Romaslator 1.0.0");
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
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 600.0])
            .with_fullscreen(args.fullscreen)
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
                    let _ = app.library.save();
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
