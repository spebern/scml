mod animation;
mod parser;

pub mod types;
pub use types::*;
pub use animation::angle_lerp;

use std::io::Read;
use std::path::Path;
use std::str::FromStr;

impl ScmlData {
    pub fn from_reader(reader: impl Read) -> Result<Self, ScmlError> {
        parser::parse_reader(reader)
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, ScmlError> {
        let file = std::fs::File::open(path)?;
        Self::from_reader(std::io::BufReader::new(file))
    }

    pub fn animation(&self, name: &str) -> Option<AnimationRef> {
        self.animations
            .iter()
            .position(|a| a.name == name)
            .map(AnimationRef)
    }

    pub fn animations(&self) -> &[ScmlAnimation] {
        &self.animations
    }

    pub fn compute_frame(&self, animation: AnimationRef, time_ms: f32) -> Vec<SpriteFrame> {
        animation::compute_frame(self, animation.0, time_ms)
    }
}

impl FromStr for ScmlData {
    type Err = ScmlError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_reader(s.as_bytes())
    }
}
