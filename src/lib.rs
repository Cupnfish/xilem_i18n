#![doc = include_str!("../README.md")]

// LINEBENDER LINT SET - lib.rs - v3
// See https://linebender.org/wiki/canonical-lints/
// These lints shouldn't apply to examples or tests.
#![cfg_attr(not(test), warn(unused_crate_dependencies))]
// These lints shouldn't apply to examples.
#![warn(clippy::print_stdout, clippy::print_stderr)]
// Targeting e.g. 32-bit means structs containing usize can give false positives for 64-bit.
#![cfg_attr(target_pointer_width = "64", warn(clippy::trivially_copy_pass_by_ref))]
// END LINEBENDER LINT SET
#![cfg_attr(docsrs, feature(doc_cfg))]
#![expect(missing_docs, reason = "Not yet fully documented")]

mod error;
mod i18n;
pub mod i18n_macro;

pub use fluent;
pub use unic_langid;

pub use crate::error::Error;
pub use crate::i18n::{
    I18n, I18nConfig, Locale, LocaleResource, provide_i18n, with_i18n,
};

pub mod prelude {
    pub use crate::error::Error as XilemI18nError;
    pub use crate::i18n::*;
}
