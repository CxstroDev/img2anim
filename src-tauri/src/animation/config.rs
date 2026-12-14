use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Gif,
    Mp4,
    Webm,
}

impl ExportFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Gif => "gif",
            Self::Mp4 => "mp4",
            Self::Webm => "webm",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnimationStyle {
    Reveal,
    Whiteboard,
    Sweep,
    Radial,
    SketchAndFill,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnimationConfig {
    pub input_path: String,
    pub format: ExportFormat,
    #[serde(default = "default_style")]
    pub style: AnimationStyle,
    #[serde(default)] // Añadido para el color
    pub use_color: bool, 

    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default = "default_duration")]
    pub duration_seconds: f32,
    #[serde(default = "default_threshold")]
    pub threshold: u8,
    #[serde(default)]
    pub invert: bool,
    #[serde(default = "default_max_size")]
    pub max_size: u32,
    #[serde(default = "default_hold")]
    pub hold_final_seconds: f32,
    #[serde(default = "default_seed")]
    pub seed: u32,
}

fn default_style() -> AnimationStyle { AnimationStyle::Reveal }
fn default_fps() -> u32 { 20 }
fn default_duration() -> f32 { 4.0 }
fn default_threshold() -> u8 { 128 }
fn default_max_size() -> u32 { 1280 }
fn default_hold() -> f32 { 1.5 }
fn default_seed() -> u32 { 42 }