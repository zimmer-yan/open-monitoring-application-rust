pub mod dnslookup;
#[allow(clippy::module_inception)]
pub mod engine;
pub mod statuscode;

pub use engine::eval_rule;
