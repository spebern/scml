use crate::types::*;

pub fn angle_lerp(a: f32, b: f32, t: f32, spin: i8) -> f32 {
    if spin == 0 {
        return a;
    }
    let mut b = b;
    if spin > 0 {
        if b < a {
            b += 360.0;
        }
    } else if b > a {
        b -= 360.0;
    }
    a + (b - a) * t
}

fn interpolate_bone(a: &BoneKeyData, b: &BoneKeyData, t: f32, spin: i8) -> BoneKeyData {
    BoneKeyData {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        angle: angle_lerp(a.angle, b.angle, t, spin),
        scale_x: a.scale_x + (b.scale_x - a.scale_x) * t,
        scale_y: a.scale_y + (b.scale_y - a.scale_y) * t,
    }
}

fn interpolate_object(a: &ObjectKeyData, b: &ObjectKeyData, t: f32, spin: i8) -> ObjectKeyData {
    ObjectKeyData {
        file_index: a.file_index,
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        angle: angle_lerp(a.angle, b.angle, t, spin),
        scale_x: a.scale_x + (b.scale_x - a.scale_x) * t,
        scale_y: a.scale_y + (b.scale_y - a.scale_y) * t,
        pivot_x: match (a.pivot_x, b.pivot_x) {
            (Some(pa), Some(pb)) => Some(pa + (pb - pa) * t),
            (v @ Some(_), None) | (None, v @ Some(_)) => v,
            (None, None) => None,
        },
        pivot_y: match (a.pivot_y, b.pivot_y) {
            (Some(pa), Some(pb)) => Some(pa + (pb - pa) * t),
            (v @ Some(_), None) | (None, v @ Some(_)) => v,
            (None, None) => None,
        },
        alpha: a.alpha + (b.alpha - a.alpha) * t,
    }
}

struct WorldTransform {
    x: f32,
    y: f32,
    angle: f32,
    scale_x: f32,
    scale_y: f32,
}

impl WorldTransform {
    fn identity() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            angle: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
        }
    }

    fn from_bone(b: &BoneKeyData) -> Self {
        Self {
            x: b.x,
            y: b.y,
            angle: b.angle,
            scale_x: b.scale_x,
            scale_y: b.scale_y,
        }
    }

    fn compose(parent: &WorldTransform, local: &WorldTransform) -> WorldTransform {
        let angle_rad = parent.angle.to_radians();
        let (cos_a, sin_a) = (angle_rad.cos(), angle_rad.sin());
        WorldTransform {
            x: parent.x + (local.x * cos_a - local.y * sin_a) * parent.scale_x,
            y: parent.y + (local.x * sin_a + local.y * cos_a) * parent.scale_y,
            angle: parent.angle + local.angle,
            scale_x: parent.scale_x * local.scale_x,
            scale_y: parent.scale_y * local.scale_y,
        }
    }
}

fn interpolate_timeline_bone(
    timeline: &Timeline,
    key_id: u32,
    time_ms: f32,
    anim_length: u32,
    looping: bool,
) -> BoneKeyData {
    let key = &timeline.keys[key_id as usize];
    let bone_a = key
        .bone
        .as_ref()
        .expect("bone timeline key missing bone data");

    let next_key_idx = (key_id as usize + 1) % timeline.keys.len();
    if next_key_idx == key_id as usize || timeline.keys.len() == 1 {
        return bone_a.clone();
    }

    let next_key = &timeline.keys[next_key_idx];
    let bone_b = next_key
        .bone
        .as_ref()
        .expect("bone timeline key missing bone data");

    let start_time = key.time_ms as f32;
    let mut end_time = next_key.time_ms as f32;
    if end_time <= start_time {
        if looping {
            end_time += anim_length as f32;
        } else {
            return bone_a.clone();
        }
    }

    let duration = end_time - start_time;
    if duration <= 0.0 {
        return bone_a.clone();
    }

    let mut elapsed = time_ms - start_time;
    if elapsed < 0.0 && looping {
        elapsed += anim_length as f32;
    }

    let t = (elapsed / duration).clamp(0.0, 1.0);
    interpolate_bone(bone_a, bone_b, t, key.spin)
}

fn resolve_pivot(obj: &ObjectKeyData, files: &[ScmlFile]) -> (f32, f32) {
    let file = &files[obj.file_index];
    (
        obj.pivot_x.unwrap_or(file.pivot_x),
        obj.pivot_y.unwrap_or(file.pivot_y),
    )
}

fn interpolate_timeline_object(
    timeline: &Timeline,
    key_id: u32,
    time_ms: f32,
    anim_length: u32,
    looping: bool,
) -> ObjectKeyData {
    let key = &timeline.keys[key_id as usize];
    let obj_a = key
        .object
        .as_ref()
        .expect("object timeline key missing object data");

    let next_key_idx = (key_id as usize + 1) % timeline.keys.len();
    if next_key_idx == key_id as usize || timeline.keys.len() == 1 {
        return obj_a.clone();
    }

    let next_key = &timeline.keys[next_key_idx];
    let obj_b = next_key
        .object
        .as_ref()
        .expect("object timeline key missing object data");

    let start_time = key.time_ms as f32;
    let mut end_time = next_key.time_ms as f32;
    if end_time <= start_time {
        if looping {
            end_time += anim_length as f32;
        } else {
            return obj_a.clone();
        }
    }

    let duration = end_time - start_time;
    if duration <= 0.0 {
        return obj_a.clone();
    }

    let mut elapsed = time_ms - start_time;
    if elapsed < 0.0 && looping {
        elapsed += anim_length as f32;
    }

    let t = (elapsed / duration).clamp(0.0, 1.0);
    interpolate_object(obj_a, obj_b, t, key.spin)
}

pub(crate) fn compute_frame(
    data: &ScmlData,
    animation_index: usize,
    time_ms: f32,
) -> Vec<SpriteFrame> {
    let anim = &data.animations[animation_index];

    if anim.mainline_keys.is_empty() {
        return Vec::new();
    }

    let time_ms = if anim.looping && anim.length_ms > 0 {
        time_ms % anim.length_ms as f32
    } else {
        time_ms.clamp(0.0, (anim.length_ms as f32 - 1.0).max(0.0))
    };

    let mainline_key = anim
        .mainline_keys
        .iter()
        .rev()
        .find(|k| (k.time_ms as f32) <= time_ms)
        .unwrap_or(&anim.mainline_keys[0]);

    let mut bone_world_transforms: Vec<(u32, WorldTransform)> = Vec::new();
    for bone_ref in &mainline_key.bone_refs {
        let Some(timeline) = anim.timelines.iter().find(|t| t.id == bone_ref.timeline_id) else {
            continue;
        };
        let local_bone = interpolate_timeline_bone(
            timeline,
            bone_ref.key_id,
            time_ms,
            anim.length_ms,
            anim.looping,
        );
        let local_transform = WorldTransform::from_bone(&local_bone);
        let world_transform = match bone_ref.parent {
            Some(parent_id) => {
                let parent_wt = bone_world_transforms
                    .iter()
                    .find(|(id, _)| *id == parent_id)
                    .map(|(_, wt)| wt);
                WorldTransform::compose(
                    parent_wt.unwrap_or(&WorldTransform::identity()),
                    &local_transform,
                )
            }
            None => local_transform,
        };
        bone_world_transforms.push((bone_ref.id, world_transform));
    }

    let mut frames: Vec<SpriteFrame> = Vec::new();
    for obj_ref in &mainline_key.object_refs {
        let Some(timeline) = anim.timelines.iter().find(|t| t.id == obj_ref.timeline_id) else {
            continue;
        };
        let local_obj = interpolate_timeline_object(
            timeline,
            obj_ref.key_id,
            time_ms,
            anim.length_ms,
            anim.looping,
        );
        let (resolved_px, resolved_py) = resolve_pivot(&local_obj, &data.files);

        let (wx, wy, wa, wsx, wsy) = if let Some(parent_id) = obj_ref.parent {
            if let Some((_, parent)) = bone_world_transforms
                .iter()
                .find(|(id, _)| *id == parent_id)
            {
                let local_wt = WorldTransform {
                    x: local_obj.x,
                    y: local_obj.y,
                    angle: local_obj.angle,
                    scale_x: local_obj.scale_x,
                    scale_y: local_obj.scale_y,
                };
                let world = WorldTransform::compose(parent, &local_wt);
                (world.x, world.y, world.angle, world.scale_x, world.scale_y)
            } else {
                (
                    local_obj.x,
                    local_obj.y,
                    local_obj.angle,
                    local_obj.scale_x,
                    local_obj.scale_y,
                )
            }
        } else {
            (
                local_obj.x,
                local_obj.y,
                local_obj.angle,
                local_obj.scale_x,
                local_obj.scale_y,
            )
        };

        frames.push(SpriteFrame {
            file_index: local_obj.file_index,
            x: wx,
            y: wy,
            angle: wa,
            scale_x: wsx,
            scale_y: wsy,
            pivot_x: resolved_px,
            pivot_y: resolved_py,
            alpha: local_obj.alpha,
            z_index: obj_ref.z_index,
        });
    }

    frames.sort_by_key(|f| f.z_index);
    frames
}
