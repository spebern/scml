use scml::{ScmlData, TimelineType};

fn fixture(name: &str) -> ScmlData {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    ScmlData::from_file(&path).unwrap()
}

#[test]
fn parse_simple_files() {
    let data = fixture("simple.scml");
    assert_eq!(data.files.len(), 2);

    assert_eq!(data.files[0].name, "square_red.png");
    assert_eq!(data.files[0].width, 32);
    assert_eq!(data.files[0].height, 32);
    assert_eq!(data.files[0].pivot_x, 0.5);
    assert_eq!(data.files[0].pivot_y, 0.5);

    assert_eq!(data.files[1].name, "square_blue.png");
    assert_eq!(data.files[1].width, 16);
    assert_eq!(data.files[1].height, 16);
    assert_eq!(data.files[1].pivot_x, 0.0);
    assert_eq!(data.files[1].pivot_y, 1.0);
}

#[test]
fn parse_simple_no_bones() {
    let data = fixture("simple.scml");
    assert_eq!(data.bones.len(), 0);
}

#[test]
fn parse_simple_animation() {
    let data = fixture("simple.scml");
    assert_eq!(data.animations.len(), 1);

    let anim = &data.animations[0];
    assert_eq!(anim.name, "Move");
    assert_eq!(anim.length_ms, 500);
    assert_eq!(anim.interval_ms, 100);
    assert!(anim.looping);
    assert_eq!(anim.mainline_keys.len(), 2);
    assert_eq!(anim.timelines.len(), 2);
}

#[test]
fn parse_simple_keyframe_values() {
    let data = fixture("simple.scml");
    let anim = &data.animations[0];
    let timeline = &anim.timelines[0];

    assert_eq!(timeline.object_type, TimelineType::Sprite);

    let key = &timeline.keys[0];
    let obj = key.object.as_ref().unwrap();
    assert_eq!(obj.file_index, 0);
    assert_eq!(obj.x, 0.0);
    assert_eq!(obj.y, 0.0);
    assert_eq!(obj.angle, 0.0);
}

#[test]
fn parse_simple_pivot_override() {
    let data = fixture("simple.scml");
    let anim = &data.animations[0];
    // First timeline is square_red
    let timeline = &anim.timelines[0];

    let first_key = &timeline.keys[0];
    let first_obj = first_key.object.as_ref().unwrap();
    assert_eq!(first_obj.pivot_x, Some(0.25));
    assert_eq!(first_obj.pivot_y, Some(0.75));

    let second_key = &timeline.keys[1];
    let second_obj = second_key.object.as_ref().unwrap();
    assert_eq!(second_obj.pivot_x, None);
    assert_eq!(second_obj.pivot_y, None);
}

#[test]
fn parse_bones_has_bones() {
    let data = fixture("bones.scml");
    assert_eq!(data.bones.len(), 2);

    assert_eq!(data.bones[0].name, "torso");
    assert_eq!(data.bones[0].width, 40.0);

    assert_eq!(data.bones[1].name, "arm");
    assert_eq!(data.bones[1].width, 30.0);
}

#[test]
fn parse_bones_hierarchy() {
    let data = fixture("bones.scml");
    let anim = &data.animations[0];
    let mainline_key = &anim.mainline_keys[0];

    assert_eq!(mainline_key.bone_refs[0].parent, None);
    assert_eq!(mainline_key.bone_refs[1].parent, Some(0));
}

#[test]
fn parse_bones_timelines() {
    let data = fixture("bones.scml");
    let anim = &data.animations[0];

    let bone_timelines: Vec<_> = anim
        .timelines
        .iter()
        .filter(|t| t.object_type == TimelineType::Bone)
        .collect();
    let sprite_timelines: Vec<_> = anim
        .timelines
        .iter()
        .filter(|t| t.object_type == TimelineType::Sprite)
        .collect();

    assert_eq!(bone_timelines.len(), 2);
    assert_eq!(sprite_timelines.len(), 2);
}

#[test]
fn parse_multi_anim_names() {
    let data = fixture("multi_anim.scml");
    assert_eq!(data.animations.len(), 2);
    assert_eq!(data.animations[0].name, "Loop");
    assert_eq!(data.animations[1].name, "Once");
}

#[test]
fn parse_multi_anim_looping() {
    let data = fixture("multi_anim.scml");
    assert!(data.animations[0].looping);
    assert!(!data.animations[1].looping);
}

#[test]
fn parse_multi_anim_intervals() {
    let data = fixture("multi_anim.scml");
    assert_eq!(data.animations[0].interval_ms, 100);
    assert_eq!(data.animations[1].interval_ms, 50);
}

#[test]
fn animation_lookup_by_name() {
    let data = fixture("multi_anim.scml");
    assert!(data.animation("Loop").is_some());
    assert!(data.animation("DoesNotExist").is_none());
}

#[test]
fn parse_from_str() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/simple.scml");
    let xml = std::fs::read_to_string(path).unwrap();
    let data: ScmlData = xml.parse().unwrap();
    assert_eq!(data.files.len(), 2);
}

#[test]
fn parse_from_reader() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/simple.scml");
    let file = std::fs::File::open(path).unwrap();
    let data = ScmlData::from_reader(file).unwrap();
    assert_eq!(data.files.len(), 2);
}
