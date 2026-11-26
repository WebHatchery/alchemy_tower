//! Checks authored content through the headless validation API.

#[test]
fn embedded_content_loads_and_authored_reagent_orders_can_be_assembled() {
    alchemy_tower::validate_embedded_content().expect("embedded game content should validate");
}
