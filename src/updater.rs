//! Direct updates from the project's GitHub Releases feed.
//!
//! Checks `releases/latest`, picks the Windows portable asset and replaces the
//! running executable through a short-lived helper so the swap survives the
//! process exit on Windows.

use crate::artwork::{net, USER_AGENT};
use serde_json::Value;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

const RELEASES_LATEST: &str =
    "https://api.github.com/repos/ROMASIR-CODE/Romaslator-Rust-Switch/releases/latest";
const MAX_API_BYTES: usize = 3 * 1024 * 1024;
const MAX_ASSET_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub tag: String,
    pub name: String,
    pub html_url: String,
    pub asset_name: String,
    pub download_url: String,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub enum UpdateCheck {
    UpToDate(String),
    Available(UpdateInfo),
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    Check(Result<UpdateCheck, String>),
    Install(Result<String, String>),
}

fn api_headers() -> Vec<(String, String)> {
    vec![
        ("User-Agent".into(), USER_AGENT.into()),
        ("Accept".into(), "application/vnd.github+json".into()),
        ("X-GitHub-Api-Version".into(), "2022-11-28".into()),
    ]
}

fn version_tuple(s: &str) -> Vec<u64> {
    let trimmed = s.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+', ' ']).next().unwrap_or("");
    core.split('.')
        .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>())
        .map(|p| p.parse::<u64>().unwrap_or(0))
        .collect()
}

pub fn version_is_newer(remote: &str, current: &str) -> bool {
    let a = version_tuple(remote);
    let b = version_tuple(current);
    let len = a.len().max(b.len());
    for i in 0..len {
        let x = *a.get(i).unwrap_or(&0);
        let y = *b.get(i).unwrap_or(&0);
        if x != y {
            return x > y;
        }
    }
    false
}

fn pick_asset(assets: &[Value]) -> Option<(String, String, u64)> {
    // Accepts any JSON asset slice, including the empty release case.
    let candidates: Vec<(String, String, u64)> = assets
        .iter()
        .filter_map(|a| {
            let name = a.get("name")?.as_str()?.to_owned();
            let url = a.get("browser_download_url")?.as_str()?.to_owned();
            let size = a.get("size").and_then(Value::as_u64).unwrap_or(0);
            Some((name, url, size))
        })
        .collect();
    let lower = |s: &str| s.to_ascii_lowercase();
    candidates
        .iter()
        .find(|(n, _, _)| lower(n).ends_with(".zip") && (lower(n).contains("win64") || lower(n).contains("win")))
        .or_else(|| candidates.iter().find(|(n, _, _)| lower(n).ends_with(".zip")))
        .or_else(|| candidates.iter().find(|(n, _, _)| lower(n).ends_with(".exe")))
        .cloned()
}

pub fn check_latest() -> Result<UpdateCheck, String> {
    let (status, body) = net::http_get(RELEASES_LATEST, &api_headers(), MAX_API_BYTES)?;
    if status != 200 {
        return Err(format!("GitHub Releases devolvió HTTP {status}"));
    }
    let json: Value = serde_json::from_slice(&body).map_err(|e| format!("Respuesta JSON inválida: {e}"))?;
    let tag = json.get("tag_name").and_then(Value::as_str).unwrap_or("").trim().to_owned();
    if tag.is_empty() {
        return Err("La release no declara tag_name".into());
    }
    let current = env!("CARGO_PKG_VERSION");
    if !version_is_newer(&tag, current) {
        return Ok(UpdateCheck::UpToDate(tag));
    }
    let empty: &[Value] = &[];
    let assets = json.get("assets").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(empty);
    let (asset_name, download_url, size) = pick_asset(assets)
        .ok_or_else(|| format!("La release {tag} no tiene un paquete de Windows"))?;
    Ok(UpdateCheck::Available(UpdateInfo {
        tag,
        name: json.get("name").and_then(Value::as_str).unwrap_or("").to_owned(),
        html_url: json.get("html_url").and_then(Value::as_str).unwrap_or(RELEASES_LATEST).to_owned(),
        asset_name,
        download_url,
        size,
    }))
}

fn extract_exe(payload: &[u8], asset_name: &str) -> Result<Vec<u8>, String> {
    if asset_name.to_ascii_lowercase().ends_with(".exe") {
        return Ok(payload.to_vec());
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(payload))
        .map_err(|e| format!("No se pudo abrir elZIP de actualización: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_ascii_lowercase();
        if !name.ends_with("romaslator.exe") {
            continue;
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        return Ok(bytes);
    }
    Err("El ZIP no contiene romaslator.exe".into())
}

#[cfg(windows)]
fn spawn_swap_helper(pid: u32, exe: &Path, staged: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let script = std::env::temp_dir().join(format!("romaslator-swap-{}.ps1", pid));
    let content = format!(
        "param([int]$TargetPid,[string]$Exe,[string]$Staged)\n\
         for ($i=0; $i -lt 80; $i++) {{ if (-not (Get-Process -Id $TargetPid -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 250 }}\n\
         $old = \"$Exe.old\"\n\
         try {{\n\
           if (Test-Path -LiteralPath $old) {{ Remove-Item -LiteralPath $old -Force -ErrorAction SilentlyContinue }}\n\
           Move-Item -LiteralPath $Exe -Destination $old -Force\n\
           Move-Item -LiteralPath $Staged -Destination $Exe -Force\n\
           Start-Process -FilePath $Exe\n\
           Remove-Item -LiteralPath $old -Force -ErrorAction SilentlyContinue\n\
         }} catch {{\n\
           if ((Test-Path -LiteralPath $old) -and -not (Test-Path -LiteralPath $Exe)) {{ Move-Item -LiteralPath $old -Destination $Exe -Force }}\n\
         }}\n"
    );
    std::fs::write(&script, content).map_err(|e| e.to_string())?;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(&script)
        .arg("-TargetPid")
        .arg(pid.to_string())
        .arg("-Exe")
        .arg(exe)
        .arg("-Staged")
        .arg(staged)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn spawn_swap_helper(_pid: u32, _exe: &Path, _staged: &Path) -> Result<(), String> {
    Err("El reemplazo en caliente requiere Windows".into())
}

pub fn apply_update(info: &UpdateInfo) -> Result<String, String> {
    let (status, payload) = net::http_get(&info.download_url, &[], MAX_ASSET_BYTES)?;
    if status != 200 {
        return Err(format!("Descarga falló con HTTP {status}"));
    }
    let exe_bytes = extract_exe(&payload, &info.asset_name)?;
    if exe_bytes.len() < 1024 * 1024 || !exe_bytes.starts_with(b"MZ") {
        return Err("El paquete descargado no contiene un ejecutable válido".into());
    }
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let staged: PathBuf = current.with_file_name("romaslator.exe.update");
    std::fs::write(&staged, &exe_bytes).map_err(|e| format!("No se pudo preparar el ejecutable: {e}"))?;
    spawn_swap_helper(std::process::id(), &current, &staged)?;
    Ok(format!("{} descargada. Reiniciando Romaslator…", info.tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison_handles_v_prefixes_and_prereleases() {
        assert!(version_is_newer("v1.0.5", "1.0.4"));
        assert!(version_is_newer("1.1.0", "1.0.9"));
        assert!(!version_is_newer("v1.0.4", "1.0.4"));
        assert!(!version_is_newer("1.0.3", "1.0.4"));
    }

    #[test]
    fn asset_prefers_windows_portable_zip() {
        let assets = vec![
            serde_json::json!({"name": "romaslator-linux.zip", "browser_download_url": "https://x/linux.zip", "size": 1}),
            serde_json::json!({"name": "Romaslator-v1.0.5-win64-portable.zip", "browser_download_url": "https://x/win.zip", "size": 2}),
        ];
        let picked = pick_asset(&assets).unwrap();
        assert_eq!(picked.0, "Romaslator-v1.0.5-win64-portable.zip");
        assert_eq!(picked.2, 2);
    }
}
