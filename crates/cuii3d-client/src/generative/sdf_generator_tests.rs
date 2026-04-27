use super::sdf_generator::{FactionProfile, SdfGenerator};

#[test]
fn test_generate_melee_produces_scene() {
    let mut generator = SdfGenerator::new(42);
    let faction = FactionProfile::stormguard();
    let scene = generator.generate_melee(faction);

    assert!(
        !scene.primitives().next().is_none(),
        "The generated melee scene should not be empty"
    );
}
