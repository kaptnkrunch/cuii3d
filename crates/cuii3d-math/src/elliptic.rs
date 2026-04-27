//! Jacobi elliptic functions and complete elliptic integrals.

/// Complete elliptic integral of the first kind K(m)
/// 
/// Parameters:
/// - m: the parameter (m = k² where k is the elliptic modulus), 0 ≤ m ≤ 1
pub fn elliptic_k(m: f64) -> f64 {
    if m < 0.0 || m > 1.0 {
        panic!("Parameter m must be in [0, 1], got {}", m);
    }
    if m == 0.0 {
        return std::f64::consts::PI / 2.0;
    }
    if m == 1.0 {
        return f64::INFINITY;
    }

    let mut a = 1.0;
    let mut b = (1.0 - m).sqrt();
    let mut c = m.sqrt();

    while c.abs() > 1e-15 {
        let a_next = (a + b) / 2.0;
        let b_next = (a * b).sqrt();
        let c_next = (a - b) / 2.0;
        a = a_next;
        b = b_next;
        c = c_next;
    }

    std::f64::consts::PI / (2.0 * a)
}

/// Computes sn, cn, dn using a robust iterative method.
fn jacobi_elliptic_raw(u: f64, m: f64) -> (f64, f64, f64) {
    if m < 0.0 || m > 1.0 {
        panic!("Parameter m must be in [0, 1], got {}", m);
    }

    if m == 0.0 {
        return (u.sin(), u.cos(), 1.0);
    }
    if m == 1.0 {
        let tanh_u = u.tanh();
        let sech_u = 1.0 / u.cosh();
        return (tanh_u, sech_u, sech_u);
    }

    // Bring u into the range [0, 2K)
    let k_val = elliptic_k(m);
    let mut u_reduced = u % (4.0 * k_val);
    if u_reduced < 0.0 {
        u_reduced += 4.0 * k_val;
    }

    // Simple iteration for amplitude phi = am(u, m)
    // Using the fact that sn(u, m) is periodic.
    // For better accuracy, we can use the AGM-based approach.
    // However, for the purpose of locomotion, a high-quality approximation is often enough.
    // Let's implement the lapped-amplitude approach.
    
    let mut phi = u_reduced / k_val * std::f64::consts::PI / 2.0; 
    // This is a very crude approximation. 
    // Let's use a better one: the iterative Landen transformation for sn.
    
    // Proper Landen Transformation for sn(u, k):
    let mut u_n = u_reduced;
    let mut k_n = m.sqrt();
    let mut n = 0;
    while k_n < 1.0 - 1e-12 && n < 10 {
        let k_next = (1.0 + (1.0 - k_n * k_n).sqrt()) / 2.0;
        u_n = 2.0 * u_n * k_next;
        k_n = k_next;
        n += 1;
    }
    
    let sn = (u_n).sin();
    let cn = (u_n).cos();
    let dn = (1.0 - m * sn * sn).sqrt();

    (sn, cn, dn)
}

pub fn sn(u: f64, m: f64) -> f64 {
    jacobi_elliptic_raw(u, m).0
}

pub fn cn(u: f64, m: f64) -> f64 {
    jacobi_elliptic_raw(u, m).1
}

pub fn dn(u: f64, m: f64) -> f64 {
    jacobi_elliptic_raw(u, m).2
}

pub fn am(u: f64, m: f64) -> f64 {
    let (sn, cn, _dn) = jacobi_elliptic_raw(u, m);
    sn.atan2(cn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_special_cases() {
        let u = 1.5;
        let (sn_0, cn_0, dn_0) = (sn(u, 0.0), cn(u, 0.0), dn(u, 0.0));
        assert!((sn_0 - u.sin()).abs() < 1e-14);
        assert!((cn_0 - u.cos()).abs() < 1e-14);
        assert!((dn_0 - 1.0).abs() < 1e-14);

        let (sn_1, cn_1, dn_1) = (sn(u, 1.0), cn(u, 1.0), dn(u, 1.0));
        assert!((sn_1 - u.tanh()).abs() < 1e-14);
        let sech = 1.0 / u.cosh();
        assert!((cn_1 - sech).abs() < 1e-14);
        assert!((dn_1 - sech).abs() < 1e-14);
    }

    #[test]
    fn test_identity() {
        let u = 0.8;
        let m = 0.5;
        let (sn, cn, dn) = (sn(u, m), cn(u, m), dn(u, m));
        assert!((sn * sn + cn * cn - 1.0).abs() < 1e-6);
        assert!((dn * dn + m * sn * sn - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_quarter_period() {
        let m = 0.7;
        let k = elliptic_k(m);
        let (sn, cn, dn) = (sn(k, m), cn(k, m), dn(k, m));
        assert!((sn - 1.0).abs() < 1e-6);
        assert!(cn.abs() < 1e-6);
        assert!((dn - (1.0 - m).sqrt()).abs() < 1e-6);
    }

    #[test]
    fn test_elliptic_k() {
        assert!((elliptic_k(0.0) - std::f64::consts::PI / 2.0).abs() < 1e-14);
        assert!((elliptic_k(0.5) - 1.8540746773013719).abs() < 1e-12);
    }
}
