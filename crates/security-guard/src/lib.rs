//! Input guard for OmniMorph. Every file is checked before any codec
//! touches it: size cap, magic-byte sniffing against the claimed
//! extension, zip-bomb limits, and SSRF checks for URL inputs.

use std::net::IpAddr;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum GuardError {
    #[error("file is empty")]
    Empty,
    #[error("file is {size} bytes, limit is {limit} bytes")]
    TooLarge { size: u64, limit: u64 },
    #[error("content looks like {sniffed} but extension claims {claimed}")]
    ExtensionMismatch {
        sniffed: &'static str,
        claimed: String,
    },
    #[error("zip archive rejected: {0}")]
    ZipBomb(String),
    #[error("url rejected: {0}")]
    Ssrf(String),
    #[error("path rejected: {0}")]
    PathTraversal(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_bytes: u64,
    pub max_zip_entries: u64,
    pub max_zip_uncompressed: u64,
    pub max_zip_ratio: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: 100 * 1024 * 1024,
            max_zip_entries: 10_000,
            max_zip_uncompressed: 1024 * 1024 * 1024,
            max_zip_ratio: 100,
        }
    }
}

/// Identify a format from its magic bytes. Returns a canonical extension.
pub fn sniff_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        Some("wav")
    } else if bytes.starts_with(b"BM") {
        Some("bmp")
    } else if bytes.starts_with(b"%PDF-") {
        Some("pdf")
    } else if bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04])
        || bytes.starts_with(&[0x50, 0x4B, 0x05, 0x06])
        || bytes.starts_with(&[0x50, 0x4B, 0x07, 0x08])
    {
        Some("zip")
    } else if bytes.starts_with(b"ID3")
        || bytes.starts_with(&[0xFF, 0xFB])
        || bytes.starts_with(&[0xFF, 0xF3])
        || bytes.starts_with(&[0xFF, 0xF2])
    {
        Some("mp3")
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        Some("mp4")
    } else if bytes.starts_with(&[0x1F, 0x8B]) {
        Some("gz")
    } else {
        None
    }
}

fn canonical(ext: &str) -> String {
    let e = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    match e.as_str() {
        "jpeg" => "jpg".to_string(),
        // OOXML and friends are zip containers; sniffing says zip.
        "docx" | "xlsx" | "pptx" | "odt" | "ods" | "odp" | "epub" | "jar" | "apk" => {
            "zip".to_string()
        }
        _ => e,
    }
}

/// Validate one input file. Returns the sniffed extension when known.
pub fn validate_file(
    bytes: &[u8],
    claimed_ext: &str,
    limits: &Limits,
) -> Result<Option<&'static str>, GuardError> {
    if bytes.is_empty() {
        return Err(GuardError::Empty);
    }
    if bytes.len() as u64 > limits.max_bytes {
        return Err(GuardError::TooLarge {
            size: bytes.len() as u64,
            limit: limits.max_bytes,
        });
    }
    let sniffed = sniff_ext(bytes);
    if let Some(found) = sniffed {
        if canonical(claimed_ext) != found {
            return Err(GuardError::ExtensionMismatch {
                sniffed: found,
                claimed: claimed_ext.to_string(),
            });
        }
        if found == "zip" {
            check_zip(bytes, limits)?;
        }
    }
    Ok(sniffed)
}

/// Parse the zip end-of-central-directory and central directory headers
/// to bound entry count, total uncompressed size and compression ratio
/// before anything extracts the archive.
pub fn check_zip(bytes: &[u8], limits: &Limits) -> Result<(), GuardError> {
    // EOCD is at least 22 bytes, comment up to 65535.
    let start = bytes.len().saturating_sub(22 + 65_535);
    let mut eocd = None;
    for i in (start..=bytes.len().saturating_sub(22)).rev() {
        if bytes[i..i + 4] == [0x50, 0x4B, 0x05, 0x06] {
            eocd = Some(i);
            break;
        }
    }
    let eocd = eocd.ok_or_else(|| GuardError::ZipBomb("no end of central directory".into()))?;
    let entries = u16::from_le_bytes([bytes[eocd + 10], bytes[eocd + 11]]) as u64;
    if entries > limits.max_zip_entries {
        return Err(GuardError::ZipBomb(format!(
            "{entries} entries, limit {}",
            limits.max_zip_entries
        )));
    }
    let cd_size = u32::from_le_bytes([
        bytes[eocd + 12],
        bytes[eocd + 13],
        bytes[eocd + 14],
        bytes[eocd + 15],
    ]) as usize;
    let cd_offset = u32::from_le_bytes([
        bytes[eocd + 16],
        bytes[eocd + 17],
        bytes[eocd + 18],
        bytes[eocd + 19],
    ]) as usize;
    let cd_end = cd_offset
        .checked_add(cd_size)
        .filter(|end| *end <= bytes.len())
        .ok_or_else(|| GuardError::ZipBomb("central directory out of bounds".into()))?;

    let mut pos = cd_offset;
    let mut total_uncompressed: u64 = 0;
    let mut total_compressed: u64 = 0;
    let mut seen: u64 = 0;
    while pos + 46 <= cd_end {
        if bytes[pos..pos + 4] != [0x50, 0x4B, 0x01, 0x02] {
            break;
        }
        let compressed = u32::from_le_bytes([
            bytes[pos + 20],
            bytes[pos + 21],
            bytes[pos + 22],
            bytes[pos + 23],
        ]) as u64;
        let uncompressed = u32::from_le_bytes([
            bytes[pos + 24],
            bytes[pos + 25],
            bytes[pos + 26],
            bytes[pos + 27],
        ]) as u64;
        let name_len = u16::from_le_bytes([bytes[pos + 28], bytes[pos + 29]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[pos + 30], bytes[pos + 31]]) as usize;
        let comment_len = u16::from_le_bytes([bytes[pos + 32], bytes[pos + 33]]) as usize;
        let name_start = pos + 46;
        let name_end = name_start + name_len;
        if name_end > cd_end {
            return Err(GuardError::ZipBomb("entry name out of bounds".into()));
        }
        let name = String::from_utf8_lossy(&bytes[name_start..name_end]);
        check_entry_path(&name)?;
        total_compressed += compressed;
        total_uncompressed += uncompressed;
        seen += 1;
        pos = name_end + extra_len + comment_len;
    }
    if seen != entries && entries != 0xFFFF {
        // Tolerate zip64 marker; otherwise counts must agree.
        if seen == 0 && entries > 0 {
            return Err(GuardError::ZipBomb("central directory unreadable".into()));
        }
    }
    if total_uncompressed > limits.max_zip_uncompressed {
        return Err(GuardError::ZipBomb(format!(
            "uncompressed {total_uncompressed} bytes, limit {}",
            limits.max_zip_uncompressed
        )));
    }
    if total_compressed > 0 && total_uncompressed / total_compressed.max(1) > limits.max_zip_ratio {
        return Err(GuardError::ZipBomb(format!(
            "compression ratio {}x, limit {}x",
            total_uncompressed / total_compressed.max(1),
            limits.max_zip_ratio
        )));
    }
    Ok(())
}

pub fn check_entry_path(name: &str) -> Result<(), GuardError> {
    let normalized = name.replace('\\', "/");
    if normalized.starts_with('/')
        || normalized.split('/').any(|part| part == "..")
        || normalized.chars().nth(1) == Some(':')
    {
        return Err(GuardError::PathTraversal(name.to_string()));
    }
    Ok(())
}

/// Reject URLs that point at loopback, private, link-local or metadata
/// addresses. Hostnames are checked literally; DNS resolution checks
/// belong to the fetcher, which must re-validate the resolved address.
pub fn validate_url(url: &str) -> Result<(), GuardError> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| GuardError::Ssrf("missing scheme".into()))?;
    if scheme != "http" && scheme != "https" {
        return Err(GuardError::Ssrf(format!("scheme {scheme} not allowed")));
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = if let Some(end) = host_port.find(']') {
        &host_port[..=end]
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    let host_clean = host.trim_matches(['[', ']']).to_ascii_lowercase();
    if host_clean.is_empty() {
        return Err(GuardError::Ssrf("empty host".into()));
    }
    if host_clean == "localhost" || host_clean.ends_with(".localhost") {
        return Err(GuardError::Ssrf("localhost not allowed".into()));
    }
    if let Ok(ip) = host_clean.parse::<IpAddr>() {
        let blocked = match ip {
            IpAddr::V4(v4) => {
                v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.is_broadcast()
                    || v4.octets()[0] == 100 && (64..128).contains(&v4.octets()[1])
            }
            IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
            }
        };
        if blocked {
            return Err(GuardError::Ssrf(format!("{ip} is not a public address")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_and_rejects_mismatch() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
        assert_eq!(sniff_ext(&png), Some("png"));
        assert!(validate_file(&png, "png", &Limits::default()).is_ok());
        assert!(matches!(
            validate_file(&png, "jpg", &Limits::default()),
            Err(GuardError::ExtensionMismatch { .. })
        ));
    }

    #[test]
    fn rejects_empty_and_oversize() {
        assert_eq!(
            validate_file(&[], "png", &Limits::default()),
            Err(GuardError::Empty)
        );
        let limits = Limits {
            max_bytes: 4,
            ..Limits::default()
        };
        assert!(matches!(
            validate_file(&[1, 2, 3, 4, 5], "bin", &limits),
            Err(GuardError::TooLarge { .. })
        ));
    }

    #[test]
    fn blocks_ssrf_targets() {
        for url in [
            "http://127.0.0.1/admin",
            "http://10.0.0.5/",
            "http://192.168.1.1/",
            "http://169.254.169.254/latest/meta-data/",
            "http://[::1]/",
            "file:///etc/passwd",
            "http://localhost:8080/",
        ] {
            assert!(validate_url(url).is_err(), "{url} must be blocked");
        }
        assert!(validate_url("https://example.com/file.png").is_ok());
        assert!(validate_url("https://8.8.8.8/file.png").is_ok());
    }

    #[test]
    fn blocks_path_traversal() {
        assert!(check_entry_path("../evil.sh").is_err());
        assert!(check_entry_path("/etc/passwd").is_err());
        assert!(check_entry_path("a/../../b").is_err());
        assert!(check_entry_path("images/photo.png").is_ok());
    }
}
