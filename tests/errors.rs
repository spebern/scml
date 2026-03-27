use scml::{ScmlData, ScmlError};
use std::str::FromStr;

#[test]
fn error_invalid_xml() {
    let result = ScmlData::from_str("<<<not xml>>>");
    assert!(result.is_err(), "expected parse error for invalid XML");
}

#[test]
fn error_missing_entity() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<spriter_data scml_version="1.0">
    <folder id="0">
        <file id="0" name="dot.png" width="8" height="8" pivot_x="0.5" pivot_y="0.5"/>
    </folder>
</spriter_data>"#;
    let result = ScmlData::from_str(xml);
    match result {
        Err(ScmlError::Parse(msg)) => {
            assert!(
                msg.contains("entity"),
                "expected error message to contain 'entity', got: {msg}"
            );
        }
        other => panic!("expected Parse error, got: {other:?}"),
    }
}

#[test]
fn error_empty_input() {
    let result = ScmlData::from_str("");
    assert!(result.is_err(), "expected error for empty input");
}

#[test]
fn error_io_nonexistent_file() {
    let result = ScmlData::from_file("/nonexistent/path/to/file.scml");
    match result {
        Err(ScmlError::Io(_)) => {}
        other => panic!("expected Io error, got: {other:?}"),
    }
}
