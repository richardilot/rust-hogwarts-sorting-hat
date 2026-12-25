//! The sorting itself: pure, testable, and free of any web dependency (NFR-Q3).

pub mod age;
pub mod code;
pub mod content;
pub mod data;
pub mod explain;
pub mod mode;
pub mod model;
pub mod scoring;
pub mod stats;
#[doc(hidden)]
pub mod testdata;

pub use data::{DataError, Domain};
