//! Checks authored content through the headless validation API.

#[test]
fn every_embedded_content_file_still_parses() {
    alchemy_tower::validate_embedded_content().expect("embedded game content should validate");
}
