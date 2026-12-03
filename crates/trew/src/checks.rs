//! The built-in check kinds: [`CommandCheck`] and [`ReviewCheck`].

mod command;
mod review;

pub use self::command::CommandCheck;
pub(crate) use self::command::{output_tail, timeout_of};
pub use self::review::ReviewCheck;
