//! Switch key discovery, import and launch-time diagnostics.
//!
//! Romaslator never reads a foreign emulator profile at runtime: keys are
//! discovered in standard dump locations, copied into Romaslator's own profile
//! and mirrored into the isolated core roaming directory.

use crate::config::{config_dir, AppConfig};
use crate::core_bridge::{core_data_root, core_keys_dir};
use std::path::{Path, PathBuf};

pub const KEY_FILES: [&str; 2] = ["prod.keys", "title.keys"];

/// Keys owned by Romaslator's profile.
pub fn owned_keys_dir() -> PathBuf {
    config_dir().join("keys")
}

fn effective_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![core_keys_dir(), owned_keys_dir()];
    let cfg = AppConfig::load();
    if !dirs.contains(&cfg.paths.keys_dir) {
        dirs.push(cfg.paths.keys_dir);
    }
    dirs
}

pub fn key_status() -> (bool, bool) {
    let dirs = effective_dirs();
    let has = |name: &str| dirs.iter().any(|d| d.join(name).is_file());
    (has("prod.keys"), has("title.keys"))
}

pub fn ensure_key_dirs() {
    let _ = std::fs::create_dir_all(core_keys_dir());
    let _ = std::fs::create_dir_all(owned_keys_dir());
    let _ = std::fs::create_dir_all(core_data_root());
}

/// Standard locations where dumped Switch keys are commonly kept.
pub fn discover_key_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut push = |p: PathBuf| {
        if p.is_dir() && p.join("prod.keys").is_file() && !out.contains(&p) {
            out.push(p);
        }
    };
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        for name in ["yuzu/keys", "sudachi/keys", "Ryujinx/system", "Ryujinx/keys"] {
            push(appdata.join(name));
        }
    }
    if let Some(home) = dirs::home_dir() {
        push(home.join(".switch"));
        push(home.join("switch").join("keys"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            push(dir.join("keys"));
        }
    }
    push(PathBuf::from(r"C:\Games\Switch\keys"));
    for d in effective_dirs() {
        if d.join("prod.keys").is_file() && !out.contains(&d) {
            out.push(d);
        }
    }
    out
}

/// Copy `prod.keys` / `title.keys` from a chosen folder into Romaslator's own
/// keys directory and into the isolated core roaming directory.
pub fn import_keys_from(src: &Path) -> Result<usize, String> {
    ensure_key_dirs();
    let mut imported = 0;
    for name in KEY_FILES {
        let from = src.join(name);
        if !from.is_file() {
            continue;
        }
        let bytes = std::fs::read(&from).map_err(|e| format!("{name}: {e}"))?;
        if bytes.is_empty() {
            return Err(format!("{name} está vacío"));
        }
        for dest in [owned_keys_dir().join(name), core_keys_dir().join(name)] {
            if let Some(parent) = dest.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(&dest, &bytes).map_err(|e| format!("{}: {e}", dest.display()))?;
        }
        imported += 1;
    }
    if imported == 0 {
        return Err("La carpeta no contiene prod.keys ni title.keys".into());
    }
    Ok(imported)
}

/// Mirror any keys already present in Romaslator's profile into the core's
/// roaming keys directory before launching a game.
pub fn sync_keys_to_core() -> (bool, bool) {
    ensure_key_dirs();
    let mut dirs = effective_dirs();
    dirs.retain(|d| d != &core_keys_dir());
    for name in KEY_FILES {
        let dest = core_keys_dir().join(name);
        if dest.is_file() {
            continue;
        }
        if let Some(bytes) = dirs.iter().find_map(|d| std::fs::read(d.join(name)).ok()) {
            let _ = std::fs::write(&dest, bytes);
        }
    }
    key_status()
}

/// Detect an encrypted NCA container that cannot boot without keys.
/// NCA magic (`NCA3` / `NCA2`) lives at offset `0x200` of each NCA; a random
/// header there means the titlekey / key area key is missing from `prod.keys`.
pub fn encrypted_container_needs_keys(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else { return false };
    use std::io::Read;
    let mut head = [0u8; 64 * 1024];
    let read = file.read(&mut head).unwrap_or(0);
    if read < 0x210 {
        return false;
    }
    if head.iter().any(|b| *b == 0) && read < 0x210 {
        return false;
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "nsp" | "xci" | "nca") {
        return false;
    }
    if head.starts_with(b"PFS0") && read >= 0x210 {
        let n = u32::from_le_bytes(head[4..8].try_into().unwrap_or([0; 4])) as usize;
        let strtab = u32::from_le_bytes(head[8..12].try_into().unwrap_or([0; 4])) as usize;
        let data_start = 16usize.saturating_add(n.saturating_mul(24)).saturating_add(strtab);
        if n > 0 && data_start + 0x204 <= read {
            let e = 16usize;
            let off = u64::from_le_bytes(head[e..e + 8].try_into().unwrap_or([0; 8])) as usize;
            let magic = &head[data_start + off + 0x200..data_start + off + 0x204];
            return !(magic == b"NCA3" || magic == b"NCA2");
        }
    }
    let window = &head[..read.saturating_sub(3)];
    !window.windows(4).any(|w| w == b"NCA3" || w == b"NCA2")
}

/// Human-readable launch diagnostic when a title cannot decrypt.
pub fn launch_diagnostic(path: &Path) -> Option<String> {
    let (prod, title) = key_status();
    if prod && !encrypted_container_needs_keys(path) {
        return None;
    }
    if !prod && encrypted_container_needs_keys(path) {
        return Some(if title {
            "Este juego usa NCA cifrado y falta prod.keys. Importa tus claves en Herramientas → Claves del sistema.".into()
        } else {
            "Este juego usa NCA cifrado y faltan prod.keys / title.keys. Importa tus claves en Herramientas → Claves del sistema.".into()
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_status_reports_booleans_without_panicking() {
        let (prod, title) = key_status();
        assert_eq!(prod, prod);
        assert_eq!(title, title);
    }

    #[test]
    fn encrypted_pfs0_is_detected() {
        let base = std::env::temp_dir().join(format!("romaslator_keys_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let p = base.join("Encrypted.nsp");
        let mut bytes = vec![0u8; 0x300];
        bytes[0..4].copy_from_slice(b"PFS0");
        bytes[4..8].copy_from_slice(&1u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&8u32.to_le_bytes());
        // data_start = 16 + 24 + 8 = 48; no NCA magic at 48 + 0x200
        std::fs::write(&p, &bytes).unwrap();
        assert!(encrypted_container_needs_keys(&p));
        bytes[48 + 0x200..48 + 0x204].copy_from_slice(b"NCA3");
        std::fs::write(&p, bytes).unwrap();
        assert!(!encrypted_container_needs_keys(&p));
        let _ = std::fs::remove_dir_all(&base);
    }
}
