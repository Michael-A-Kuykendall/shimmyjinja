//! Typed rendering API and compatibility exports for existing callers.
#[path = "lib.rs"]
mod compat;
pub use compat::*;
pub(crate) use compat::{ast, eval, lexer, parser};


#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StrictError {
    Parse(String),
    Render(String),
}

impl std::fmt::Display for StrictError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "parse error: {message}"),
            Self::Render(message) => write!(f, "render error: {message}"),
        }
    }
}

impl std::error::Error for StrictError {}

/// Reject unsupported template constructs without substituting a fallback.
pub fn render_strict(
    template: &str,
    messages: &[ChatMessage],
    ctx: &RenderContext,
) -> Result<String, StrictError> {
    render_strict_at(template, messages, ctx, std::time::SystemTime::now())
}
/// Render with an explicit UTC clock for reproducible prompt generation.
pub fn render_strict_at(
    template: &str,
    messages: &[ChatMessage],
    ctx: &RenderContext,
    time: std::time::SystemTime,
) -> Result<String, StrictError> {
    use std::time::UNIX_EPOCH;
    let seconds = match time.duration_since(UNIX_EPOCH) {
        Ok(d) => i128::from(d.as_secs()),
        Err(e) => -i128::from(e.duration().as_secs()) - i128::from(e.duration().subsec_nanos() != 0),
    };
    let timestamp = i64::try_from(seconds)
        .map_err(|_| StrictError::Render("strftime_now: time out of range".into()))?;
    compat::render_checked(template, messages, ctx, timestamp)
}