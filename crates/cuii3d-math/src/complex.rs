use std::ops::{Add, Sub, Mul, Div, Neg};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex {
    pub re: f32,
    pub im: f32,
}

impl Complex {
    #[inline]
    pub const fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }

    #[inline]
    pub fn conj(&self) -> Self {
        Self::new(self.re, -self.im)
    }

    #[inline]
    pub fn norm_sq(&self) -> f32 {
        self.re * self.re + self.im * self.im
    }

    #[inline]
    pub fn norm(&self) -> f32 {
        self.norm_sq().sqrt()
    }

    #[inline]
    pub fn arg(&self) -> f32 {
        self.im.atan2(self.re)
    }

    #[inline]
    pub fn from_polar(r: f32, theta: f32) -> Self {
        Self::new(r * theta.cos(), r * theta.sin())
    }

    #[inline]
    pub fn exp(&self) -> Self {
        let exp_re = self.re.exp();
        Self::new(
            exp_re * self.im.cos(),
            exp_re * self.im.sin(),
        )
    }

    #[inline]
    pub fn sin(&self) -> Self {
        // sin(a + bi) = sin(a)cosh(b) + i cos(a)sinh(b)
        Self::new(
            self.re.sin() * self.im.cosh(),
            self.re.cos() * self.im.sinh(),
        )
    }

    #[inline]
    pub fn cos(&self) -> Self {
        // cos(a + bi) = cos(a)cosh(b) - i sin(a)sinh(b)
        Self::new(
            self.re.cos() * self.im.cosh(),
            -self.re.sin() * self.im.sinh(),
        )
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl Neg for Complex {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

impl Div for Complex {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        let denom = rhs.norm_sq();
        Self::new(
            (self.re * rhs.re + self.im * rhs.im) / denom,
            (self.im * rhs.re - self.re * rhs.im) / denom,
        )
    }
}

impl Add<f32> for Complex {
    type Output = Self;
    fn add(self, rhs: f32) -> Self {
        Self::new(self.re + rhs, self.im)
    }
}

impl Sub<f32> for Complex {
    type Output = Self;
    fn sub(self, rhs: f32) -> Self {
        Self::new(self.re - rhs, self.im)
    }
}

impl Mul<f32> for Complex {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.re * rhs, self.im * rhs)
    }
}

impl Div<f32> for Complex {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Self::new(self.re / rhs, self.im / rhs)
    }
}

impl Add<Complex> for f32 {
    type Output = Complex;
    fn add(self, rhs: Complex) -> Complex {
        rhs + self
    }
}

impl Sub<Complex> for f32 {
    type Output = Complex;
    fn sub(self, rhs: Complex) -> Complex {
        Complex::new(self - rhs.re, -rhs.im)
    }
}

impl Mul<Complex> for f32 {
    type Output = Complex;
    fn mul(self, rhs: Complex) -> Complex {
        rhs * self
    }
}

impl Div<Complex> for f32 {
    type Output = Complex;
    fn div(self, rhs: Complex) -> Complex {
        let denom = rhs.norm_sq();
        Complex::new(
            (self * rhs.re) / denom,
            (-self * rhs.im) / denom,
        )
    }
}
