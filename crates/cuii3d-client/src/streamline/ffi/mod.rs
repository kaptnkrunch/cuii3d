#![allow(non_camel_case_types)]

#[macro_export]
macro_rules! load_func {
    ($get_fn:expr, $feature:expr, $name:expr) => {
        $get_fn($feature, $name).map(|f| unsafe { std::mem::transmute(f) })
    };
}

pub mod dlss;
pub mod nis;
pub mod reflex;
pub mod streamline;

pub use dlss::*;
pub use nis::*;
pub use reflex::*;
pub use streamline::*;
