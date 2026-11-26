#[test]
fn registered_textures_exist_and_sprite_geometry_matches_the_atlas() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    alchemy_tower::validate_texture_files(root).expect("runtime texture manifest should validate");
}
