# scml

[![CI](https://github.com/spebern/scml/actions/workflows/ci.yml/badge.svg)](https://github.com/spebern/scml/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/spebern/scml/branch/main/graph/badge.svg)](https://codecov.io/gh/spebern/scml)
[![Crates.io](https://img.shields.io/crates/v/scml.svg)](https://crates.io/crates/scml)
[![docs.rs](https://docs.rs/scml/badge.svg)](https://docs.rs/scml)

Parse and evaluate [Spriter](https://brashmonkey.com/) SCML skeletal animations in Rust.

The only Rust crate for the SCML format. Parses SCML XML files and evaluates animations at arbitrary timestamps, returning computed sprite transforms with bone hierarchy composition.

## Features

- Parse SCML (Spriter Character Markup Language) XML files
- Evaluate skeletal animations at any timestamp
- Bone hierarchy composition (parent-child transforms)
- Angle interpolation with spin direction (counter-clockwise, clockwise, snap)
- Pivot point resolution from file defaults or per-keyframe overrides
- Looping and non-looping animation support

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
scml = "0.1"
```

### Parsing a file

```rust
use scml::ScmlData;

let data = ScmlData::from_file("character.scml")?;

println!("{} files, {} animations", data.files.len(), data.animations().len());
for anim in data.animations() {
    println!("  {} ({}ms)", anim.name, anim.length_ms);
}
```

### Evaluating an animation

```rust
use scml::ScmlData;

let data = ScmlData::from_file("character.scml")?;
let idle = data.animation("Idle").expect("animation not found");

// Get sprite transforms at 150ms into the animation
let sprites = data.compute_frame(idle, 150.0);

for sprite in &sprites {
    let file = &data.files[sprite.file_index];
    println!(
        "{}: pos=({:.1}, {:.1}) angle={:.1}° scale=({:.2}, {:.2})",
        file.name, sprite.x, sprite.y, sprite.angle, sprite.scale_x, sprite.scale_y,
    );
}
```

### Parsing from a reader or string

```rust
use scml::ScmlData;

// From any reader
let file = std::fs::File::open("character.scml")?;
let data = ScmlData::from_reader(file)?;

// From a string (implements FromStr)
let xml = std::fs::read_to_string("character.scml")?;
let data: ScmlData = xml.parse()?;
```

## What is SCML?

SCML (Spriter Character Markup Language) is an XML-based format used by [Spriter Pro](https://brashmonkey.com/) for 2D skeletal animations. An SCML file describes:

- **Sprite files** — image parts with dimensions and pivot points
- **Bones** — a skeletal hierarchy for deforming sprites
- **Animations** — sequences of keyframes that transform bones and sprites over time

This crate handles parsing and animation evaluation. It does **not** load or render images — it returns world-space transforms (`SpriteFrame`) that you composite with your own rendering engine.

## Limitations

- Parses only the first `<entity>` in multi-entity files
- Targets SCML version 1.0 (Spriter Pro). Does not support Spriter 2's `.scon` format.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
