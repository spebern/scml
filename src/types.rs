use std::fmt;

#[non_exhaustive]
#[derive(Debug)]
pub enum ScmlError {
    Io(std::io::Error),
    Xml(quick_xml::Error),
    Parse(String),
}

impl fmt::Display for ScmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "IO error: {e}"),
            Self::Xml(e) => write!(f, "XML error: {e}"),
            Self::Parse(msg) => write!(f, "Parse error: {msg}"),
        }
    }
}

impl std::error::Error for ScmlError {}
impl From<std::io::Error> for ScmlError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<quick_xml::Error> for ScmlError {
    fn from(e: quick_xml::Error) -> Self {
        Self::Xml(e)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScmlData {
    pub files: Vec<ScmlFile>,
    pub bones: Vec<ScmlBone>,
    pub animations: Vec<ScmlAnimation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScmlFile {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub pivot_x: f32,
    pub pivot_y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScmlBone {
    pub name: String,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScmlAnimation {
    pub name: String,
    pub length_ms: u32,
    pub interval_ms: u32,
    pub looping: bool,
    pub mainline_keys: Vec<MainlineKey>,
    pub timelines: Vec<Timeline>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationRef(pub(crate) usize);

#[derive(Debug, Clone, PartialEq)]
pub struct MainlineKey {
    pub time_ms: u32,
    pub bone_refs: Vec<BoneRef>,
    pub object_refs: Vec<ObjectRef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoneRef {
    pub id: u32,
    pub parent: Option<u32>,
    pub timeline_id: u32,
    pub key_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectRef {
    pub id: u32,
    pub parent: Option<u32>,
    pub timeline_id: u32,
    pub key_id: u32,
    pub z_index: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Timeline {
    pub id: u32,
    pub name: String,
    pub object_type: TimelineType,
    pub keys: Vec<TimelineKey>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelineType {
    Sprite,
    Bone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimelineKey {
    pub id: u32,
    pub time_ms: u32,
    pub spin: i8,
    pub bone: Option<BoneKeyData>,
    pub object: Option<ObjectKeyData>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoneKeyData {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectKeyData {
    pub file_index: usize,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub pivot_x: Option<f32>,
    pub pivot_y: Option<f32>,
    pub alpha: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpriteFrame {
    pub file_index: usize,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub alpha: f32,
    pub z_index: i32,
}
