//! Domain types shared by every adapter.
//!
//! No I/O lives here. This crate defines the error categories, result cells,
//! and column metadata used by both delivery shells.

pub mod error;
pub mod value;

pub use error::{DomainError, ErrorCode};
pub use value::{Cell, ColumnMeta};
