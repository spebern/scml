use scml::ScmlData;

fn fixture(name: &str) -> ScmlData {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    ScmlData::from_file(&path).unwrap()
}

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

// --- simple.scml tests ---

#[test]
fn simple_frame_at_start() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    let sprites = data.compute_frame(anim, 0.0);

    assert_eq!(sprites.len(), 2);
    // sprites are sorted by z_index; red has z=0, blue has z=1
    let red = &sprites[0];
    assert_eq!(red.file_index, 0);
    assert!(approx_eq(red.x, 0.0));
    assert!(approx_eq(red.y, 0.0));
    assert!(approx_eq(red.angle, 0.0));
    // key0 has explicit pivot override
    assert!(approx_eq(red.pivot_x, 0.25));
    assert!(approx_eq(red.pivot_y, 0.75));
}

#[test]
fn simple_frame_midpoint() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    // halfway between key0 (t=0) and key1 (t=250)
    let sprites = data.compute_frame(anim, 125.0);

    let red = &sprites[0];
    assert!(approx_eq(red.x, 50.0));
    assert!(approx_eq(red.y, 25.0));
    assert!(approx_eq(red.angle, 45.0));
    assert!(approx_eq(red.scale_x, 1.5));
    // key0 has Some(0.25), key1 has None — code returns Some(0.25) unchanged
    assert!(approx_eq(red.pivot_x, 0.25));
    assert!(approx_eq(red.pivot_y, 0.75));
}

#[test]
fn simple_frame_at_keyframe() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    let sprites = data.compute_frame(anim, 250.0);

    let red = &sprites[0];
    assert!(approx_eq(red.x, 100.0));
    assert!(approx_eq(red.y, 50.0));
    assert!(approx_eq(red.angle, 90.0));
    assert!(approx_eq(red.scale_x, 2.0));
    // key1 has no pivot override, but interpolation wraps around to key0 (looping).
    // key_a=key1(None), key_b=key0(Some(0.25)) → (None, Some(v)) => v = 0.25.
    // The resolved pivot comes from the wrapped-around key0 override, not the file default.
    assert!(approx_eq(red.pivot_x, 0.25));
    assert!(approx_eq(red.pivot_y, 0.75));
}

#[test]
fn simple_z_index_sorted() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    let sprites = data.compute_frame(anim, 0.0);

    let z_indices: Vec<i32> = sprites.iter().map(|s| s.z_index).collect();
    let mut sorted = z_indices.clone();
    sorted.sort();
    assert_eq!(z_indices, sorted, "sprites should be sorted by z_index");
}

#[test]
fn simple_blue_static() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    let sprites_t0 = data.compute_frame(anim, 0.0);
    let sprites_t125 = data.compute_frame(anim, 125.0);

    // blue is index 1 in sorted output (z_index=1)
    let blue_t0 = &sprites_t0[1];
    let blue_t125 = &sprites_t125[1];

    assert_eq!(blue_t0.file_index, 1);
    assert_eq!(blue_t125.file_index, 1);
    // spin=0 means snap — both keyframes have identical values, so t0 == t125
    assert!(approx_eq(blue_t0.x, blue_t125.x));
    assert!(approx_eq(blue_t0.y, blue_t125.y));
    assert!(approx_eq(blue_t0.angle, blue_t125.angle));
}

// --- alpha tests ---

#[test]
fn alpha_default_is_one() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    let sprites = data.compute_frame(anim, 0.0);
    // red square has no 'a' attribute → defaults to 1.0
    assert!(approx_eq(sprites[0].alpha, 1.0));
}

#[test]
fn alpha_parsed_from_attribute() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    let sprites = data.compute_frame(anim, 0.0);
    // blue square key0 has a="0.5"
    assert!(approx_eq(sprites[1].alpha, 0.5));
}

#[test]
fn alpha_interpolated() {
    let data = fixture("simple.scml");
    let anim = data.animation("Move").unwrap();
    // blue square: key0 a=0.5, key1 a=1.0. At t=125 (halfway): 0.75
    let sprites = data.compute_frame(anim, 125.0);
    assert!(approx_eq(sprites[1].alpha, 0.75));
}

// --- bones.scml tests ---

#[test]
fn bones_frame_at_start() {
    let data = fixture("bones.scml");
    let anim = data.animation("Wave").unwrap();
    let sprites = data.compute_frame(anim, 0.0);

    assert_eq!(sprites.len(), 2);
    // z_index=0 is body, z_index=1 is hand
    let body = sprites.iter().find(|s| s.z_index == 0).unwrap();
    let hand = sprites.iter().find(|s| s.z_index == 1).unwrap();

    // body attached to torso at (0,0,0°) — local (0,0) → world (0,0)
    assert!(approx_eq(body.x, 0.0));
    assert!(approx_eq(body.y, 0.0));

    // arm bone at local (40,0) from torso (0,0,0°) → world (40,0)
    // hand at local (0,0) from arm world → (40,0)
    assert!(approx_eq(hand.x, 40.0));
    assert!(approx_eq(hand.y, 0.0));
}

#[test]
fn bones_frame_midpoint() {
    let data = fixture("bones.scml");
    let anim = data.animation("Wave").unwrap();
    // at t=150, halfway between key0(t=0) and key1(t=300)
    // torso angle = 22.5°, arm rotated away from (40,0) by parent torso rotation
    let sprites = data.compute_frame(anim, 150.0);

    let hand = sprites.iter().find(|s| s.z_index == 1).unwrap();

    // hand should no longer be at (40,0) — bone rotation has moved it
    assert!(
        !approx_eq(hand.x, 40.0) || !approx_eq(hand.y, 0.0),
        "hand should have moved from (40,0) due to bone rotation: got ({}, {})",
        hand.x,
        hand.y
    );
}

// --- multi_anim.scml tests ---

#[test]
fn looping_wraps_around() {
    let data = fixture("multi_anim.scml");
    let anim = data.animation("Loop").unwrap();
    // "Loop" is 400ms; t=0 and t=400 should produce the same frame
    let sprites_t0 = data.compute_frame(anim, 0.0);
    let sprites_t400 = data.compute_frame(anim, 400.0);

    assert_eq!(sprites_t0.len(), sprites_t400.len());
    let s0 = &sprites_t0[0];
    let s400 = &sprites_t400[0];
    assert!(approx_eq(s0.x, s400.x));
    assert!(approx_eq(s0.y, s400.y));
    assert!(approx_eq(s0.angle, s400.angle));
}

#[test]
fn looping_mid_cycle() {
    let data = fixture("multi_anim.scml");
    let anim = data.animation("Loop").unwrap();
    // at t=100, halfway between key0(t=0,x=0) and key1(t=200,x=100)
    let sprites = data.compute_frame(anim, 100.0);

    assert!(approx_eq(sprites[0].x, 50.0));
}

#[test]
fn non_looping_clamps() {
    let data = fixture("multi_anim.scml");
    let anim = data.animation("Once").unwrap();
    // "Once" is 200ms non-looping; t=300 should clamp to t=199
    let sprites_t300 = data.compute_frame(anim, 300.0);
    let sprites_t199 = data.compute_frame(anim, 199.0);

    assert_eq!(sprites_t300.len(), sprites_t199.len());
    let s300 = &sprites_t300[0];
    let s199 = &sprites_t199[0];
    assert!(approx_eq(s300.x, s199.x));
    assert!(approx_eq(s300.y, s199.y));
}

// --- angle_lerp tests ---

#[test]
fn angle_lerp_ccw_wrap() {
    // spin=1 (CCW): 350→10 wraps, midpoint should be 360
    let result = scml::angle_lerp(350.0, 10.0, 0.5, 1);
    assert!(approx_eq(result, 360.0), "expected ~360, got {result}");
}

#[test]
fn angle_lerp_cw_wrap() {
    // spin=-1 (CW): 10→350 wraps, midpoint should be 0
    let result = scml::angle_lerp(10.0, 350.0, 0.5, -1);
    assert!(approx_eq(result, 0.0), "expected ~0, got {result}");
}

#[test]
fn angle_lerp_snap() {
    // spin=0 snaps to start value regardless of t
    let result = scml::angle_lerp(45.0, 270.0, 0.5, 0);
    assert!(approx_eq(result, 45.0), "expected 45, got {result}");
}
