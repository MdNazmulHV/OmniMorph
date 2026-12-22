//! Local image conversion: PNG, JPEG, WebP, GIF and BMP decode and
//! encode, with optional resize. Runs fully on device, no uploads.

use image::{DynamicImage, ImageFormat};
use std::io::Cursor;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("unsupported target format: {0}")]
    Unsupported(String),
    #[error("image decode failed: {0}")]
    Decode(String),
    #[error("image encode failed: {0}")]
    Encode(String),
    #[error("image is {width}x{height}, pixel limit is {limit}")]
    PixelBomb { width: u32, height: u32, limit: u64 },
}

pub const MAX_PIXELS: u64 = 100_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Png,
    Jpeg,
    WebP,
    Gif,
    Bmp,
}

impl Target {
    pub fn from_ext(ext: &str) -> Result<Self, EngineError> {
        match ext
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "png" => Ok(Self::Png),
            "jpg" | "jpeg" => Ok(Self::Jpeg),
            "webp" => Ok(Self::WebP),
            "gif" => Ok(Self::Gif),
            "bmp" => Ok(Self::Bmp),
            other => Err(EngineError::Unsupported(other.to_string())),
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
            Self::Gif => "gif",
            Self::Bmp => "bmp",
        }
    }

    fn format(self) -> ImageFormat {
        match self {
            Self::Png => ImageFormat::Png,
            Self::Jpeg => ImageFormat::Jpeg,
            Self::WebP => ImageFormat::WebP,
            Self::Gif => ImageFormat::Gif,
            Self::Bmp => ImageFormat::Bmp,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// JPEG quality 1 to 100. WebP encode is lossless in this engine.
    pub quality: u8,
    /// Resize so neither side exceeds this many pixels. None keeps size.
    pub max_dimension: Option<u32>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            quality: 85,
            max_dimension: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Report {
    pub width: u32,
    pub height: u32,
    pub input_bytes: usize,
    pub output_bytes: usize,
}

pub fn convert(
    input: &[u8],
    target: Target,
    options: &Options,
) -> Result<(Vec<u8>, Report), EngineError> {
    let img = image::load_from_memory(input).map_err(|e| EngineError::Decode(e.to_string()))?;
    let (width, height) = (img.width(), img.height());
    if width as u64 * height as u64 > MAX_PIXELS {
        return Err(EngineError::PixelBomb {
            width,
            height,
            limit: MAX_PIXELS,
        });
    }
    let img = match options.max_dimension {
        Some(max) if width > max || height > max => {
            img.resize(max, max, image::imageops::FilterType::Lanczos3)
        }
        _ => img,
    };
    let (out_width, out_height) = (img.width(), img.height());
    let mut buf = Cursor::new(Vec::new());
    match target {
        Target::Jpeg => {
            let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
                &mut buf,
                options.quality.clamp(1, 100),
            );
            rgb.write_with_encoder(encoder)
                .map_err(|e| EngineError::Encode(e.to_string()))?;
        }
        _ => {
            img.write_to(&mut buf, target.format())
                .map_err(|e| EngineError::Encode(e.to_string()))?;
        }
    }
    let output = buf.into_inner();
    Ok((
        output.clone(),
        Report {
            width: out_width,
            height: out_height,
            input_bytes: input.len(),
            output_bytes: output.len(),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_png() -> Vec<u8> {
        let img = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            64,
            48,
            image::Rgba([0, 180, 216, 255]),
        ));
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Png).unwrap();
        buf.into_inner()
    }

    #[test]
    fn converts_png_to_jpeg_webp_gif_bmp() {
        let png = sample_png();
        for target in [Target::Jpeg, Target::WebP, Target::Gif, Target::Bmp] {
            let (out, report) = convert(&png, target, &Options::default()).unwrap();
            assert!(!out.is_empty(), "{target:?} output empty");
            assert_eq!((report.width, report.height), (64, 48));
            // Round trip: output must decode again.
            image::load_from_memory(&out).unwrap();
        }
    }

    #[test]
    fn resize_caps_dimension() {
        let png = sample_png();
        let options = Options {
            quality: 80,
            max_dimension: Some(32),
        };
        let (_, report) = convert(&png, Target::Png, &options).unwrap();
        assert_eq!(report.width, 32);
        assert_eq!(report.height, 24);
    }

    #[test]
    fn rejects_garbage_and_unknown_target() {
        assert!(convert(b"not an image", Target::Png, &Options::default()).is_err());
        assert!(Target::from_ext("tiff").is_err());
    }
}
