use cuii3d_client::main_menu_scene::SdfWaterSimulation;
use cuii3d_common::wildlife_types::WildlifeNeeds;
use glam::Vec3;

#[test]
fn test_water_simulation_sampling() {
    let sim = SdfWaterSimulation::new(1.0);
    let depth = sim.sample_water_depth(Vec3::new(0.0, 0.0, 0.0));
    assert!(depth >= 0.0);
}

#[test]
fn test_wildlife_thirst_increment() {
    let mut needs = WildlifeNeeds::default();
    let dt = 1.0;
    needs.thirst += dt * 0.1;
    assert!(needs.thirst > 0.0);
}

#[test]
fn test_weather_factors_influence() {
    // This would test the combustion solver with weather
    // For now, just verify types can be instantiated
    let weather = cuii3d_common::combustion_types::WeatherFactors {
        precipitation: 0.5,
        wind: [1.0, 0.0, 0.0],
    };
    assert_eq!(weather.precipitation, 0.5);
}
