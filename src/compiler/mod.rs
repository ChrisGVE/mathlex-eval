#[cfg(feature = "serde")]
mod check;
mod compile;
pub(crate) mod fold;
pub mod ir;
pub(crate) mod validate;

pub use compile::compile;
