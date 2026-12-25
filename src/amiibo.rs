//! Amiibo vault: NTAG215 validation, identification, formatting, backup,
//! restore and mounting for virtual NFC tags used during emulation.
//!
//! The core consumes raw 540-byte NTAG215 dumps (`.bin` / `.nfc`). Romaslator
//! owns the collection, validates its checksums and exposes one mounted tag to
//! the generated launch configuration.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const NTAG215_SIZE: usize = 540;
pub const CC_OFFSET: usize = 0x0C;
pub const CC_BYTES: [u8; 4] = [0xF1, 0x10, 0xFF, 0xEE];
pub const AMIIBO_ID_OFFSET: usize = 0x54;
pub const AMIIBO_ID_LEN: usize = 8;
pub const MAX_TAG_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmiiboId {
    pub character_id: [u8; 3],
    pub figure_type: u8,
    pub numbering: [u8; 2],
    pub series: u8,
    pub version: u8,
}

impl AmiiboId {
    pub fn parse(bytes: &[u8; 8]) -> Self {
        Self {
            character_id: [bytes[0], bytes[1], bytes[2]],
            figure_type: bytes[3],
            numbering: [bytes[4], bytes[5]],
            series: bytes[6],
            version: bytes[7],
        }
    }

    pub fn hex(&self) -> String {
        let mut raw = [0u8; 8];
        raw[0..3].copy_from_slice(&self.character_id);
        raw[3] = self.figure_type;
        raw[4..6].copy_from_slice(&self.numbering);
        raw[6] = self.series;
        raw[7] = self.version;
        hex::encode_upper(raw)
    }
}

#[derive(Debug, Clone)]
pub struct TagInfo {
    pub name: String,
    pub path: PathBuf,
    pub uid: [u8; 7],
    pub amiibo_id: AmiiboId,
    pub bytes: usize,
    pub formatted: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AmiiboState {
    pub mounted: Option<String>,
    pub random_amiibo_id: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum AmiiboError {
    TooLarge,
    InvalidSize { got: usize },
    InvalidVersion,
    InvalidChecksum { field: &'static str },
    Io(String),
}

impl std::fmt::Display for AmiiboError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => write!(f, "Archivo demasiado grande (máx. {} KiB)", MAX_TAG_BYTES / 1024),
            Self::InvalidSize { got } => write!(f, "Tamaño NTAG215 inválido: {got} bytes (se esperaban {NTAG215_SIZE})"),
            Self::InvalidVersion => write!(f, "No es un NTAG215: versión/CC incorrecto"),
            Self::InvalidChecksum { field } => write!(f, "Checksum {field} incorrecto"),
            Self::Io(e) => write!(f, "{e}"),
        }
    }
}

fn bcc0(uid: &[u8; 7]) -> u8 {
    0x88 ^ uid[0] ^ uid[1] ^ uid[2]
}

fn bcc1(uid: &[u8; 7]) -> u8 {
    uid[3] ^ uid[4] ^ uid[5] ^ uid[6]
}

pub fn uid_of(data: &[u8; NTAG215_SIZE]) -> [u8; 7] {
    [data[0], data[1], data[2], data[4], data[5], data[6], data[7]]
}

pub fn validate(data: &[u8]) -> Result<(), AmiiboError> {
    if data.len() > MAX_TAG_BYTES {
        return Err(AmiiboError::TooLarge);
    }
    // Many dumps carry a 4-byte NTAG215 header prefix (.nfc from some tools).
    let payload = if data.len() == NTAG215_SIZE + 4 {
        &data[4..]
    } else {
        data
    };
    if payload.len() != NTAG215_SIZE {
        return Err(AmiiboError::InvalidSize { got: data.len() });
    }
    let arr: &[u8; NTAG215_SIZE] = payload.try_into().unwrap();
    if arr[CC_OFFSET..CC_OFFSET + 4] != CC_BYTES {
        return Err(AmiiboError::InvalidVersion);
    }
    let uid = uid_of(arr);
    if arr[3] != bcc0(&uid) {
        return Err(AmiiboError::InvalidChecksum { field: "BCC0" });
    }
    if arr[8] != bcc1(&uid) {
        return Err(AmiiboError::InvalidChecksum { field: "BCC1" });
    }
    Ok(())
}

pub fn normalise(data: &[u8]) -> Result<[u8; NTAG215_SIZE], AmiiboError> {
    validate(data)?;
    let payload = if data.len() == NTAG215_SIZE + 4 { &data[4..] } else { data };
    let mut out = [0u8; NTAG215_SIZE];
    out.copy_from_slice(payload);
    Ok(out)
}

/// Build a blank NTAG215 tag with a fresh random UID and a valid Amiibo ID.
pub fn blank_tag() -> [u8; NTAG215_SIZE] {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
    let seed = now ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut uid = [0u8; 7];
    uid[0] = 0x04;
    for i in 1..7 {
        let x = seed.wrapping_mul(6364136223846793005u64).wrapping_add(i as u64 * 1442695040888963407u64);
        uid[i] = (x >> 33) as u8;
    }
    let mut tag = [0u8; NTAG215_SIZE];
    tag[0..3].copy_from_slice(&uid[0..3]);
    tag[3] = bcc0(&uid);
    tag[4..8].copy_from_slice(&uid[3..7]);
    tag[8] = bcc1(&uid);
    tag[CC_OFFSET..CC_OFFSET + 4].copy_from_slice(&CC_BYTES);
    // Lock bytes, dynamic lock bytes and capability container are page 2 / 3.
    tag[0x14] = 0x00;
    tag[0x15] = 0x00;
    tag[0x16] = 0x00;
    tag[0x17] = 0x00;
    // Amiibo signature + generic character ID (empty game-specific data).
    tag[0x54..0x5C].copy_from_slice(&[0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00]);
    tag
}

pub fn amiibo_id_of(data: &[u8; NTAG215_SIZE]) -> AmiiboId {
    let mut id = [0u8; AMIIBO_ID_LEN];
    id.copy_from_slice(&data[AMIIBO_ID_OFFSET..AMIIBO_ID_OFFSET + AMIIBO_ID_LEN]);
    AmiiboId::parse(&id)
}

pub fn is_formatted(data: &[u8; NTAG215_SIZE]) -> bool {
    data[AMIIBO_ID_OFFSET..AMIIBO_ID_OFFSET + AMIIBO_ID_LEN] == [0, 0, 0, 2, 0, 0, 0, 0]
}

pub fn vault_dir() -> PathBuf {
    crate::config::config_dir().join("amiibo")
}

pub fn mount_dir() -> PathBuf {
    vault_dir().join("mounted")
}

pub fn backup_dir() -> PathBuf {
    vault_dir().join("backups")
}

pub fn ensure_dirs() -> std::io::Result<()> {
    std::fs::create_dir_all(vault_dir())?;
    std::fs::create_dir_all(mount_dir())?;
    std::fs::create_dir_all(backup_dir())
}

/// Validate and copy an external `.bin` / `.nfc` dump into the vault.
pub fn import_file(source: &Path) -> Result<TagInfo, AmiiboError> {
    let bytes = std::fs::read(source).map_err(|e| AmiiboError::Io(e.to_string()))?;
    let tag = normalise(&bytes)?;
    ensure_dirs().map_err(|e| AmiiboError::Io(e.to_string()))?;
    let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("amiibo");
    let safe: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    let id = amiibo_id_of(&tag).hex();
    let name = format!("{safe}_{}.bin", &id[..6]);
    let dest = vault_dir().join(&name);
    std::fs::write(&dest, tag).map_err(|e| AmiiboError::Io(e.to_string()))?;
    describe(dest)
}

pub fn describe(path: PathBuf) -> Result<TagInfo, AmiiboError> {
    let data = std::fs::read(&path).map_err(|e| AmiiboError::Io(e.to_string()))?;
    let tag = normalise(&data)?;
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("amiibo").to_owned();
    Ok(TagInfo {
        name,
        path,
        uid: uid_of(&tag),
        amiibo_id: amiibo_id_of(&tag),
        bytes: tag.len(),
        formatted: is_formatted(&tag),
    })
}

pub fn list_tags() -> Vec<TagInfo> {
    let Ok(rd) = std::fs::read_dir(vault_dir()) else { return Vec::new() };
    let mut out: Vec<TagInfo> = rd.flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| matches!(p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("bin") || s.eq_ignore_ascii_case("nfc")), Some(true)))
        .filter_map(|p| describe(p).ok())
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn backup_path(name: &str) -> PathBuf {
    let stamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    backup_dir().join(format!("{name}.{stamp}.bak"))
}

/// Format a tag to a blank NTAG215, keeping a timestamped backup for restore.
pub fn format_tag(path: &Path) -> Result<PathBuf, AmiiboError> {
    let data = std::fs::read(path).map_err(|e| AmiiboError::Io(e.to_string()))?;
    let _ = normalise(&data)?;
    ensure_dirs().map_err(|e| AmiiboError::Io(e.to_string()))?;
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("amiibo");
    let backup = backup_path(name);
    std::fs::write(&backup, normalise(&data)?).map_err(|e| AmiiboError::Io(e.to_string()))?;
    std::fs::write(path, blank_tag()).map_err(|e| AmiiboError::Io(e.to_string()))?;
    Ok(backup)
}

/// Restore the most recent backup of `name` in the vault.
pub fn restore_latest(name: &str) -> Result<PathBuf, AmiiboError> {
    let target = vault_dir().join(name);
    if !target.is_file() {
        return Err(AmiiboError::Io("Amiibo no encontrado en la bóveda".into()));
    }
    let Ok(rd) = std::fs::read_dir(backup_dir()) else {
        return Err(AmiiboError::Io("Sin copias de seguridad disponibles".into()));
    };
    let prefix = format!("{name}.");
    let mut backups: Vec<PathBuf> = rd.flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.file_name().and_then(|s| s.to_str()).is_some_and(|s| s.starts_with(&prefix) && s.ends_with(".bak")))
        .collect();
    backups.sort();
    let latest = backups.pop().ok_or_else(|| AmiiboError::Io("Sin copias de seguridad disponibles".into()))?;
    let data = std::fs::read(&latest).map_err(|e| AmiiboError::Io(e.to_string()))?;
    let tag = normalise(&data)?;
    std::fs::write(&target, tag).map_err(|e| AmiiboError::Io(e.to_string()))?;
    Ok(latest)
}

pub fn list_backups() -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(backup_dir()) else { return Vec::new() };
    let mut out: Vec<String> = rd.flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("bak"))
        .filter_map(|p| p.file_name().and_then(|s| s.to_str()).map(str::to_owned))
        .collect();
    out.sort();
    out.reverse();
    out
}

/// Copy one vault tag to the mounted slot consumed by the core.
pub fn mount(name: &str) -> Result<PathBuf, AmiiboError> {
    let source = vault_dir().join(name);
    let data = std::fs::read(&source).map_err(|e| AmiiboError::Io(e.to_string()))?;
    let tag = normalise(&data)?;
    ensure_dirs().map_err(|e| AmiiboError::Io(e.to_string()))?;
    let dest = mount_dir().join("amiibo.bin");
    std::fs::write(&dest, tag).map_err(|e| AmiiboError::Io(e.to_string()))?;
    Ok(dest)
}

pub fn unmount() {
    let _ = std::fs::remove_file(mount_dir().join("amiibo.bin"));
}

pub fn mounted_tag() -> Option<PathBuf> {
    let p = mount_dir().join("amiibo.bin");
    p.is_file().then_some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_tag_passes_ntag215_validation() {
        let tag = blank_tag();
        assert_eq!(tag.len(), NTAG215_SIZE);
        validate(&tag).unwrap();
        assert!(is_formatted(&tag));
        assert_eq!(amiibo_id_of(&tag).hex(), "0000000200000000");
    }

    #[test]
    fn detects_bad_checksum_and_size() {
        let mut tag = blank_tag();
        tag[3] ^= 0xFF;
        assert!(matches!(validate(&tag), Err(AmiiboError::InvalidChecksum { field: "BCC0" })));
        let mut tag = blank_tag();
        tag[8] ^= 0xFF;
        assert!(matches!(validate(&tag), Err(AmiiboError::InvalidChecksum { field: "BCC1" })));
        assert!(matches!(validate(&[0u8; 100]), Err(AmiiboError::InvalidSize { got: 100 })));
    }

    #[test]
    fn normalises_four_byte_prefixed_dump() {
        let tag = blank_tag();
        let mut prefixed = vec![0, 0, 0, 0];
        prefixed.extend_from_slice(&tag);
        assert_eq!(normalise(&prefixed).unwrap(), tag);
    }

    #[test]
    fn parses_amiibo_id_fields() {
        let id = AmiiboId::parse(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07]);
        assert_eq!(id.hex(), "0001020304050607");
        assert_eq!(id.figure_type, 0x03);
        assert_eq!(id.series, 0x06);
    }
}
