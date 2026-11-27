//! Checks the sound files used by the runtime audio catalog.

#[test]
fn required_audio_variation_files_exist() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    alchemy_tower::validate_audio_files(root).expect("all registered sounds should exist");
}
