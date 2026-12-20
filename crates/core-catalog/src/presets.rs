use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetProfile {
    WebOptimal,
    LosslessArchive,
    SocialFast,
    Print300Dpi,
    Balanced,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetConfig {
    pub profile: PresetProfile,
    pub label: &'static str,
    pub description: &'static str,
    pub image_quality: u8,
    pub avif_cq: u8,
    pub video_crf: u8,
    pub audio_bitrate_kbps: u16,
    pub pdf_dpi: u16,
    pub strip_metadata: bool,
}

static PRESETS: &[PresetConfig] = &[
    PresetConfig {
        profile: PresetProfile::WebOptimal,
        label: "Web Optimal",
        description: "Smallest file size for fast web delivery with perceptual visual parity",
        image_quality: 82,
        avif_cq: 28,
        video_crf: 26,
        audio_bitrate_kbps: 128,
        pdf_dpi: 150,
        strip_metadata: true,
    },
    PresetConfig {
        profile: PresetProfile::Balanced,
        label: "Balanced Standard",
        description: "Default general-purpose quality and compression ratio",
        image_quality: 88,
        avif_cq: 22,
        video_crf: 22,
        audio_bitrate_kbps: 192,
        pdf_dpi: 200,
        strip_metadata: false,
    },
    PresetConfig {
        profile: PresetProfile::SocialFast,
        label: "Social & Messaging",
        description: "Fast encoding tuned for chat apps and social media uploads",
        image_quality: 80,
        avif_cq: 30,
        video_crf: 24,
        audio_bitrate_kbps: 160,
        pdf_dpi: 144,
        strip_metadata: true,
    },
    PresetConfig {
        profile: PresetProfile::Print300Dpi,
        label: "Print Ready (300 DPI)",
        description: "High-resolution output preserving color profiles and sharp vector text",
        image_quality: 96,
        avif_cq: 14,
        video_crf: 18,
        audio_bitrate_kbps: 320,
        pdf_dpi: 300,
        strip_metadata: false,
    },
    PresetConfig {
        profile: PresetProfile::LosslessArchive,
        label: "Lossless Archive",
        description: "Bit-exact or mathematically lossless preservation for long-term storage",
        image_quality: 100,
        avif_cq: 0,
        video_crf: 0,
        audio_bitrate_kbps: 0,
        pdf_dpi: 600,
        strip_metadata: false,
    },
];

pub fn all_presets() -> &'static [PresetConfig] {
    PRESETS
}

pub fn get_preset(profile: PresetProfile) -> &'static PresetConfig {
    PRESETS
        .iter()
        .find(|p| p.profile == profile)
        .unwrap_or(&PRESETS[1])
}
