use std::collections::HashMap;
use std::io::{BufReader, Read};

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::types::*;

fn attr_str(e: &BytesStart<'_>, name: &[u8]) -> Option<String> {
    e.try_get_attribute(name)
        .ok()?
        .map(|a| a.unescape_value().map(|s| s.into_owned()).unwrap_or_default())
}

fn attr_u32(e: &BytesStart<'_>, name: &[u8]) -> Result<u32, ScmlError> {
    let val = attr_str(e, name).ok_or_else(|| {
        ScmlError::Parse(format!(
            "missing attribute '{}'",
            String::from_utf8_lossy(name)
        ))
    })?;
    val.parse().map_err(|err| {
        ScmlError::Parse(format!(
            "invalid u32 for '{}': {err}",
            String::from_utf8_lossy(name)
        ))
    })
}

fn attr_u32_or(e: &BytesStart<'_>, name: &[u8], default: u32) -> u32 {
    attr_str(e, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn attr_f32_or(e: &BytesStart<'_>, name: &[u8], default: f32) -> f32 {
    attr_str(e, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn attr_i8_or(e: &BytesStart<'_>, name: &[u8], default: i8) -> i8 {
    attr_str(e, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn attr_i32_or(e: &BytesStart<'_>, name: &[u8], default: i32) -> i32 {
    attr_str(e, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn attr_opt_f32(e: &BytesStart<'_>, name: &[u8]) -> Option<f32> {
    attr_str(e, name).and_then(|s| s.parse().ok())
}

fn parse_file(e: &BytesStart<'_>) -> ScmlFile {
    ScmlFile {
        name: attr_str(e, b"name").unwrap_or_default(),
        width: attr_u32_or(e, b"width", 0),
        height: attr_u32_or(e, b"height", 0),
        pivot_x: attr_f32_or(e, b"pivot_x", 0.0),
        pivot_y: attr_f32_or(e, b"pivot_y", 1.0),
    }
}

fn parse_bone_ref(e: &BytesStart<'_>) -> BoneRef {
    BoneRef {
        id: attr_u32_or(e, b"id", 0),
        parent: attr_str(e, b"parent").and_then(|s| s.parse().ok()),
        timeline_id: attr_u32_or(e, b"timeline", 0),
        key_id: attr_u32_or(e, b"key", 0),
    }
}

fn parse_object_ref(e: &BytesStart<'_>) -> ObjectRef {
    ObjectRef {
        id: attr_u32_or(e, b"id", 0),
        parent: attr_str(e, b"parent").and_then(|s| s.parse().ok()),
        timeline_id: attr_u32_or(e, b"timeline", 0),
        key_id: attr_u32_or(e, b"key", 0),
        z_index: attr_i32_or(e, b"z_index", 0),
    }
}

fn parse_bone_key_data(e: &BytesStart<'_>) -> BoneKeyData {
    BoneKeyData {
        x: attr_f32_or(e, b"x", 0.0),
        y: attr_f32_or(e, b"y", 0.0),
        angle: attr_f32_or(e, b"angle", 0.0),
        scale_x: attr_f32_or(e, b"scale_x", 1.0),
        scale_y: attr_f32_or(e, b"scale_y", 1.0),
    }
}

fn parse_object_key_data(
    e: &BytesStart<'_>,
    file_index_map: &HashMap<(u32, u32), usize>,
) -> Result<ObjectKeyData, ScmlError> {
    let folder = attr_u32_or(e, b"folder", 0);
    let file = attr_u32_or(e, b"file", 0);
    let file_index = file_index_map
        .get(&(folder, file))
        .copied()
        .ok_or_else(|| {
            ScmlError::Parse(format!(
                "unknown folder/file pair ({folder}, {file}) in <object>"
            ))
        })?;

    Ok(ObjectKeyData {
        file_index,
        x: attr_f32_or(e, b"x", 0.0),
        y: attr_f32_or(e, b"y", 0.0),
        angle: attr_f32_or(e, b"angle", 0.0),
        scale_x: attr_f32_or(e, b"scale_x", 1.0),
        scale_y: attr_f32_or(e, b"scale_y", 1.0),
        pivot_x: attr_opt_f32(e, b"pivot_x"),
        pivot_y: attr_opt_f32(e, b"pivot_y"),
        alpha: attr_f32_or(e, b"a", 1.0),
    })
}

pub(crate) fn parse_reader(reader: impl Read) -> Result<ScmlData, ScmlError> {
    let mut xml = Reader::from_reader(BufReader::new(reader));
    xml.config_mut().trim_text(true);

    let mut buf = Vec::new();

    let mut files: Vec<ScmlFile> = Vec::new();
    let mut file_index_map: HashMap<(u32, u32), usize> = HashMap::new();
    let mut bones: Vec<ScmlBone> = Vec::new();
    let mut animations: Vec<ScmlAnimation> = Vec::new();

    let mut current_folder_id: u32 = 0;
    let mut in_entity = false;
    let mut entity_found = false;

    let mut current_animation: Option<ScmlAnimation> = None;
    let mut in_mainline = false;
    let mut current_mainline_key: Option<MainlineKey> = None;
    let mut current_timeline: Option<Timeline> = None;
    let mut current_timeline_key: Option<TimelineKey> = None;

    loop {
        let event = xml.read_event_into(&mut buf)?;
        match event {
            Event::Eof => break,

            Event::Start(ref e) => {
                let tag = e.name();
                match tag.as_ref() {
                    b"folder" => {
                        current_folder_id = attr_u32(e, b"id")?;
                    }
                    b"file" => {
                        let file_id = attr_u32(e, b"id")?;
                        let idx = files.len();
                        file_index_map.insert((current_folder_id, file_id), idx);
                        files.push(parse_file(e));
                    }
                    b"entity" if !entity_found => {
                        in_entity = true;
                        entity_found = true;
                    }
                    b"obj_info" if in_entity => {
                        if attr_str(e, b"type").as_deref() == Some("bone") {
                            bones.push(ScmlBone {
                                name: attr_str(e, b"name").unwrap_or_default(),
                                width: attr_f32_or(e, b"w", 0.0),
                                height: attr_f32_or(e, b"h", 10.0),
                            });
                        }
                    }
                    b"animation" if in_entity => {
                        let looping =
                            attr_str(e, b"looping").as_deref() != Some("false");
                        current_animation = Some(ScmlAnimation {
                            name: attr_str(e, b"name").unwrap_or_default(),
                            length_ms: attr_u32_or(e, b"length", 0),
                            interval_ms: attr_u32_or(e, b"interval", 33),
                            looping,
                            mainline_keys: Vec::new(),
                            timelines: Vec::new(),
                        });
                    }
                    b"mainline" if current_animation.is_some() => {
                        in_mainline = true;
                    }
                    b"key" if current_timeline.is_some() => {
                        current_timeline_key = Some(TimelineKey {
                            id: attr_u32_or(e, b"id", 0),
                            time_ms: attr_u32_or(e, b"time", 0),
                            spin: attr_i8_or(e, b"spin", 1),
                            bone: None,
                            object: None,
                        });
                    }
                    b"key" if in_mainline => {
                        current_mainline_key = Some(MainlineKey {
                            time_ms: attr_u32_or(e, b"time", 0),
                            bone_refs: Vec::new(),
                            object_refs: Vec::new(),
                        });
                    }
                    b"bone" if current_timeline_key.is_some() => {
                        if let Some(ref mut tk) = current_timeline_key {
                            tk.bone = Some(parse_bone_key_data(e));
                        }
                    }
                    b"object" if current_timeline_key.is_some() => {
                        if let Some(ref mut tk) = current_timeline_key {
                            tk.object =
                                Some(parse_object_key_data(e, &file_index_map)?);
                        }
                    }
                    b"timeline" if current_animation.is_some() => {
                        let object_type =
                            if attr_str(e, b"object_type").as_deref() == Some("bone") {
                                TimelineType::Bone
                            } else {
                                TimelineType::Sprite
                            };
                        current_timeline = Some(Timeline {
                            id: attr_u32_or(e, b"id", 0),
                            name: attr_str(e, b"name").unwrap_or_default(),
                            object_type,
                            keys: Vec::new(),
                        });
                    }
                    _ => {}
                }
            }

            Event::Empty(ref e) => {
                let tag = e.name();
                match tag.as_ref() {
                    b"file" => {
                        let file_id = attr_u32(e, b"id")?;
                        let idx = files.len();
                        file_index_map.insert((current_folder_id, file_id), idx);
                        files.push(parse_file(e));
                    }
                    b"obj_info" if in_entity => {
                        if attr_str(e, b"type").as_deref() == Some("bone") {
                            bones.push(ScmlBone {
                                name: attr_str(e, b"name").unwrap_or_default(),
                                width: attr_f32_or(e, b"w", 0.0),
                                height: attr_f32_or(e, b"h", 10.0),
                            });
                        }
                    }
                    b"bone_ref" if current_mainline_key.is_some() => {
                        if let Some(ref mut mk) = current_mainline_key {
                            mk.bone_refs.push(parse_bone_ref(e));
                        }
                    }
                    b"object_ref" if current_mainline_key.is_some() => {
                        if let Some(ref mut mk) = current_mainline_key {
                            mk.object_refs.push(parse_object_ref(e));
                        }
                    }
                    b"bone" if current_timeline_key.is_some() => {
                        if let Some(ref mut tk) = current_timeline_key {
                            tk.bone = Some(parse_bone_key_data(e));
                        }
                    }
                    b"object" if current_timeline_key.is_some() => {
                        if let Some(ref mut tk) = current_timeline_key {
                            tk.object =
                                Some(parse_object_key_data(e, &file_index_map)?);
                        }
                    }
                    _ => {}
                }
            }

            Event::End(ref e) => {
                let tag = e.name();
                match tag.as_ref() {
                    b"entity" => {
                        in_entity = false;
                    }
                    b"mainline" => {
                        in_mainline = false;
                    }
                    b"key" => {
                        if let Some(ref mut tl) = current_timeline
                            && let Some(key) = current_timeline_key.take()
                        {
                            tl.keys.push(key);
                        } else if in_mainline
                            && let Some(ref mut anim) = current_animation
                            && let Some(key) = current_mainline_key.take()
                        {
                            anim.mainline_keys.push(key);
                        }
                    }
                    b"timeline" => {
                        if let Some(ref mut anim) = current_animation
                            && let Some(tl) = current_timeline.take()
                        {
                            anim.timelines.push(tl);
                        }
                    }
                    b"animation" => {
                        if let Some(anim) = current_animation.take() {
                            animations.push(anim);
                        }
                    }
                    _ => {}
                }
            }

            _ => {}
        }

        buf.clear();
    }

    if !entity_found {
        return Err(ScmlError::Parse("no <entity> found".to_string()));
    }

    Ok(ScmlData {
        files,
        bones,
        animations,
    })
}
