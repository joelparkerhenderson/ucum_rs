//! Error type for this crate.

use std::error::Error;

/// The type of the underlying causes attached to a [`UcumError`].
pub type Cause = Box<dyn Error + Send + Sync + 'static>;

/// Error generated while parsing UCUM strings.
///
/// A `UcumError` owns a copy of the text it refers to,
/// so it does not borrow the parsed string,
/// and it is `Send + Sync + 'static`,
/// so it can be propagated with `?` into `Box<dyn Error + Send + Sync>`
/// (or similar types such as `anyhow::Error`).
///
/// The underlying cause, if any, is available through [`Error::source`].
#[derive(Debug)]
pub struct UcumError {
    message: &'static str,
    txt: Box<[u8]>,
    position: usize,
    has_location: bool,
    cause: Option<Cause>,
}

impl UcumError {
    /// Build a new error with a given message, parsed string and position.
    ///
    /// # Panics
    /// Panics if `position > txt.len()`.
    #[must_use]
    pub fn new(message: &'static str, txt: &[u8], position: usize) -> Self {
        assert!(position <= txt.len());
        UcumError {
            message,
            txt: txt.into(),
            position,
            has_location: true,
            cause: None,
        }
    }

    /// Add parsed string and position to an existing `UcumError`,
    /// unless it already has a location.
    ///
    /// # Panics
    /// Panics if `position > txt.len()`.
    #[must_use]
    pub fn at_location(mut self, txt: &[u8], position: usize) -> Self {
        if !self.has_location {
            assert!(position <= txt.len());
            self.txt = txt.into();
            self.position = position;
            self.has_location = true;
        }
        self
    }

    /// Add a cause error to an existing `UcumError`.
    #[must_use]
    pub fn with_cause(mut self, cause: Cause) -> Self {
        self.cause = Some(cause);
        self
    }

    /// The error message.
    #[must_use]
    pub fn message(&self) -> &'static str {
        self.message
    }

    /// The text in which the error occurred (empty if unknown).
    #[must_use]
    pub fn text(&self) -> &[u8] {
        &self.txt
    }

    /// The byte position of the error in [`UcumError::text`].
    #[must_use]
    pub fn position(&self) -> usize {
        self.position
    }

    /// Whether this error carries a source location in [`UcumError::text`].
    #[must_use]
    pub fn has_location(&self) -> bool {
        self.has_location
    }
}

impl From<&'static str> for UcumError {
    fn from(message: &'static str) -> Self {
        UcumError {
            message,
            txt: Box::default(),
            position: 0,
            has_location: false,
            cause: None,
        }
    }
}

fn sanitize_snippet(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

impl std::fmt::Display for UcumError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if !self.has_location || self.txt.is_empty() {
            write!(f, "UcumError: {}", self.message)?;
        } else {
            writeln!(f, "UcumError at {}: {}", self.position, self.message)?;
            let mut inf = self.position.saturating_sub(10);
            if inf > 0 && std::str::from_utf8(&self.txt[inf..self.position]).is_err() {
                let mut candidate = inf;
                for _ in 0..3 {
                    if candidate < self.position
                        && (self.txt[candidate] & 0b1100_0000) == 0b1000_0000
                    {
                        candidate += 1;
                    } else {
                        break;
                    }
                }
                if std::str::from_utf8(&self.txt[candidate..self.position]).is_ok() {
                    inf = candidate;
                }
            }
            let mut sup = self.position.saturating_add(10).min(self.txt.len());
            if sup < self.txt.len() && std::str::from_utf8(&self.txt[self.position..sup]).is_err() {
                let mut candidate = sup;
                for _ in 0..3 {
                    if candidate > self.position {
                        candidate -= 1;
                        if std::str::from_utf8(&self.txt[self.position..candidate]).is_ok() {
                            sup = candidate;
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            let prefix = if inf == 0 { "" } else { "..." };
            let suffix = if sup < self.txt.len() { "..." } else { "" };
            let before = sanitize_snippet(&String::from_utf8_lossy(&self.txt[inf..self.position]));
            let after = sanitize_snippet(&String::from_utf8_lossy(&self.txt[self.position..sup]));
            writeln!(f, "{}{}{}{}", prefix, before, after, suffix)?;
            let spaces = " ".repeat(prefix.len() + before.chars().count());
            writeln!(f, "{}^", spaces)?;
        }
        Ok(())
    }
}

impl Error for UcumError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause.as_deref().map(|c| c as &(dyn Error + 'static))
    }
}

/// Extend `Result<_, UcumError>` with methods to enrich the error.
pub trait ResultExt {
    /// See [`UcumError::at_location`].
    fn at_location(self, txt: &[u8], position: usize) -> Self;
    /// See [`UcumError::with_cause`].
    fn with_cause(self, cause: Cause) -> Self;
}

impl<T> ResultExt for Result<T, UcumError> {
    fn at_location(self, txt: &[u8], position: usize) -> Self {
        self.map_err(|e| e.at_location(txt, position))
    }
    fn with_cause(self, cause: Cause) -> Self {
        self.map_err(|e| e.with_cause(cause))
    }
}

/// Type alias for result whose error type is [`UcumError`].
pub type UcumResult<T> = std::result::Result<T, UcumError>;

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn error_is_send_sync_static() {
        fn check<E: Error + Send + Sync + 'static>() {}
        check::<UcumError>();
    }

    #[test]
    fn owned_and_boxable() -> Result<(), Box<dyn Error + Send + Sync>> {
        fn parse_temporary() -> Result<(), Box<dyn Error + Send + Sync>> {
            let txt = String::from("abc");
            Err(UcumError::new("unexpected token", txt.as_bytes(), 1))?
        }
        let err = parse_temporary().unwrap_err();
        let err = err.downcast::<UcumError>().unwrap();
        assert_eq!(err.message(), "unexpected token");
        assert_eq!(err.text(), b"abc");
        assert_eq!(err.position(), 1);
        Ok(())
    }

    #[test]
    fn source() {
        let cause = "x".parse::<i8>().unwrap_err();
        let err = UcumError::new("invalid exponent", b"mx", 1).with_cause(Box::new(cause));
        assert!(err.source().unwrap().is::<std::num::ParseIntError>());
        assert!(UcumError::from("no cause").source().is_none());
    }

    #[test]
    fn display_no_txt() {
        let err: UcumError = "simple message".into();
        assert_eq!(&format!("{}", err), "UcumError: simple message");
    }

    #[test]
    fn display_short_txt_zero() {
        let err = UcumError::new("unexpected token", b"0123456789", 0);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 0: unexpected token
0123456789
^\n"
        );
    }

    #[test]
    fn display_short_txt_near() {
        let err = UcumError::new("unexpected token", b"0123456789", 4);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 4: unexpected token
0123456789
    ^\n"
        );
    }

    #[test]
    fn display_long_txt_zero() {
        let err = UcumError::new("unexpected token", b"0123456789ABCDEFGH", 0);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 0: unexpected token
0123456789...
^\n"
        );
    }

    #[test]
    fn display_long_txt_near() {
        let err = UcumError::new("unexpected token", b"0123456789ABCDEFGH", 4);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 4: unexpected token
0123456789ABCD...
    ^\n"
        );
    }

    #[test]
    fn display_long_txt_ten() {
        let err = UcumError::new("unexpected token", b"0123456789ABCDEFGH", 10);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 10: unexpected token
0123456789ABCDEFGH
          ^\n"
        );
    }

    #[test]
    fn display_long_txt_far() {
        let err = UcumError::new("unexpected token", b"0123456789ABCDEFGH", 12);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 12: unexpected token
...23456789ABCDEFGH
             ^\n"
        );
    }

    #[test]
    fn display_longer_txt_ten() {
        let err = UcumError::new("unexpected token", b"0123456789ABCDEFGHIJKLMNOP", 10);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 10: unexpected token
0123456789ABCDEFGHIJ...
          ^\n"
        );
    }

    #[test]
    fn display_longer_txt_far() {
        let err = UcumError::new("unexpected token", b"0123456789ABCDEFGHIJKLMNOP", 12);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 12: unexpected token
...23456789ABCDEFGHIJKL...
             ^\n"
        );
    }

    #[test]
    fn display_longer_txt_further() {
        let err = UcumError::new("unexpected token", b"0123456789ABCDEFGHIJKLMNOP", 25);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 25: unexpected token
...FGHIJKLMNOP
             ^\n"
        );
    }

    #[test]
    fn display_multibyte_utf8_alignment() {
        // "μ" is 2 bytes; char count before position 4 ("1 μ") is 3, not 4.
        let txt = "1 μm".as_bytes();
        let err = UcumError::new("unexpected unit", txt, 4);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 4: unexpected unit
1 μm
   ^\n"
        );

        // Long prefix where position - 10 (3) lands mid-codepoint ("é" = 2 bytes).
        let txt = "éééééaéxyz".as_bytes();
        let err = UcumError::new("unexpected token", txt, 13);
        let formatted = format!("{}", err);
        assert!(!formatted.contains('\u{FFFD}'));
        assert_eq!(
            formatted,
            "UcumError at 13: unexpected token
...éééaéxyz
        ^\n"
        );
    }

    #[test]
    fn display_sanitizes_control_chars() {
        let err = UcumError::new("unexpected token", b"1\n\txyz", 3);
        assert_eq!(
            &format!("{}", err),
            "UcumError at 3: unexpected token
1  xyz
   ^\n"
        );
    }

    #[test]
    fn at_location_preserves_empty_location() {
        let empty_located = UcumError::new("empty", b"", 0).at_location(b"abc", 2);
        assert!(empty_located.has_location());
        assert_eq!(empty_located.text(), b"");
        assert_eq!(empty_located.position(), 0);

        let no_loc = UcumError::from("no loc");
        assert!(!no_loc.has_location());
        let unlocated = no_loc.at_location(b"abc", 2);
        assert!(unlocated.has_location());
        assert_eq!(unlocated.text(), b"abc");
        assert_eq!(unlocated.position(), 2);
    }
}
