use cuii3d_math::basic as basic_mod;
use cuii3d_math::geometry::vec as vec_mod;
use glam::Vec3;

#[test]
fn test_keep_basic_functions() {
    // sum_f32
    assert_eq!(basic_mod::sum_f32(vec![1.0, 2.0, 3.0].into_iter()), 6.0);
    // normalize
    assert_eq!(basic_mod::normalize(5.0, 10.0), 0.5);
    assert_eq!(basic_mod::normalize(5.0, 0.0), 5.0);
    // weighted_sum
    assert_eq!(basic_mod::weighted_sum(&[0.5, 0.5], &[10.0, 20.0]), 15.0);
    // normalize_to_range
    assert_eq!(basic_mod::normalize_to_range(0.5, 100.0), 49.5);
    // div_ceil_u32
    assert_eq!(basic_mod::div_ceil_u32(10, 3), 4);
    assert_eq!(basic_mod::div_ceil_u32(9, 3), 3);
    // index_3d
    assert_eq!(basic_mod::index_3d(1, 1, 1, 10, 10), 111);
    // mip_level_count
    assert_eq!(basic_mod::mip_level_count(1024, 1024, 0), 11);
    assert_eq!(basic_mod::mip_level_count(1024, 1024, 5), 5);
    // calculate_rgba_block_idx
    assert_eq!(basic_mod::calculate_rgba_block_idx(1, 1, 10), 44);
}

#[test]
fn test_keep_vec_functions() {
    let p1 = Vec3::new(0.0, 0.0, 0.0);
    let p2 = Vec3::new(1.0, 0.0, 0.0);
    // is_near
    assert!(vec_mod::is_near(p1, p2, 2.0));
    assert!(!vec_mod::is_near(p1, p2, 0.5));
    // flee
    assert_eq!(vec_mod::flee(p1, p2), Vec3::new(-1.0, 0.0, 0.0));
    // integrate_pos
    assert_eq!(vec_mod::integrate_pos(p1, Vec3::new(1.0, 0.0, 0.0), 1.0), p2);
}

#[test]
fn test_time_utilities() {
    use cuii3d_math::time::{duration_to_secs, secs_to_duration};
    use std::time::Duration;

    let dur = Duration::from_millis(500);
    assert_eq!(duration_to_secs(dur), 0.5);

    let secs = 1.5;
    assert_eq!(secs_to_duration(secs), Duration::from_secs_f32(1.5));
}

#[test]
fn test_complex_numbers() {
    use cuii3d_math::Complex;

    let c1 = Complex::new(3.0, 4.0);
    let c2 = Complex::new(1.0, -2.0);

    // Addition
    assert_eq!(c1 + c2, Complex::new(4.0, 2.0));
    assert_eq!(c1 + 1.0, Complex::new(4.0, 4.0));
    assert_eq!(1.0 + c1, Complex::new(4.0, 4.0));

    // Subtraction
    assert_eq!(c1 - c2, Complex::new(2.0, 6.0));
    assert_eq!(c1 - 1.0, Complex::new(2.0, 4.0));
    assert_eq!(1.0 - c1, Complex::new(-2.0, -4.0));

    // Multiplication
    // (3+4i)(1-2i) = 3 - 6i + 4i - 8i^2 = 3 - 2i + 8 = 11 - 2i
    assert_eq!(c1 * c2, Complex::new(11.0, -2.0));
    assert_eq!(c1 * 2.0, Complex::new(6.0, 8.0));
    assert_eq!(2.0 * c1, Complex::new(6.0, 8.0));

    // Division
    // (3+4i)/(1-2i) = ((3+4i)(1+2i)) / (1^2 + (-2)^2)
    // = (3 + 6i + 4i + 8i^2) / 5 = (3 + 10i - 8) / 5 = (-5 + 10i) / 5 = -1 + 2i
    assert_eq!(c1 / c2, Complex::new(-1.0, 2.0));
    assert_eq!(c1 / 2.0, Complex::new(1.5, 2.0));
    assert_eq!(2.0 / c1, Complex::new(2.0 * 3.0 / 25.0, 2.0 * -4.0 / 25.0));

    // Norms
    assert_eq!(c1.norm_sq(), 25.0);
    assert_eq!(c1.norm(), 5.0);

    // Polar
    let cp = Complex::from_polar(5.0, 0.927295); // approx 3+4i
    assert!((cp.re - 3.0).abs() < 1e-4);
    assert!((cp.im - 4.0).abs() < 1e-4);

    // Euler/Exp
    let c_exp = Complex::new(0.0, std::f32::consts::PI / 2.0).exp();
    assert!((c_exp.re).abs() < 1e-6);
    assert!((c_exp.im - 1.0).abs() < 1e-6);
}
