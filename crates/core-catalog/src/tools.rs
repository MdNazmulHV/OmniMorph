use crate::mime::Modality;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolCategory {
    Image,
    PdfDocs,
    Video,
    Audio,
    AiStudio,
    MeshCad,
    DataDev,
    ArchiveCrypto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerPool {
    BrowserWasm,
    Image,
    Media,
    Docs,
    AiPython,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParamKind {
    Slider,
    Number,
    Select,
    Toggle,
    Text,
    Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParam {
    pub key: String,
    pub label: String,
    pub kind: ParamKind,
    pub default_value: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub options: Vec<String>,
}

impl ToolParam {
    pub fn slider(key: &str, label: &str, default_val: f64, min: f64, max: f64, step: f64) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Slider,
            default_value: default_val.to_string(),
            min: Some(min),
            max: Some(max),
            step: Some(step),
            options: Vec::new(),
        }
    }

    pub fn number(key: &str, label: &str, default_val: f64, min: f64, max: f64) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Number,
            default_value: default_val.to_string(),
            min: Some(min),
            max: Some(max),
            step: Some(1.0),
            options: Vec::new(),
        }
    }

    pub fn toggle(key: &str, label: &str, default_val: bool) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Toggle,
            default_value: default_val.to_string(),
            min: None,
            max: None,
            step: None,
            options: Vec::new(),
        }
    }

    pub fn select(key: &str, label: &str, default_val: &str, opts: &[&str]) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Select,
            default_value: default_val.to_string(),
            min: None,
            max: None,
            step: None,
            options: opts.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    pub fn text(key: &str, label: &str, default_val: &str) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Text,
            default_value: default_val.to_string(),
            min: None,
            max: None,
            step: None,
            options: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub category: ToolCategory,
    pub input_modality: Modality,
    pub output_modality: Modality,
    pub input_exts: Vec<String>,
    pub output_exts: Vec<String>,
    pub wasm_compatible: bool,
    pub memory_multiplier: f32,
    pub required_binary: Option<String>,
    pub pool: WorkerPool,
    /// Weight used by Dijkstra format_graph (lower = higher fidelity & faster compute)
    pub edge_weight: u32,
    pub params: Vec<ToolParam>,
}

fn svec(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

macro_rules! tool {
    (
        slug: $slug:expr,
        title: $title:expr,
        desc: $desc:expr,
        cat: $cat:expr,
        in_mod: $in_mod:expr,
        out_mod: $out_mod:expr,
        in_exts: $in_exts:expr,
        out_exts: $out_exts:expr,
        wasm: $wasm:expr,
        mem: $mem:expr,
        bin: $bin:expr,
        pool: $pool:expr,
        weight: $weight:expr,
        params: $params:expr
    ) => {
        ToolDefinition {
            slug: $slug.to_string(),
            title: $title.to_string(),
            description: $desc.to_string(),
            category: $cat,
            input_modality: $in_mod,
            output_modality: $out_mod,
            input_exts: svec($in_exts),
            output_exts: svec($out_exts),
            wasm_compatible: $wasm,
            memory_multiplier: $mem,
            required_binary: $bin.map(|b: &str| b.to_string()),
            pool: $pool,
            edge_weight: $weight,
            params: $params,
        }
    };
}

fn build_catalog() -> Vec<ToolDefinition> {
    let mut tools = Vec::with_capacity(320);

    // =========================================================================
    // 1. IMAGE PROCESSING & EDITING TOOLS
    // =========================================================================
    let std_img_in = &["jpg", "png", "webp", "avif", "jxl", "qoi", "bmp", "tiff"];
    let std_img_out = &["webp", "jpg", "png", "avif", "jxl"];

    tools.extend([
        tool!(slug: "img-compress-smart", title: "Smart Image Compressor", desc: "Perceptual compression using MozJPEG, OxiPNG, WebP, and AVIF encoders", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: std_img_in, out_exts: std_img_out, wasm: true, mem: 4.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::slider("quality", "Quality", 82.0, 1.0, 100.0, 1.0),
            ToolParam::number("target_kb", "Target Max Size (KB, 0 = auto)", 0.0, 0.0, 50000.0),
            ToolParam::toggle("strip_exif", "Strip EXIF & GPS Metadata", true),
        ]),
        tool!(slug: "img-resize", title: "Precision Image Resizer", desc: "Resize images with Lanczos3 or Mitchell resampling and aspect ratio lock", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: std_img_in, out_exts: std_img_out, wasm: true, mem: 4.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::number("width", "Width (px)", 1920.0, 1.0, 16384.0),
            ToolParam::number("height", "Height (px)", 1080.0, 1.0, 16384.0),
            ToolParam::toggle("lock_aspect", "Lock Aspect Ratio", true),
            ToolParam::select("filter", "Resampling Kernel", "lanczos3", &["lanczos3", "mitchell", "catmull_rom", "nearest"]),
        ]),
        tool!(slug: "img-crop", title: "Aspect Ratio Cropper", desc: "Crop images to exact pixel coordinates or social media aspect ratios", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: std_img_in, out_exts: std_img_out, wasm: true, mem: 3.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::select("aspect", "Aspect Preset", "free", &["free", "1:1", "4:3", "16:9", "9:16", "3:2"]),
            ToolParam::number("x", "Offset X (px)", 0.0, 0.0, 16384.0),
            ToolParam::number("y", "Offset Y (px)", 0.0, 0.0, 16384.0),
        ]),
        tool!(slug: "img-rotate-flip", title: "Rotate & Flip Image", desc: "Lossless 90-degree rotations, arbitrary angle tilt, and horizontal/vertical mirror", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: std_img_in, out_exts: std_img_out, wasm: true, mem: 3.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::select("angle", "Rotation Angle", "90", &["90", "180", "270", "custom"]),
            ToolParam::toggle("flip_h", "Flip Horizontal", false),
            ToolParam::toggle("flip_v", "Flip Vertical", false),
        ]),
        tool!(slug: "img-watermark", title: "Batch Image Watermark", desc: "Overlay tiled or positioned text and logo watermarks with opacity control", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: std_img_in, out_exts: std_img_out, wasm: true, mem: 4.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::text("watermark_text", "Watermark Text", "OmniMorph"),
            ToolParam::slider("opacity", "Opacity (%)", 35.0, 5.0, 100.0, 1.0),
            ToolParam::select("position", "Anchor Position", "bottom_right", &["center", "top_left", "top_right", "bottom_left", "bottom_right", "tiled"]),
        ]),
        tool!(slug: "img-strip-exif", title: "EXIF & GPS Privacy Scrubber", desc: "Remove camera serial numbers, GPS coordinates, and ICC tags cleanly", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp", "avif", "tiff"], out_exts: &["jpg", "png", "webp", "avif", "tiff"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::toggle("keep_icc", "Preserve Color Profile (ICC)", true),
        ]),
        tool!(slug: "img-color-grade", title: "Color Matrix & LUT Grader", desc: "Adjust exposure, contrast, saturation, warmth, and 3D LUT color curves", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: std_img_in, out_exts: std_img_out, wasm: true, mem: 4.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::slider("brightness", "Brightness", 0.0, -100.0, 100.0, 1.0),
            ToolParam::slider("contrast", "Contrast", 0.0, -100.0, 100.0, 1.0),
            ToolParam::slider("saturation", "Saturation", 0.0, -100.0, 100.0, 1.0),
            ToolParam::slider("temperature", "Temperature", 0.0, -100.0, 100.0, 1.0),
        ]),
        tool!(slug: "img-sharpen-denoise", title: "Unsharp Mask & Bilateral Denoise", desc: "Enhance micro-contrast and remove chroma noise in Rust WASM", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: std_img_in, out_exts: std_img_out, wasm: true, mem: 4.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::slider("sharpen", "Sharpen Amount", 25.0, 0.0, 100.0, 1.0),
            ToolParam::slider("denoise", "Denoise Strength", 15.0, 0.0, 100.0, 1.0),
        ]),
        tool!(slug: "img-deskew", title: "Document Scan Auto-Deskew", desc: "Detect page rotation angle via Hough projection and straighten tilted scans", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp", "tiff"], out_exts: &["png", "jpg", "webp"], wasm: true, mem: 4.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::toggle("auto_crop_margin", "Trim Border Artifacts", true),
        ]),
        tool!(slug: "img-svg-sanitize", title: "SVG Optimizer & XXE Sanitizer", desc: "Strip malicious scripts/entities and minify SVG paths via SVGO", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["svg"], out_exts: &["svg"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::number("precision", "Path Decimal Precision", 2.0, 1.0, 6.0),
        ]),
        tool!(slug: "img-raster-to-svg", title: "Raster to Vector Tracer (VTracer)", desc: "Convert logos and raster artwork into clean multi-color SVG paths", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["png", "jpg", "webp", "bmp"], out_exts: &["svg"], wasm: true, mem: 5.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 3, params: vec![
            ToolParam::select("color_mode", "Color Mode", "color", &["color", "binary"]),
            ToolParam::slider("filter_speckle", "Speckle Filter", 4.0, 0.0, 16.0, 1.0),
        ]),
        tool!(slug: "img-seam-carve", title: "Content-Aware Seam Carving", desc: "Retarget image aspect ratios without distorting focal subjects (Caire)", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "jpg", "webp"], wasm: false, mem: 4.0, bin: Some("caire"), pool: WorkerPool::Image, weight: 3, params: vec![
            ToolParam::number("width", "Target Width (px)", 1080.0, 64.0, 8192.0),
            ToolParam::number("height", "Target Height (px)", 1080.0, 64.0, 8192.0),
        ]),
        tool!(slug: "img-ico-favicon", title: "Multi-Size Favicon & ICO Builder", desc: "Generate multi-resolution 16x16 to 256x256 Windows ICO bundles", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["png", "jpg", "webp", "svg"], out_exts: &["ico"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::toggle("include_256", "Include 256x256 PNG Frame", true),
        ]),
        tool!(slug: "img-svg-rasterize", title: "SVG High-DPI Rasterizer", desc: "Render scalable SVG graphics into crisp PNG, WebP, or JPG at custom DPI", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["svg"], out_exts: &["png", "webp", "jpg"], wasm: true, mem: 3.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::number("scale", "Render Scale Multiplier", 2.0, 1.0, 16.0),
        ]),
        tool!(slug: "img-heic-convert", title: "Apple HEIC/HEIF Decoder", desc: "Convert iPhone HEIC photos to JPG, PNG, WebP, or AVIF with full color fidelity", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["heic"], out_exts: &["jpg", "png", "webp", "avif"], wasm: false, mem: 4.0, bin: Some("libvips"), pool: WorkerPool::Image, weight: 2, params: vec![
            ToolParam::slider("quality", "Output Quality", 90.0, 10.0, 100.0, 1.0),
        ]),
        tool!(slug: "img-raw-develop", title: "Camera RAW Developer (DNG/CR2/NEF/ARW)", desc: "Demosaic and tone-map digital camera RAW negatives to 16-bit TIFF, PNG, or JPG", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["dng"], out_exts: &["jpg", "png", "tiff", "webp"], wasm: false, mem: 6.0, bin: Some("dcraw"), pool: WorkerPool::Image, weight: 3, params: vec![
            ToolParam::select("white_balance", "White Balance", "camera", &["camera", "auto", "daylight", "tungsten"]),
        ]),
        tool!(slug: "img-psd-flatten", title: "Adobe PSD Layer Flattener", desc: "Render multi-layer Photoshop PSD files to PNG, JPG, WebP, or TIFF", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["psd"], out_exts: &["png", "jpg", "webp", "tiff"], wasm: false, mem: 5.0, bin: Some("libvips"), pool: WorkerPool::Image, weight: 2, params: vec![
            ToolParam::slider("quality", "Output Quality", 92.0, 10.0, 100.0, 1.0),
        ]),
        tool!(slug: "img-gif-optimize", title: "Animated GIF Lossy Optimizer", desc: "Reduce animated GIF size via frame-diff transparency and 256-color quantization", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["gif"], out_exts: &["gif", "webp", "apng"], wasm: true, mem: 5.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::slider("colors", "Max Palette Colors", 128.0, 16.0, 256.0, 8.0),
        ]),
        tool!(slug: "img-apng-maker", title: "Animated APNG & WebP Assembler", desc: "Combine sequential PNG/WebP frames or convert GIF to 24-bit alpha APNG", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["gif", "png", "webp"], out_exts: &["apng", "webp"], wasm: true, mem: 4.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::number("fps", "Frame Rate (FPS)", 24.0, 1.0, 60.0),
        ]),
        tool!(slug: "img-palette-extract", title: "Dominant Color Palette Extractor", desc: "Extract quantized hex/RGB brand color swatches into JSON or CSS variables", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Data, in_exts: std_img_in, out_exts: &["json"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::number("swatch_count", "Number of Swatches", 6.0, 2.0, 16.0),
        ]),
    ]);

    // =========================================================================
    // 2. PDF & DOCUMENT ENGINEERING TOOLS
    // =========================================================================
    tools.extend([
        tool!(slug: "pdf-merge", title: "Merge PDF Documents", desc: "Combine multiple PDF files in exact sequence with bookmark preservation", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 3.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::toggle("keep_bookmarks", "Preserve Outlines & Bookmarks", true),
        ]),
        tool!(slug: "pdf-split", title: "Split & Extract PDF Pages", desc: "Extract custom page ranges or split every page into individual PDFs", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf", "zip"], wasm: true, mem: 3.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::text("page_range", "Page Range (e.g. 1-3, 5, 8-10)", "1-5"),
        ]),
        tool!(slug: "pdf-compress", title: "PDF Structural & DPI Compressor", desc: "Downsample embedded raster images and deduplicate PDF object streams", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.5, bin: Some("gs"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::select("preset", "Compression Level", "ebook", &["screen", "ebook", "printer", "prepress"]),
        ]),
        tool!(slug: "pdf-rotate", title: "Rotate PDF Pages", desc: "Rotate all or selected PDF pages by 90, 180, or 270 degrees", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::select("degrees", "Rotation Angle", "90", &["90", "180", "270"]),
            ToolParam::text("pages", "Target Pages (blank = all)", ""),
        ]),
        tool!(slug: "pdf-protect-encrypt", title: "AES-256 PDF Encryption", desc: "Lock PDFs with open passwords and granular print/copy permissions", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 2.5, bin: Some("qpdf"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::text("user_password", "Document Open Password", ""),
            ToolParam::toggle("allow_print", "Allow High-Resolution Printing", true),
        ]),
        tool!(slug: "pdf-unlock-decrypt", title: "Decrypt Authorized PDF", desc: "Remove password restrictions from PDFs you own", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 2.5, bin: Some("qpdf"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::text("password", "Current PDF Password", ""),
        ]),
        tool!(slug: "pdf-watermark", title: "PDF Diagonal Stamp & Watermark", desc: "Stamp vector text watermarks across every page of a PDF", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 3.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::text("text", "Stamp Text", "CONFIDENTIAL"),
            ToolParam::slider("opacity", "Opacity (%)", 25.0, 5.0, 90.0, 5.0),
        ]),
        tool!(slug: "pdf-page-numbers", title: "Add PDF Page Numbers", desc: "Insert formatted Bates or footer page numbers across PDF documents", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::select("position", "Footer Position", "bottom_center", &["bottom_left", "bottom_center", "bottom_right", "top_right"]),
        ]),
        tool!(slug: "pdf-flatten", title: "Flatten PDF Forms & Annotations", desc: "Bake interactive AcroForm fields and comments into static page content", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.0, bin: Some("gs"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "pdf-repair", title: "Repair Corrupted PDF XRef Table", desc: "Rebuild broken cross-reference tables and recover damaged PDF streams", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.0, bin: Some("qpdf"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "pdf-extract-images", title: "Extract Embedded PDF Images", desc: "Losslessly extract all original raster images inside a PDF into a ZIP archive", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Archive, in_exts: &["pdf"], out_exts: &["zip"], wasm: false, mem: 3.5, bin: Some("pdfimages"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "pdf-extract-text", title: "Extract Plain Text from PDF", desc: "Dump structured UTF-8 text from digital PDFs in pure Rust WASM", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["txt"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),
        tool!(slug: "pdf-to-images", title: "Render PDF Pages to Images", desc: "Rasterize PDF pages into high-DPI PNG, JPG, or WebP images", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Image, in_exts: &["pdf"], out_exts: &["png", "jpg", "webp"], wasm: false, mem: 4.0, bin: Some("gs"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::number("dpi", "Render DPI", 200.0, 72.0, 600.0),
        ]),
        tool!(slug: "images-to-pdf", title: "Compile Images to Multi-Page PDF", desc: "Assemble JPG, PNG, and WebP images into a clean A4/Letter or fitted PDF", cat: ToolCategory::PdfDocs, in_mod: Modality::Image, out_mod: Modality::Document, in_exts: &["jpg", "png", "webp", "tiff"], out_exts: &["pdf"], wasm: true, mem: 3.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::select("page_size", "Page Geometry", "fit", &["fit", "a4", "letter"]),
        ]),
        tool!(slug: "pdf-to-docx", title: "PDF to Editable Word (DOCX)", desc: "Reconstruct paragraphs, tables, and layout from PDF into DOCX", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["docx"], wasm: false, mem: 4.5, bin: Some("soffice"), pool: WorkerPool::Docs, weight: 3, params: vec![]),
        tool!(slug: "office-doc-to-pdf", title: "Word & ODT Document to PDF", desc: "Headless LibreOffice rendering of DOCX, DOC, ODT, and RTF to PDF", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["docx", "odt", "rtf"], out_exts: &["pdf"], wasm: false, mem: 5.0, bin: Some("soffice"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::toggle("pdfa", "Export as Archival PDF/A-1b", false),
        ]),
        tool!(slug: "office-sheet-to-pdf", title: "Excel & ODS Spreadsheet to PDF", desc: "Render XLSX and ODS workbooks cleanly to paginated PDF", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["xlsx", "ods"], out_exts: &["pdf"], wasm: false, mem: 5.0, bin: Some("soffice"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::toggle("fit_width", "Fit All Columns on One Page Wide", true),
        ]),
        tool!(slug: "office-slide-to-pdf", title: "PowerPoint & ODP Slides to PDF", desc: "Convert PPTX and ODP slide decks to crisp vector PDF handouts", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pptx", "odp"], out_exts: &["pdf"], wasm: false, mem: 5.0, bin: Some("soffice"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "md-to-pdf", title: "Markdown to Typeset PDF (Pandoc)", desc: "Compile GitHub-flavored Markdown with tables and math into PDF via XeLaTeX", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["md"], out_exts: &["pdf", "docx", "html", "epub"], wasm: false, mem: 4.0, bin: Some("pandoc"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::toggle("toc", "Generate Table of Contents", false),
        ]),
        tool!(slug: "tex-to-pdf", title: "LaTeX Source to PDF (XeLaTeX)", desc: "Compile Unicode LaTeX academic manuscripts to publication-grade PDF", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["tex"], out_exts: &["pdf"], wasm: false, mem: 4.5, bin: Some("xelatex"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "ebook-convert", title: "eBook Converter (EPUB / MOBI / PDF)", desc: "Convert and reflow eBooks across EPUB, MOBI, AZW3, and PDF via Calibre", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["epub", "mobi", "pdf"], out_exts: &["epub", "mobi", "pdf"], wasm: false, mem: 4.5, bin: Some("ebook-convert"), pool: WorkerPool::Docs, weight: 3, params: vec![]),
        tool!(slug: "iwork-convert", title: "Apple iWork (Pages / Numbers / Keynote)", desc: "Extract previews and convert Apple Pages, Numbers, and Keynote files to PDF/Office", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pages", "numbers", "key"], out_exts: &["pdf", "docx", "xlsx", "pptx"], wasm: false, mem: 4.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![]),
        tool!(slug: "drawio-export", title: "Draw.io Diagram Exporter", desc: "Render .drawio XML architecture diagrams to SVG, PDF, or PNG", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["drawio"], out_exts: &["pdf", "svg", "png"], wasm: false, mem: 4.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![]),
        tool!(slug: "email-convert", title: "Email Archive (EML / MSG) to PDF", desc: "Render email headers, HTML body, and inline attachments into PDF or HTML", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["eml"], out_exts: &["pdf", "html"], wasm: false, mem: 3.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![]),
    ]);

    // =========================================================================
    // 3. VIDEO & ANIMATION TOOLS
    // =========================================================================
    let std_vid_in = &["mp4", "webm", "mkv", "mov", "avi"];
    let std_vid_out = &["mp4", "webm", "mkv", "mov"];

    tools.extend([
        tool!(slug: "vid-compress-h264", title: "H.264 / HEVC Video Compressor", desc: "Shrink video file sizes using CRF two-pass rate control with AAC audio", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: std_vid_in, out_exts: std_vid_out, wasm: false, mem: 4.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 3, params: vec![
            ToolParam::select("codec", "Video Codec", "libx264", &["libx264", "libx265", "libsvtav1"]),
            ToolParam::slider("crf", "Constant Rate Factor (CRF)", 23.0, 14.0, 38.0, 1.0),
        ]),
        tool!(slug: "vid-trim-cut", title: "Frame-Accurate Video Trimmer", desc: "Cut video clips by start and end timestamps with optional stream copy", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: std_vid_in, out_exts: std_vid_out, wasm: false, mem: 3.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::text("start_time", "Start Timestamp (HH:MM:SS)", "00:00:00"),
            ToolParam::text("end_time", "End Timestamp (HH:MM:SS)", "00:00:30"),
            ToolParam::toggle("stream_copy", "Lossless Keyframe Copy (Instant)", true),
        ]),
        tool!(slug: "vid-merge-concat", title: "Merge & Concatenate Videos", desc: "Join multiple clips seamlessly with automatic resolution normalization", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: std_vid_in, out_exts: &["mp4", "mkv"], wasm: false, mem: 4.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 3, params: vec![]),
        tool!(slug: "vid-resize-scale", title: "Video Resolution Scaler", desc: "Downscale 4K footage to 1080p, 720p, or vertical 9:16 social dimensions", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: std_vid_in, out_exts: std_vid_out, wasm: false, mem: 3.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::select("resolution", "Target Resolution", "1080p", &["2160p", "1440p", "1080p", "720p", "480p"]),
        ]),
        tool!(slug: "vid-extract-audio", title: "Extract Audio Track from Video", desc: "Demux or transcode video soundtracks to FLAC, WAV, MP3, or Opus", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Audio, in_exts: std_vid_in, out_exts: &["flac", "wav", "mp3", "opus", "aac", "m4a"], wasm: false, mem: 2.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::select("bitrate", "Lossy Bitrate (kbps)", "192", &["128", "192", "256", "320"]),
        ]),
        tool!(slug: "vid-mute-audio", title: "Strip Audio Track from Video", desc: "Remove audio streams completely with zero video re-encoding", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: std_vid_in, out_exts: std_vid_out, wasm: false, mem: 2.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 1, params: vec![]),
        tool!(slug: "vid-burn-subtitles", title: "Hardcode / Burn Subtitles", desc: "Render SRT or ASS styled subtitles directly into video frames", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: std_vid_in, out_exts: &["mp4", "mkv"], wasm: false, mem: 4.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 3, params: vec![
            ToolParam::number("font_size", "Subtitle Font Size", 24.0, 12.0, 72.0),
        ]),
        tool!(slug: "vid-to-gif", title: "High-Palette Video to GIF / WebP", desc: "Two-pass custom palette generation for crisp, smooth animated GIFs", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Image, in_exts: std_vid_in, out_exts: &["gif", "webp"], wasm: false, mem: 3.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 3, params: vec![
            ToolParam::number("fps", "Output FPS", 15.0, 5.0, 30.0),
            ToolParam::number("width", "Max Width (px)", 640.0, 120.0, 1920.0),
        ]),
        tool!(slug: "vid-thumbnail-extract", title: "Extract Video Keyframe Thumbnails", desc: "Capture full-resolution PNG/JPG stills at specific timestamps", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Image, in_exts: std_vid_in, out_exts: &["png", "jpg", "webp"], wasm: false, mem: 2.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::text("timestamp", "Capture Timestamp", "00:00:02"),
        ]),
        tool!(slug: "tgs-sticker-convert", title: "Telegram TGS Lottie Sticker Converter", desc: "Render vector .tgs Telegram stickers to transparent WebM, GIF, or APNG", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: &["tgs"], out_exts: &["webm", "gif", "apng", "png"], wasm: false, mem: 3.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![
            ToolParam::number("size", "Output Dimension (px)", 512.0, 64.0, 1024.0),
        ]),
    ]);

    // =========================================================================
    // 4. AUDIO & SUBTITLE TOOLS
    // =========================================================================
    let std_aud_in = &["mp3", "wav", "flac", "ogg", "opus", "aac", "m4a"];

    tools.extend([
        tool!(slug: "aud-normalize-lufs", title: "EBU R128 Loudness Normalizer", desc: "Normalize podcast and music tracks to exact -14 or -16 LUFS broadcast targets", cat: ToolCategory::Audio, in_mod: Modality::Audio, out_mod: Modality::Audio, in_exts: std_aud_in, out_exts: std_aud_in, wasm: false, mem: 2.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::slider("target_lufs", "Integrated Loudness (LUFS)", -14.0, -24.0, -8.0, 0.5),
        ]),
        tool!(slug: "aud-trim-cut", title: "Precision Audio Cutter", desc: "Trim audio files cleanly with optional fade-in and fade-out ramps", cat: ToolCategory::Audio, in_mod: Modality::Audio, out_mod: Modality::Audio, in_exts: std_aud_in, out_exts: std_aud_in, wasm: false, mem: 2.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::text("start_time", "Start Time", "00:00:00"),
            ToolParam::text("end_time", "End Time", "00:01:00"),
        ]),
        tool!(slug: "aud-merge-join", title: "Join & Concatenate Audio Tracks", desc: "Merge multiple audio tracks into a single continuous file", cat: ToolCategory::Audio, in_mod: Modality::Audio, out_mod: Modality::Audio, in_exts: std_aud_in, out_exts: &["flac", "mp3", "wav", "opus"], wasm: false, mem: 2.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![]),
        tool!(slug: "aud-noise-reduce", title: "Spectral Voice Denoiser", desc: "Suppress background hum, fan noise, and hiss using FFT spectral gating", cat: ToolCategory::Audio, in_mod: Modality::Audio, out_mod: Modality::Audio, in_exts: std_aud_in, out_exts: &["flac", "wav", "mp3", "opus"], wasm: false, mem: 3.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::slider("noise_floor_db", "Noise Floor (dB)", -25.0, -60.0, -10.0, 1.0),
        ]),
        tool!(slug: "aud-pitch-tempo", title: "Pitch & Tempo Shifter", desc: "Adjust playback speed without chipmunk pitch distortion via Rubberband/asetrate", cat: ToolCategory::Audio, in_mod: Modality::Audio, out_mod: Modality::Audio, in_exts: std_aud_in, out_exts: std_aud_in, wasm: false, mem: 2.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::slider("tempo", "Tempo Multiplier", 1.0, 0.5, 2.0, 0.05),
        ]),
        tool!(slug: "aud-waveform-png", title: "Audio Waveform Visualizer PNG", desc: "Generate high-resolution transparent waveform PNG renders from audio tracks", cat: ToolCategory::Audio, in_mod: Modality::Audio, out_mod: Modality::Image, in_exts: std_aud_in, out_exts: &["png"], wasm: false, mem: 2.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![
            ToolParam::number("width", "Waveform Width (px)", 1600.0, 320.0, 4096.0),
            ToolParam::number("height", "Waveform Height (px)", 320.0, 64.0, 1080.0),
        ]),
        tool!(slug: "sub-convert", title: "Subtitle Format Converter (SRT / ASS / VTT)", desc: "Convert and re-encode subtitle timing tracks across SRT, ASS, and WebVTT", cat: ToolCategory::Audio, in_mod: Modality::Subtitle, out_mod: Modality::Subtitle, in_exts: &["srt", "ass", "vtt"], out_exts: &["srt", "ass", "vtt"], wasm: true, mem: 1.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),
        tool!(slug: "sub-shift-sync", title: "Subtitle Timestamp Shift & Sync", desc: "Offset subtitle cues forward or backward by exact milliseconds", cat: ToolCategory::Audio, in_mod: Modality::Subtitle, out_mod: Modality::Subtitle, in_exts: &["srt", "ass", "vtt"], out_exts: &["srt", "ass", "vtt"], wasm: true, mem: 1.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::number("offset_ms", "Time Shift (milliseconds)", 0.0, -300000.0, 300000.0),
        ]),
        tool!(slug: "url-media-fetch", title: "URL & Media Stream Ingestor", desc: "Download direct files or extract video/audio streams safely via SSRF-locked yt-dlp", cat: ToolCategory::Video, in_mod: Modality::Data, out_mod: Modality::Video, in_exts: &["txt", "json"], out_exts: &["mp4", "mkv", "flac", "mp3", "srt"], wasm: false, mem: 3.5, bin: Some("yt-dlp"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::select("mode", "Fetch Mode", "video_mp4", &["original", "video_mp4", "audio_flac", "audio_mp3", "subtitles_srt"]),
        ]),
    ]);

    // =========================================================================
    // 5. AI STUDIO & NEURAL PROCESSING TOOLS
    // =========================================================================
    tools.extend([
        tool!(slug: "ai-bg-remove", title: "AI Background Remover (BiRefNet / RMBG)", desc: "Hair-level subject segmentation outputting transparent PNG or WebP", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "webp"], wasm: true, mem: 6.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::toggle("alpha_matting", "Refine Hair & Fur Alpha Edges", true),
        ]),
        tool!(slug: "ai-gif-bg-remove", title: "Animated GIF Background Remover", desc: "Frame-consistent neural matting for animated GIFs and WebP loops", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["gif", "webp"], out_exts: &["webp", "gif"], wasm: false, mem: 7.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 4, params: vec![]),
        tool!(slug: "ai-upscale-2x", title: "AI Super-Resolution 2x (Real-ESRGAN)", desc: "Reconstruct crisp textures and edges at 2x resolution without ringing", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "webp", "jpg"], wasm: true, mem: 7.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::select("model", "Model Variant", "realesrgan-x4plus", &["realesrgan-x4plus", "realesrgan-anime"]),
        ]),
        tool!(slug: "ai-upscale-4x", title: "AI Super-Resolution 4x (Real-ESRGAN)", desc: "Upscale low-resolution photos and artwork 4x for large-format print", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "webp", "jpg"], wasm: false, mem: 8.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 4, params: vec![]),
        tool!(slug: "ai-denoise-restore", title: "Neural Image Denoiser (NAFNet / SCUNet)", desc: "Remove heavy low-light ISO grain and JPEG block artifacts", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "webp", "jpg"], wasm: false, mem: 6.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![]),
        tool!(slug: "ai-inpaint-erase", title: "AI Magic Eraser & Object Removal (LaMa)", desc: "Erase unwanted objects, text, or blemishes using Fourier convolution inpainting", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "webp", "jpg"], wasm: false, mem: 7.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![]),
        tool!(slug: "ai-outpaint-expand", title: "AI Canvas Outpaint Expander", desc: "Extend image borders seamlessly to fit new aspect ratios", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "webp", "jpg"], wasm: false, mem: 7.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 4, params: vec![
            ToolParam::select("target_ratio", "Expanded Aspect Ratio", "16:9", &["16:9", "9:16", "4:3", "1:1"]),
        ]),
        tool!(slug: "ai-face-blur-privacy", title: "Auto Face Detection & Privacy Blur", desc: "Automatically detect all faces in photos and apply Gaussian or pixel blur", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["jpg", "png", "webp"], wasm: true, mem: 5.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![
            ToolParam::select("mask_style", "Privacy Mask Style", "gaussian", &["gaussian", "pixelate", "solid_box"]),
        ]),
        tool!(slug: "ai-face-restore", title: "Portrait Face Restoration (CodeFormer)", desc: "Recover facial detail in blurry or vintage portraits", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "jpg", "webp"], wasm: false, mem: 7.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::slider("fidelity", "Identity Fidelity Weight", 0.7, 0.0, 1.0, 0.05),
        ]),
        tool!(slug: "ai-ocr-searchable-pdf", title: "OCR Scanned PDF to Searchable PDF", desc: "Inject an invisible selectable text layer onto scanned PDFs via PaddleOCR", cat: ToolCategory::AiStudio, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 6.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::select("lang", "OCR Language", "en", &["en", "bn", "ar", "es", "fr", "de", "hi", "zh", "ja", "ko"]),
        ]),
        tool!(slug: "ai-ocr-markdown", title: "Image & Scan to Structured Markdown OCR", desc: "Extract paragraphs and tables from screenshots or scans into Markdown", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Document, in_exts: &["png", "jpg", "webp", "pdf"], out_exts: &["md", "txt"], wasm: true, mem: 5.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::select("lang", "OCR Language", "en", &["en", "bn", "ar", "es", "fr", "de", "hi", "zh", "ja", "ko"]),
        ]),
        tool!(slug: "ai-transcribe-srt", title: "Whisper Speech-to-Subtitle (SRT / VTT)", desc: "Transcribe audio or video into timestamped SRT or WebVTT captions", cat: ToolCategory::AiStudio, in_mod: Modality::Audio, out_mod: Modality::Subtitle, in_exts: &["mp3", "wav", "flac", "m4a", "opus", "mp4", "mkv", "webm"], out_exts: &["srt", "vtt"], wasm: false, mem: 7.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::select("model_size", "Whisper Model", "small", &["tiny", "base", "small", "medium", "large-v3"]),
            ToolParam::select("language", "Spoken Language", "auto", &["auto", "en", "bn", "ar", "es", "fr", "de", "hi", "ja"]),
        ]),
        tool!(slug: "ai-transcribe-txt", title: "Whisper Speech-to-Text Transcript", desc: "Generate clean punctuation-restored transcripts in TXT or JSON with word timings", cat: ToolCategory::AiStudio, in_mod: Modality::Audio, out_mod: Modality::Document, in_exts: &["mp3", "wav", "flac", "m4a", "opus", "mp4", "mkv", "webm"], out_exts: &["txt", "json"], wasm: false, mem: 7.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::select("model_size", "Whisper Model", "small", &["tiny", "base", "small", "medium", "large-v3"]),
        ]),
    ]);

    // =========================================================================
    // 6. 3D MESH & CAD ENGINEERING TOOLS
    // =========================================================================
    let mesh_formats = &["glb", "gltf", "obj", "stl", "fbx", "ply"];

    tools.extend([
        tool!(slug: "mesh-convert", title: "3D Mesh Format Converter (GLB / OBJ / STL / FBX)", desc: "Convert 3D models across glTF 2.0, Wavefront OBJ, STL, FBX, and PLY", cat: ToolCategory::MeshCad, in_mod: Modality::Mesh3d, out_mod: Modality::Mesh3d, in_exts: mesh_formats, out_exts: &["glb", "gltf", "obj", "stl", "ply"], wasm: false, mem: 4.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![
            ToolParam::toggle("draco_compress", "Apply Draco Geometry Compression", true),
        ]),
        tool!(slug: "mesh-decimate-simplify", title: "3D Polygon Mesh Decimator", desc: "Reduce triangle count for real-time WebGL and mobile 3D performance", cat: ToolCategory::MeshCad, in_mod: Modality::Mesh3d, out_mod: Modality::Mesh3d, in_exts: &["glb", "gltf", "obj", "stl", "ply"], out_exts: &["glb", "obj", "stl"], wasm: false, mem: 4.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![
            ToolParam::slider("target_ratio", "Retained Triangle Ratio", 0.5, 0.05, 0.95, 0.05),
        ]),
        tool!(slug: "mesh-turntable-render", title: "3D Model Headless Preview & Turntable", desc: "Render studio-lit PNG thumbnail or 360-degree MP4 turntable video of any 3D mesh", cat: ToolCategory::MeshCad, in_mod: Modality::Mesh3d, out_mod: Modality::Image, in_exts: mesh_formats, out_exts: &["png", "mp4"], wasm: false, mem: 5.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::number("resolution", "Render Size (px)", 1024.0, 256.0, 2048.0),
        ]),
        tool!(slug: "cad-dxf-export", title: "CAD DXF/DWG to Vector SVG & PDF", desc: "Plot AutoCAD DXF and DWG blueprints with layer lineweights to SVG, PDF, or PNG", cat: ToolCategory::MeshCad, in_mod: Modality::Cad, out_mod: Modality::Document, in_exts: &["dxf", "dwg"], out_exts: &["svg", "pdf", "png"], wasm: false, mem: 4.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![
            ToolParam::select("background", "Background Theme", "white", &["white", "dark_cad", "transparent"]),
        ]),
    ]);

    // =========================================================================
    // 7. DATA, CODE & DEVELOPER FORMAT TOOLS
    // =========================================================================
    tools.extend([
        tool!(slug: "data-csv-json", title: "Bidirectional CSV <-> JSON Transformer", desc: "Stream-parse large CSV tables to typed JSON arrays or flatten JSON to CSV", cat: ToolCategory::DataDev, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["csv", "json"], out_exts: &["json", "csv"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::select("delimiter", "CSV Delimiter", ",", &[",", ";", "\t", "|"]),
        ]),
        tool!(slug: "data-json-yaml-toml", title: "Config Converter (JSON / YAML / TOML / XML)", desc: "Convert structured configuration files losslessly across JSON, YAML, TOML, and XML", cat: ToolCategory::DataDev, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["json", "yaml", "toml", "xml"], out_exts: &["json", "yaml", "toml", "xml"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::number("indent", "Indentation Spaces", 2.0, 0.0, 8.0),
        ]),
        tool!(slug: "data-csv-to-sql", title: "CSV / JSON to SQL INSERT & DDL Generator", desc: "Infer column types and emit parameterized PostgreSQL or SQLite CREATE + INSERT scripts", cat: ToolCategory::DataDev, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["csv", "json"], out_exts: &["sql"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::text("table_name", "Target SQL Table Name", "imported_records"),
        ]),
        tool!(slug: "data-xlsx-csv", title: "Excel XLSX <-> CSV / JSON Extractor", desc: "Convert spreadsheet sheets directly into clean UTF-8 CSV or JSON datasets", cat: ToolCategory::DataDev, in_mod: Modality::Document, out_mod: Modality::Data, in_exts: &["xlsx", "ods", "csv"], out_exts: &["csv", "json", "xlsx"], wasm: false, mem: 3.5, bin: Some("soffice"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "data-parquet-to-csv", title: "Apache Parquet to CSV / JSON Reader", desc: "Inspect and export columnar Apache Parquet files to CSV or JSON", cat: ToolCategory::DataDev, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["parquet"], out_exts: &["csv", "json"], wasm: false, mem: 4.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![]),
        tool!(slug: "dev-html-markdown", title: "HTML <-> Markdown Clean Converter", desc: "Convert web HTML into clean GitHub-flavored Markdown or render Markdown to HTML", cat: ToolCategory::DataDev, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["html", "md"], out_exts: &["md", "html"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),
    ]);

    // =========================================================================
    // 8. ARCHIVES, FONTS & CRYPTO ENVELOPE TOOLS
    // =========================================================================
    tools.extend([
        tool!(slug: "arc-zip-pack-unpack", title: "Streaming ZIP Pack & Extract (OPFS)", desc: "Create or extract multi-GB ZIP archives directly in browser OPFS without RAM spikes", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Archive, out_mod: Modality::Archive, in_exts: &["zip"], out_exts: &["zip"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::slider("compression_level", "Deflate Level", 6.0, 0.0, 9.0, 1.0),
        ]),
        tool!(slug: "arc-tar-zstd", title: "TAR.GZ & Zstandard Archive Converter", desc: "Compress and extract TAR, GZIP, and ZSTD archives at native Rust speeds", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Archive, out_mod: Modality::Archive, in_exts: &["tar", "gz", "zst", "zip"], out_exts: &["zst", "gz", "tar", "zip"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::slider("zstd_level", "Zstd Compression Level", 6.0, 1.0, 19.0, 1.0),
        ]),
        tool!(slug: "arc-7z-rar-to-zip", title: "7z & RAR to Universal ZIP Converter", desc: "Unpack 7-Zip and RAR archives safely and repackage as standard ZIP", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Archive, out_mod: Modality::Archive, in_exts: &["7z", "rar"], out_exts: &["zip", "zst"], wasm: false, mem: 3.5, bin: Some("7z"), pool: WorkerPool::System, weight: 2, params: vec![]),
        tool!(slug: "font-web-convert", title: "Web Font Converter (TTF / OTF / WOFF / WOFF2)", desc: "Compress TrueType and OpenType fonts into Brotli-backed WOFF2 web fonts", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Font, out_mod: Modality::Font, in_exts: &["ttf", "otf", "woff", "woff2"], out_exts: &["woff2", "woff", "ttf", "otf"], wasm: false, mem: 2.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 1, params: vec![
            ToolParam::text("unicode_subset", "Unicode Subset Range (optional)", ""),
        ]),
        tool!(slug: "comic-cbz-pdf", title: "Comic Book Archive (CBZ / CBR <-> PDF)", desc: "Convert digital comic archives between CBZ, CBR, and PDF", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Archive, out_mod: Modality::Document, in_exts: &["cbz", "cbr", "pdf"], out_exts: &["pdf", "cbz"], wasm: false, mem: 4.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![]),
        tool!(slug: "crypto-p7m-extract", title: "PKCS#7 (.p7m / .p7s) Envelope Extractor", desc: "Verify and unwrap digitally signed CAdES/PKCS#7 payloads to their inner file", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Archive, out_mod: Modality::Document, in_exts: &["p7m"], out_exts: &["pdf", "xml", "zip"], wasm: false, mem: 2.0, bin: Some("openssl"), pool: WorkerPool::System, weight: 1, params: vec![]),
    ]);

    // =========================================================================
    // 9. UNIVERSAL PAIRWISE DIRECT FORMAT CONVERTERS (152 TOOLS)
    // =========================================================================
    // Generates direct 1-hop tools for every image, audio, and video pair so
    // users and format_graph have zero-overhead direct edges.
    // =========================================================================
    // 10. EXTENDED PDF, DOCUMENT INTELLIGENCE & CREATOR SERVICES (+35 TOOLS)
    // =========================================================================
    tools.extend([
        // --- Complete iLovePDF Parity Additions ---
        tool!(slug: "pdf-to-pptx", title: "PDF to PowerPoint (PPTX)", desc: "Reconstruct PDF pages into editable PPTX slides with preserved layout", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pptx"], wasm: false, mem: 4.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![]),
        tool!(slug: "pdf-to-xlsx", title: "PDF Tables to Excel (XLSX)", desc: "Extract ruled and borderless PDF tables into multi-sheet XLSX workbooks", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["xlsx", "csv"], wasm: false, mem: 4.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![
            ToolParam::toggle("merge_pages", "Combine Tables Into Single Sheet", false),
        ]),
        tool!(slug: "pdf-annotate-edit", title: "Edit & Annotate PDF", desc: "Add text boxes, vector shapes, highlights, and freehand markup to PDFs", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 3.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),
        tool!(slug: "pdf-sign-esig", title: "Sign PDF (Visual & Cryptographic)", desc: "Place drawn or typed signatures and apply PAdES X.509 digital certificates", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.0, bin: Some("python3"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::text("signer_name", "Signer Display Name", ""),
            ToolParam::text("reason", "Signature Reason", "Approved"),
        ]),
        tool!(slug: "pdf-organize-pages", title: "Organize, Reorder & Delete PDF Pages", desc: "Rearrange page sequence, remove unwanted pages, or insert blank sheets", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 3.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::text("page_order", "Page Sequence (e.g. 1,3,2,5-8)", ""),
        ]),
        tool!(slug: "pdf-compare-diff", title: "Compare PDF Revisions (Visual & Text Diff)", desc: "Highlight added, deleted, and shifted content side-by-side across two PDFs", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf", "html"], wasm: false, mem: 4.5, bin: Some("python3"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::select("diff_mode", "Comparison Mode", "hybrid", &["hybrid", "visual_pixel", "semantic_text"]),
        ]),
        tool!(slug: "pdf-redact-burn", title: "Permanent PDF Redaction", desc: "Irreversibly purge sensitive text glyphs and vector regions from PDF streams", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.5, bin: Some("python3"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::text("redact_terms", "Comma-Separated Terms or Regex to Purge", ""),
        ]),
        tool!(slug: "pdf-crop-margins", title: "Crop PDF Page Margins", desc: "Trim PDF CropBox boundaries manually or auto-crop excess white margins", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::toggle("auto_trim_whitespace", "Auto-Detect Content Bounding Box", true),
            ToolParam::number("margin_pt", "Remaining Padding (pt)", 12.0, 0.0, 144.0),
        ]),
        tool!(slug: "pdf-form-fill-create", title: "PDF Interactive Form Builder & Filler", desc: "Auto-detect AcroForm fields, populate values, or add fillable form widgets", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.5, bin: Some("python3"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::toggle("auto_detect_fields", "Auto-Detect Blank Form Lines", true),
        ]),
        tool!(slug: "pdf-mobile-scan", title: "Document Scan Enhancer to PDF", desc: "Perspective-correct camera photos, whiten backgrounds, and compile clean PDFs", cat: ToolCategory::PdfDocs, in_mod: Modality::Image, out_mod: Modality::Document, in_exts: &["jpg", "png", "webp", "heic"], out_exts: &["pdf"], wasm: true, mem: 4.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::select("filter_mode", "Scan Tone Filter", "magic_color", &["magic_color", "bw_high_contrast", "grayscale", "original"]),
        ]),
        tool!(slug: "ai-doc-summarize", title: "AI Document Summarizer & Key Takeaways", desc: "Generate structured executive summaries and bullet points from PDFs or DOCX", cat: ToolCategory::AiStudio, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf", "docx", "md", "txt"], out_exts: &["md", "txt", "json"], wasm: false, mem: 5.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::select("length", "Summary Depth", "concise", &["tldr", "concise", "detailed_sections"]),
        ]),
        tool!(slug: "ai-doc-translate", title: "Layout-Preserving PDF Translator", desc: "Translate PDFs across 50+ languages while keeping fonts, columns, and tables intact", cat: ToolCategory::AiStudio, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 6.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 4, params: vec![
            ToolParam::select("target_lang", "Target Language", "en", &["en", "bn", "ar", "es", "fr", "de", "hi", "zh", "ja", "ko"]),
            ToolParam::toggle("bilingual_side_by_side", "Output Bilingual Dual-Page PDF", false),
        ]),

        // --- Advanced Print, Legal & Academic PDF Tools ---
        tool!(slug: "pdf-bates-stamp", title: "Legal Bates Numbering Stamper", desc: "Apply sequential Bates prefixes and zero-padded index stamps for legal discovery", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: true, mem: 2.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::text("prefix", "Bates Prefix", "CASE-"),
            ToolParam::number("start_num", "Starting Number", 1.0, 1.0, 999999.0),
        ]),
        tool!(slug: "pdf-booklet-impose", title: "Saddle-Stitch Booklet Imposition", desc: "Reorder and pair pages 2-up for folding and stapling printed booklets", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.0, bin: Some("pdfcpu"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "pdf-nup-grid", title: "N-Up Multiple Pages Per Sheet", desc: "Tile 2, 4, 6, or 9 PDF pages onto a single sheet for compact handouts", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.0, bin: Some("pdfcpu"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::select("grid", "Pages Per Sheet", "4", &["2", "4", "6", "9"]),
        ]),
        tool!(slug: "pdf-grayscale-print", title: "Convert PDF to Print Grayscale", desc: "Convert color PDFs to pure black-and-white grayscale streams", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.5, bin: Some("gs"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "pdf-remove-blank-pages", title: "Auto-Remove Blank Scanned Pages", desc: "Detect low-ink blank pages by luminance threshold and strip them automatically", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.5, bin: Some("python3"), pool: WorkerPool::Docs, weight: 2, params: vec![
            ToolParam::slider("ink_threshold", "Blank Threshold (%)", 0.5, 0.05, 5.0, 0.05),
        ]),
        tool!(slug: "pdf-toc-bookmarks", title: "Auto-Generate PDF Outline Bookmarks", desc: "Infer heading hierarchy by font size and inject clickable PDF bookmarks", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["pdf"], out_exts: &["pdf"], wasm: false, mem: 3.0, bin: Some("python3"), pool: WorkerPool::Docs, weight: 2, params: vec![]),

        // --- Document & Academic Intelligence ---
        tool!(slug: "ai-doc-chat-qa", title: "Document Citation Q&A Extractor", desc: "Answer targeted questions over documents with exact page-number citations", cat: ToolCategory::AiStudio, in_mod: Modality::Document, out_mod: Modality::Data, in_exts: &["pdf", "docx", "md", "txt"], out_exts: &["json", "md"], wasm: false, mem: 6.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::text("question", "Query Prompt", "Extract all dates, deadlines, and key obligations."),
        ]),
        tool!(slug: "ai-invoice-table-json", title: "Invoice & Receipt Structured Extractor", desc: "Parse line items, totals, dates, and vendor fields into typed JSON or CSV", cat: ToolCategory::AiStudio, in_mod: Modality::Document, out_mod: Modality::Data, in_exts: &["pdf", "png", "jpg"], out_exts: &["json", "csv"], wasm: false, mem: 5.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![]),
        tool!(slug: "ai-handwriting-ocr", title: "Handwriting Notes to Markdown OCR", desc: "Transcribe handwritten lecture notes and forms into clean Markdown text", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Document, in_exts: &["jpg", "png", "webp", "pdf"], out_exts: &["md", "txt"], wasm: false, mem: 6.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![]),
        tool!(slug: "docx-redline-compare", title: "Word DOCX Track-Changes Comparison", desc: "Compare two DOCX versions and output a redlined DOCX or HTML diff report", cat: ToolCategory::PdfDocs, in_mod: Modality::Document, out_mod: Modality::Document, in_exts: &["docx"], out_exts: &["docx", "html"], wasm: false, mem: 3.5, bin: Some("pandoc"), pool: WorkerPool::Docs, weight: 2, params: vec![]),
        tool!(slug: "bib-citation-convert", title: "Academic Citation Converter (BibTeX / RIS / JSON)", desc: "Convert reference libraries across BibTeX, RIS, EndNote XML, and CSL-JSON", cat: ToolCategory::DataDev, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["bib", "ris", "json"], out_exts: &["bib", "ris", "json", "md"], wasm: true, mem: 1.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),

        // --- Image, App Icon & Accessibility Tools ---
        tool!(slug: "img-app-icon-bundle", title: "iOS / Android / PWA App Icon Generator", desc: "Generate all platform icon sizes plus manifest.json in one downloadable ZIP", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Archive, in_exts: &["png", "svg", "webp"], out_exts: &["zip"], wasm: true, mem: 3.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::toggle("include_maskable", "Include Android Adaptive Maskable Icons", true),
        ]),
        tool!(slug: "img-spritesheet-pack", title: "CSS & Game Texture Spritesheet Packer", desc: "Pack multiple PNG sprites into an optimal atlas with CSS and JSON atlas maps", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Archive, in_exts: &["png", "webp"], out_exts: &["zip"], wasm: true, mem: 4.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![
            ToolParam::number("padding", "Sprite Padding (px)", 2.0, 0.0, 32.0),
        ]),
        tool!(slug: "img-perspective-flatten", title: "4-Point Perspective Warp Flattener", desc: "Rectify angled photos of whiteboards, posters, and documents into flat rectangles", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["png", "jpg", "webp"], wasm: true, mem: 4.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 2, params: vec![]),
        tool!(slug: "img-license-plate-blur", title: "Auto License Plate & Signage Privacy Blur", desc: "Detect vehicle number plates and blur them automatically before publishing", cat: ToolCategory::AiStudio, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["jpg", "png", "webp"], out_exts: &["jpg", "png", "webp"], wasm: false, mem: 5.5, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 2, params: vec![]),
        tool!(slug: "img-colorblind-proof", title: "Color Blindness Accessibility Simulator", desc: "Preview designs under Protanopia, Deuteranopia, and Tritanopia vision profiles", cat: ToolCategory::Image, in_mod: Modality::Image, out_mod: Modality::Image, in_exts: &["png", "jpg", "webp"], out_exts: &["png", "jpg"], wasm: true, mem: 3.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::select("deficiency", "Vision Profile", "deuteranopia", &["protanopia", "deuteranopia", "tritanopia", "achromatopsia"]),
        ]),

        // --- Video, Audio & Creator Utilities ---
        tool!(slug: "vid-auto-cut-silence", title: "Smart Silence & Dead-Air Remover", desc: "Automatically trim silent pauses from voiceovers and talking-head videos", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Video, in_exts: &["mp4", "mkv", "mov", "webm"], out_exts: &["mp4", "mkv"], wasm: false, mem: 4.0, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 3, params: vec![
            ToolParam::slider("silence_db", "Silence Threshold (dB)", -32.0, -55.0, -15.0, 1.0),
            ToolParam::slider("min_silence_sec", "Minimum Pause Duration (s)", 0.6, 0.2, 3.0, 0.1),
        ]),
        tool!(slug: "vid-chapter-split", title: "Split Video by Embedded Chapters", desc: "Export each MKV/MP4 chapter marker as an individual lossless video file in a ZIP", cat: ToolCategory::Video, in_mod: Modality::Video, out_mod: Modality::Archive, in_exts: &["mp4", "mkv", "mov"], out_exts: &["zip"], wasm: false, mem: 3.5, bin: Some("ffmpeg"), pool: WorkerPool::Media, weight: 2, params: vec![]),
        tool!(slug: "aud-stem-separate", title: "AI Music Stem Separator (Vocals / Drums / Bass)", desc: "Isolate vocals and instrumental stems using Demucs source separation", cat: ToolCategory::AiStudio, in_mod: Modality::Audio, out_mod: Modality::Archive, in_exts: &["mp3", "wav", "flac", "m4a"], out_exts: &["zip"], wasm: false, mem: 8.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 4, params: vec![
            ToolParam::select("stems", "Separation Mode", "2stems_vocals", &["2stems_vocals", "4stems_full"]),
        ]),
        tool!(slug: "aud-neural-tts", title: "Offline Neural Text-to-Speech (TTS)", desc: "Synthesize natural voiceovers from TXT or Markdown via Kokoro/Piper ONNX", cat: ToolCategory::AiStudio, in_mod: Modality::Document, out_mod: Modality::Audio, in_exts: &["txt", "md"], out_exts: &["wav", "mp3", "opus"], wasm: false, mem: 5.0, bin: Some("python3"), pool: WorkerPool::AiPython, weight: 3, params: vec![
            ToolParam::slider("speed", "Speech Rate", 1.0, 0.7, 1.5, 0.05),
        ]),

        // --- Developer, Privacy & Security Hygiene ---
        tool!(slug: "data-pii-anonymize", title: "PII & Sensitive Data Redactor (CSV / JSON / TXT)", desc: "Detect and mask emails, phone numbers, IDs, and card numbers before sharing datasets", cat: ToolCategory::DataDev, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["csv", "json", "txt"], out_exts: &["csv", "json", "txt"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![
            ToolParam::select("mask_mode", "Anonymization Mode", "redact_token", &["redact_token", "sha256_hash", "partial_mask"]),
        ]),
        tool!(slug: "sec-checksum-verify", title: "Cryptographic Checksum Generator (SHA-256 / BLAKE3)", desc: "Compute verifiable SHA-256, SHA-512, and BLAKE3 digests locally in WASM", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["zip", "pdf", "mp4", "iso", "json", "txt"], out_exts: &["txt", "json"], wasm: true, mem: 1.5, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),
        tool!(slug: "sec-binary-inspect-clean", title: "Trailing Payload & Metadata Inspector", desc: "Audit files for appended polyglot data after EOF markers and strip hidden streams", cat: ToolCategory::ArchiveCrypto, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["jpg", "png", "pdf", "zip"], out_exts: &["json"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),
        tool!(slug: "dev-openapi-postman", title: "OpenAPI 3.1 <-> Postman Collection Converter", desc: "Convert OpenAPI YAML/JSON specs into importable Postman v2.1 collections", cat: ToolCategory::DataDev, in_mod: Modality::Data, out_mod: Modality::Data, in_exts: &["yaml", "json"], out_exts: &["json", "yaml"], wasm: true, mem: 2.0, bin: None, pool: WorkerPool::BrowserWasm, weight: 1, params: vec![]),
    ]);

    let img_matrix = [
        "jpg", "png", "webp", "avif", "jxl", "qoi", "bmp", "tiff", "gif", "ico",
    ];
    for src in img_matrix {
        for dst in img_matrix {
            if src == dst {
                continue;
            }
            let weight = match dst {
                "png" | "jxl" | "qoi" | "tiff" | "bmp" => 1,
                "webp" | "avif" | "jpg" => 2,
                _ => 3,
            };
            tools.push(ToolDefinition {
                slug: format!("convert-{}-to-{}", src, dst),
                title: format!("{} to {} Converter", src.to_uppercase(), dst.to_uppercase()),
                description: format!(
                    "Convert {} images directly to {} in Browser Edge Rust WASM",
                    src.to_uppercase(),
                    dst.to_uppercase()
                ),
                category: ToolCategory::Image,
                input_modality: Modality::Image,
                output_modality: Modality::Image,
                input_exts: vec![src.to_string()],
                output_exts: vec![dst.to_string()],
                wasm_compatible: true,
                memory_multiplier: 4.0,
                required_binary: None,
                pool: WorkerPool::BrowserWasm,
                edge_weight: weight,
                params: vec![ToolParam::slider(
                    "quality", "Quality", 85.0, 1.0, 100.0, 1.0,
                )],
            });
        }
    }

    let aud_matrix = ["mp3", "wav", "flac", "ogg", "opus", "aac", "m4a"];
    for src in aud_matrix {
        for dst in aud_matrix {
            if src == dst {
                continue;
            }
            let weight = match dst {
                "flac" | "wav" => 1,
                _ => 2,
            };
            tools.push(ToolDefinition {
                slug: format!("convert-{}-to-{}", src, dst),
                title: format!(
                    "{} to {} Audio Converter",
                    src.to_uppercase(),
                    dst.to_uppercase()
                ),
                description: format!(
                    "Transcode {} audio tracks to {} with metadata preservation",
                    src.to_uppercase(),
                    dst.to_uppercase()
                ),
                category: ToolCategory::Audio,
                input_modality: Modality::Audio,
                output_modality: Modality::Audio,
                input_exts: vec![src.to_string()],
                output_exts: vec![dst.to_string()],
                wasm_compatible: false,
                memory_multiplier: 2.5,
                required_binary: Some("ffmpeg".to_string()),
                pool: WorkerPool::Media,
                edge_weight: weight,
                params: vec![ToolParam::select(
                    "bitrate",
                    "Bitrate (kbps)",
                    "192",
                    &["128", "192", "256", "320"],
                )],
            });
        }
    }

    let vid_matrix = ["mp4", "webm", "mkv", "mov", "avi"];
    for src in vid_matrix {
        for dst in vid_matrix {
            if src == dst {
                continue;
            }
            tools.push(ToolDefinition {
                slug: format!("convert-{}-to-{}", src, dst),
                title: format!(
                    "{} to {} Video Converter",
                    src.to_uppercase(),
                    dst.to_uppercase()
                ),
                description: format!(
                    "Remux or transcode {} video files into {} container",
                    src.to_uppercase(),
                    dst.to_uppercase()
                ),
                category: ToolCategory::Video,
                input_modality: Modality::Video,
                output_modality: Modality::Video,
                input_exts: vec![src.to_string()],
                output_exts: vec![dst.to_string()],
                wasm_compatible: false,
                memory_multiplier: 3.5,
                required_binary: Some("ffmpeg".to_string()),
                pool: WorkerPool::Media,
                edge_weight: 2,
                params: vec![ToolParam::slider(
                    "crf",
                    "Quality CRF",
                    23.0,
                    15.0,
                    35.0,
                    1.0,
                )],
            });
        }
    }

    tools
}

static CATALOG: Lazy<Vec<ToolDefinition>> = Lazy::new(build_catalog);

static SLUG_INDEX: Lazy<HashMap<String, &'static ToolDefinition>> = Lazy::new(|| {
    let mut map = HashMap::with_capacity(CATALOG.len());
    for tool in CATALOG.iter() {
        map.insert(tool.slug.clone(), tool);
    }
    map
});

pub fn all_tools() -> &'static [ToolDefinition] {
    &CATALOG
}

pub fn get_tool_by_slug(slug: &str) -> Option<&'static ToolDefinition> {
    SLUG_INDEX.get(slug).copied()
}

pub fn tools_by_category(category: ToolCategory) -> Vec<&'static ToolDefinition> {
    CATALOG.iter().filter(|t| t.category == category).collect()
}

pub fn search_tools(query: &str) -> Vec<&'static ToolDefinition> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return CATALOG.iter().collect();
    }
    let tokens: Vec<&str> = q.split_whitespace().collect();
    CATALOG
        .iter()
        .filter(|tool| {
            let hay = format!(
                "{} {} {} {} {}",
                tool.slug,
                tool.title.to_ascii_lowercase(),
                tool.description.to_ascii_lowercase(),
                tool.input_exts.join(" "),
                tool.output_exts.join(" ")
            );
            tokens.iter().all(|tok| hay.contains(tok))
        })
        .collect()
}
