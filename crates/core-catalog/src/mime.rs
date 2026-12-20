use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modality {
    Image,
    Document,
    Audio,
    Video,
    Mesh3d,
    Cad,
    Data,
    Archive,
    Font,
    Subtitle,
}

// Serialize only: the fields are &'static, so Deserialize cannot be derived.
#[derive(Debug, Clone, Serialize)]
pub struct FormatInfo {
    pub ext: &'static str,
    pub mime: &'static str,
    pub aliases: &'static [&'static str],
    pub modality: Modality,
    pub is_lossy: bool,
    pub description: &'static str,
}

static FORMATS: &[FormatInfo] = &[
    // --- Image Formats ---
    FormatInfo {
        ext: "jpg",
        mime: "image/jpeg",
        aliases: &["jpeg", "jpe", "jfif"],
        modality: Modality::Image,
        is_lossy: true,
        description: "JPEG Raster Image",
    },
    FormatInfo {
        ext: "png",
        mime: "image/png",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: false,
        description: "Portable Network Graphics",
    },
    FormatInfo {
        ext: "webp",
        mime: "image/webp",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: true,
        description: "Google WebP Image",
    },
    FormatInfo {
        ext: "avif",
        mime: "image/avif",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: true,
        description: "AV1 Image File Format",
    },
    FormatInfo {
        ext: "jxl",
        mime: "image/jxl",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: false,
        description: "JPEG XL Next-Gen Image",
    },
    FormatInfo {
        ext: "qoi",
        mime: "image/qoi",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: false,
        description: "Quite OK Image Format",
    },
    FormatInfo {
        ext: "svg",
        mime: "image/svg+xml",
        aliases: &["svgz"],
        modality: Modality::Image,
        is_lossy: false,
        description: "Scalable Vector Graphics",
    },
    FormatInfo {
        ext: "gif",
        mime: "image/gif",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: true,
        description: "Graphics Interchange Format",
    },
    FormatInfo {
        ext: "apng",
        mime: "image/apng",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: false,
        description: "Animated PNG",
    },
    FormatInfo {
        ext: "tiff",
        mime: "image/tiff",
        aliases: &["tif"],
        modality: Modality::Image,
        is_lossy: false,
        description: "Tagged Image File Format",
    },
    FormatInfo {
        ext: "bmp",
        mime: "image/bmp",
        aliases: &["dib"],
        modality: Modality::Image,
        is_lossy: false,
        description: "Bitmap Image",
    },
    FormatInfo {
        ext: "ico",
        mime: "image/x-icon",
        aliases: &["cur"],
        modality: Modality::Image,
        is_lossy: false,
        description: "Windows Icon Resource",
    },
    FormatInfo {
        ext: "heic",
        mime: "image/heic",
        aliases: &["heif"],
        modality: Modality::Image,
        is_lossy: true,
        description: "High Efficiency Image Container",
    },
    FormatInfo {
        ext: "psd",
        mime: "image/vnd.adobe.photoshop",
        aliases: &[],
        modality: Modality::Image,
        is_lossy: false,
        description: "Adobe Photoshop Document",
    },
    FormatInfo {
        ext: "dng",
        mime: "image/x-adobe-dng",
        aliases: &["cr2", "nef", "arw", "raf", "orf"],
        modality: Modality::Image,
        is_lossy: false,
        description: "Camera RAW Sensor Negative",
    },
    // --- Document & Office Formats ---
    FormatInfo {
        ext: "pdf",
        mime: "application/pdf",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "Portable Document Format",
    },
    FormatInfo {
        ext: "docx",
        mime: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        aliases: &["doc"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Microsoft Word Document",
    },
    FormatInfo {
        ext: "odt",
        mime: "application/vnd.oasis.opendocument.text",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "OpenDocument Text",
    },
    FormatInfo {
        ext: "rtf",
        mime: "application/rtf",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "Rich Text Format",
    },
    FormatInfo {
        ext: "xlsx",
        mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        aliases: &["xls"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Microsoft Excel Spreadsheet",
    },
    FormatInfo {
        ext: "ods",
        mime: "application/vnd.oasis.opendocument.spreadsheet",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "OpenDocument Spreadsheet",
    },
    FormatInfo {
        ext: "pptx",
        mime: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        aliases: &["ppt"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Microsoft PowerPoint Presentation",
    },
    FormatInfo {
        ext: "odp",
        mime: "application/vnd.oasis.opendocument.presentation",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "OpenDocument Presentation",
    },
    FormatInfo {
        ext: "md",
        mime: "text/markdown",
        aliases: &["markdown"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Markdown Document",
    },
    FormatInfo {
        ext: "tex",
        mime: "application/x-tex",
        aliases: &["latex"],
        modality: Modality::Document,
        is_lossy: false,
        description: "LaTeX Typesetting Source",
    },
    FormatInfo {
        ext: "html",
        mime: "text/html",
        aliases: &["htm"],
        modality: Modality::Document,
        is_lossy: false,
        description: "HyperText Markup Language",
    },
    FormatInfo {
        ext: "txt",
        mime: "text/plain",
        aliases: &["text", "log"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Plain UTF-8 Text",
    },
    FormatInfo {
        ext: "epub",
        mime: "application/epub+zip",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "EPUB Electronic Publication",
    },
    FormatInfo {
        ext: "mobi",
        mime: "application/x-mobipocket-ebook",
        aliases: &["azw3"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Kindle eBook Format",
    },
    FormatInfo {
        ext: "pages",
        mime: "application/vnd.apple.pages",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "Apple Pages Document",
    },
    FormatInfo {
        ext: "numbers",
        mime: "application/vnd.apple.numbers",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "Apple Numbers Spreadsheet",
    },
    FormatInfo {
        ext: "key",
        mime: "application/vnd.apple.keynote",
        aliases: &[],
        modality: Modality::Document,
        is_lossy: false,
        description: "Apple Keynote Presentation",
    },
    FormatInfo {
        ext: "drawio",
        mime: "application/vnd.jgraph.mxfile",
        aliases: &["dio"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Diagrams.net XML Diagram",
    },
    FormatInfo {
        ext: "eml",
        mime: "message/rfc822",
        aliases: &["msg"],
        modality: Modality::Document,
        is_lossy: false,
        description: "Archived Email Message",
    },
    // --- Video & Animation Formats ---
    FormatInfo {
        ext: "mp4",
        mime: "video/mp4",
        aliases: &["m4v"],
        modality: Modality::Video,
        is_lossy: true,
        description: "MPEG-4 Video Container",
    },
    FormatInfo {
        ext: "webm",
        mime: "video/webm",
        aliases: &[],
        modality: Modality::Video,
        is_lossy: true,
        description: "WebM VP9/AV1 Video",
    },
    FormatInfo {
        ext: "mkv",
        mime: "video/x-matroska",
        aliases: &[],
        modality: Modality::Video,
        is_lossy: false,
        description: "Matroska Multimedia Container",
    },
    FormatInfo {
        ext: "mov",
        mime: "video/quicktime",
        aliases: &[],
        modality: Modality::Video,
        is_lossy: false,
        description: "Apple QuickTime Movie",
    },
    FormatInfo {
        ext: "avi",
        mime: "video/x-msvideo",
        aliases: &[],
        modality: Modality::Video,
        is_lossy: true,
        description: "Audio Video Interleave",
    },
    FormatInfo {
        ext: "tgs",
        mime: "application/x-tgsticker",
        aliases: &[],
        modality: Modality::Video,
        is_lossy: false,
        description: "Telegram Gzipped Lottie Sticker",
    },
    // --- Audio Formats ---
    FormatInfo {
        ext: "mp3",
        mime: "audio/mpeg",
        aliases: &[],
        modality: Modality::Audio,
        is_lossy: true,
        description: "MPEG Audio Layer III",
    },
    FormatInfo {
        ext: "wav",
        mime: "audio/wav",
        aliases: &["wave"],
        modality: Modality::Audio,
        is_lossy: false,
        description: "Waveform Audio PCM",
    },
    FormatInfo {
        ext: "flac",
        mime: "audio/flac",
        aliases: &[],
        modality: Modality::Audio,
        is_lossy: false,
        description: "Free Lossless Audio Codec",
    },
    FormatInfo {
        ext: "ogg",
        mime: "audio/ogg",
        aliases: &["oga"],
        modality: Modality::Audio,
        is_lossy: true,
        description: "Ogg Vorbis Audio",
    },
    FormatInfo {
        ext: "opus",
        mime: "audio/opus",
        aliases: &[],
        modality: Modality::Audio,
        is_lossy: true,
        description: "Opus Interactive Audio",
    },
    FormatInfo {
        ext: "aac",
        mime: "audio/aac",
        aliases: &[],
        modality: Modality::Audio,
        is_lossy: true,
        description: "Advanced Audio Coding",
    },
    FormatInfo {
        ext: "m4a",
        mime: "audio/mp4",
        aliases: &[],
        modality: Modality::Audio,
        is_lossy: true,
        description: "MPEG-4 Audio",
    },
    // --- Subtitle Formats ---
    FormatInfo {
        ext: "srt",
        mime: "application/x-subrip",
        aliases: &[],
        modality: Modality::Subtitle,
        is_lossy: false,
        description: "SubRip Subtitle Track",
    },
    FormatInfo {
        ext: "ass",
        mime: "text/x-ssa",
        aliases: &["ssa"],
        modality: Modality::Subtitle,
        is_lossy: false,
        description: "Advanced SubStation Alpha",
    },
    FormatInfo {
        ext: "vtt",
        mime: "text/vtt",
        aliases: &[],
        modality: Modality::Subtitle,
        is_lossy: false,
        description: "WebVTT Timed Text",
    },
    // --- 3D Mesh & CAD Formats ---
    FormatInfo {
        ext: "glb",
        mime: "model/gltf-binary",
        aliases: &[],
        modality: Modality::Mesh3d,
        is_lossy: false,
        description: "Binary glTF 2.0 3D Scene",
    },
    FormatInfo {
        ext: "gltf",
        mime: "model/gltf+json",
        aliases: &[],
        modality: Modality::Mesh3d,
        is_lossy: false,
        description: "JSON glTF 2.0 3D Scene",
    },
    FormatInfo {
        ext: "obj",
        mime: "model/obj",
        aliases: &[],
        modality: Modality::Mesh3d,
        is_lossy: false,
        description: "Wavefront 3D Geometry",
    },
    FormatInfo {
        ext: "stl",
        mime: "model/stl",
        aliases: &[],
        modality: Modality::Mesh3d,
        is_lossy: false,
        description: "Stereolithography 3D Mesh",
    },
    FormatInfo {
        ext: "fbx",
        mime: "application/octet-stream",
        aliases: &[],
        modality: Modality::Mesh3d,
        is_lossy: false,
        description: "Autodesk FBX 3D Exchange",
    },
    FormatInfo {
        ext: "ply",
        mime: "application/x-ply",
        aliases: &[],
        modality: Modality::Mesh3d,
        is_lossy: false,
        description: "Polygon File Format",
    },
    FormatInfo {
        ext: "dxf",
        mime: "image/vnd.dxf",
        aliases: &[],
        modality: Modality::Cad,
        is_lossy: false,
        description: "AutoCAD Drawing Exchange Format",
    },
    FormatInfo {
        ext: "dwg",
        mime: "image/vnd.dwg",
        aliases: &[],
        modality: Modality::Cad,
        is_lossy: false,
        description: "AutoCAD Binary Drawing",
    },
    // --- Structured Data Formats ---
    FormatInfo {
        ext: "csv",
        mime: "text/csv",
        aliases: &["tsv"],
        modality: Modality::Data,
        is_lossy: false,
        description: "Comma-Separated Values",
    },
    FormatInfo {
        ext: "json",
        mime: "application/json",
        aliases: &["jsonl", "ndjson"],
        modality: Modality::Data,
        is_lossy: false,
        description: "JavaScript Object Notation",
    },
    FormatInfo {
        ext: "yaml",
        mime: "application/yaml",
        aliases: &["yml"],
        modality: Modality::Data,
        is_lossy: false,
        description: "YAML Ain't Markup Language",
    },
    FormatInfo {
        ext: "toml",
        mime: "application/toml",
        aliases: &[],
        modality: Modality::Data,
        is_lossy: false,
        description: "Tom's Obvious Minimal Language",
    },
    FormatInfo {
        ext: "xml",
        mime: "application/xml",
        aliases: &[],
        modality: Modality::Data,
        is_lossy: false,
        description: "Extensible Markup Language",
    },
    FormatInfo {
        ext: "sql",
        mime: "application/sql",
        aliases: &[],
        modality: Modality::Data,
        is_lossy: false,
        description: "SQL DDL/DML Script",
    },
    FormatInfo {
        ext: "parquet",
        mime: "application/vnd.apache.parquet",
        aliases: &[],
        modality: Modality::Data,
        is_lossy: false,
        description: "Apache Parquet Columnar Storage",
    },
    // --- Archive, Crypto & Comic Formats ---
    FormatInfo {
        ext: "zip",
        mime: "application/zip",
        aliases: &[],
        modality: Modality::Archive,
        is_lossy: false,
        description: "ZIP Compressed Archive",
    },
    FormatInfo {
        ext: "tar",
        mime: "application/x-tar",
        aliases: &[],
        modality: Modality::Archive,
        is_lossy: false,
        description: "POSIX Tape Archive",
    },
    FormatInfo {
        ext: "gz",
        mime: "application/gzip",
        aliases: &["tgz"],
        modality: Modality::Archive,
        is_lossy: false,
        description: "Gzip Compressed Stream",
    },
    FormatInfo {
        ext: "zst",
        mime: "application/zstd",
        aliases: &["zstd"],
        modality: Modality::Archive,
        is_lossy: false,
        description: "Zstandard Compressed Stream",
    },
    FormatInfo {
        ext: "7z",
        mime: "application/x-7z-compressed",
        aliases: &[],
        modality: Modality::Archive,
        is_lossy: false,
        description: "7-Zip LZMA2 Archive",
    },
    FormatInfo {
        ext: "rar",
        mime: "application/vnd.rar",
        aliases: &[],
        modality: Modality::Archive,
        is_lossy: false,
        description: "RAR Archive",
    },
    FormatInfo {
        ext: "cbz",
        mime: "application/vnd.comicbook+zip",
        aliases: &[],
        modality: Modality::Archive,
        is_lossy: false,
        description: "Comic Book ZIP Archive",
    },
    FormatInfo {
        ext: "cbr",
        mime: "application/vnd.comicbook-rar",
        aliases: &[],
        modality: Modality::Archive,
        is_lossy: false,
        description: "Comic Book RAR Archive",
    },
    FormatInfo {
        ext: "p7m",
        mime: "application/pkcs7-mime",
        aliases: &["p7s"],
        modality: Modality::Archive,
        is_lossy: false,
        description: "PKCS#7 Signed Envelope",
    },
    // --- Font Formats ---
    FormatInfo {
        ext: "ttf",
        mime: "font/ttf",
        aliases: &[],
        modality: Modality::Font,
        is_lossy: false,
        description: "TrueType Font",
    },
    FormatInfo {
        ext: "otf",
        mime: "font/otf",
        aliases: &[],
        modality: Modality::Font,
        is_lossy: false,
        description: "OpenType Font",
    },
    FormatInfo {
        ext: "woff",
        mime: "font/woff",
        aliases: &[],
        modality: Modality::Font,
        is_lossy: false,
        description: "Web Open Font Format 1.0",
    },
    FormatInfo {
        ext: "woff2",
        mime: "font/woff2",
        aliases: &[],
        modality: Modality::Font,
        is_lossy: false,
        description: "Web Open Font Format 2.0",
    },
];

static EXT_INDEX: Lazy<HashMap<String, &'static FormatInfo>> = Lazy::new(|| {
    let mut map = HashMap::with_capacity(FORMATS.len() * 2);
    for fmt in FORMATS {
        map.insert(fmt.ext.to_string(), fmt);
        for alias in fmt.aliases {
            map.insert((*alias).to_string(), fmt);
        }
    }
    map
});

static MIME_INDEX: Lazy<HashMap<String, &'static FormatInfo>> = Lazy::new(|| {
    let mut map = HashMap::with_capacity(FORMATS.len());
    for fmt in FORMATS {
        map.entry(fmt.mime.to_string()).or_insert(fmt);
    }
    map
});

pub fn all_formats() -> &'static [FormatInfo] {
    FORMATS
}

pub fn normalize_ext(ext: &str) -> String {
    let cleaned = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    if let Some(info) = EXT_INDEX.get(&cleaned) {
        info.ext.to_string()
    } else {
        cleaned
    }
}

pub fn format_by_ext(ext: &str) -> Option<&'static FormatInfo> {
    let cleaned = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    EXT_INDEX.get(&cleaned).copied()
}

pub fn format_by_mime(mime: &str) -> Option<&'static FormatInfo> {
    let base = mime
        .split(';')
        .next()
        .unwrap_or(mime)
        .trim()
        .to_ascii_lowercase();
    MIME_INDEX.get(&base).copied()
}

pub fn ext_to_mime(ext: &str) -> &'static str {
    format_by_ext(ext)
        .map(|f| f.mime)
        .unwrap_or("application/octet-stream")
}

pub fn mime_to_ext(mime: &str) -> Option<&'static str> {
    format_by_mime(mime).map(|f| f.ext)
}
