//! [`Release`], the shape of the release a pin reads, such as `[v]x.y.z`,
//! and how a text starts with a release of that shape.

#[cfg(test)]
mod tests;

/// The digits of a release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// `x.y.z`.
    Patch,
    /// `x.y`.
    Minor,
    /// `x.y[.z]`.
    MinorOrPatch,
}

/// A release's shape, with the literal that may lead it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Release {
    /// The letters that may lead the release, such as `v`.
    literal: Option<String>,
    /// The digits.
    shape: Shape,
}

impl Release {
    /// Reads `text`, a release's shape such as `[v]x.y.z`.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let (literal, shape) = match text.strip_prefix('[') {
            Some(rest) => {
                let (literal, shape) = rest.split_once(']')?;
                if literal.is_empty() || !literal.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                    return None;
                }
                (Some(literal.to_owned()), shape)
            }
            None => (None, text),
        };
        let shape = match shape {
            "x.y.z" => Shape::Patch,
            "x.y" => Shape::Minor,
            "x.y[.z]" => Shape::MinorOrPatch,
            _ => return None,
        };
        Some(Self { literal, shape })
    }

    /// Returns what follows a release of this shape at the start of
    /// `text`, or `None` when `text` does not start with one. The leading
    /// letters, each run of digits and the optional `.z` are taken whole
    /// when present. Where the release must end the text or be followed
    /// only by whitespace, a shorter reading would leave a letter, a digit
    /// or a `.` behind and fail, so this reading decides; where anything
    /// may follow the release, any reading that succeeds will do.
    pub(super) fn after<'a>(&self, text: &'a str) -> Option<&'a str> {
        let mut rest = text;
        if let Some(literal) = &self.literal {
            rest = rest.strip_prefix(literal.as_str()).unwrap_or(rest);
        }
        rest = digits(rest)?;
        rest = digits(rest.strip_prefix('.')?)?;
        match self.shape {
            Shape::Minor => Some(rest),
            Shape::Patch => digits(rest.strip_prefix('.')?),
            Shape::MinorOrPatch => Some(rest.strip_prefix('.').and_then(digits).unwrap_or(rest)),
        }
    }
}

/// Returns what follows the run of ASCII digits that starts `text`, or
/// `None` when `text` does not start with a digit.
fn digits(text: &str) -> Option<&str> {
    let rest = text.trim_start_matches(|character: char| character.is_ascii_digit());
    (rest.len() < text.len()).then_some(rest)
}
