//! Error type for this crate.

use std::error::Error;

/// The type of the underlying causes attached to a [`UcumError`](./struct.UcumError.html).
pub type Cause = Box<dyn Error + Send + Sync + 'static>;

/// Error generated while parsing UCUM strings.
///
/// A `UcumError` owns a copy of the text it refers to,
/// so it does not borrow the parsed string,
/// and it is `Send + Sync + 'static`,
/// so it can be propagated with `?` into `Box<dyn Error + Send + Sync>`
/// (or similar types such as `anyhow::Error`).
///
/// The underlying cause, if any, is available through
/// [`Error::source`](https://doc.rust-lang.org/std/error/trait.Error.html#method.source).
#[derive(Debug)]
pub struct UcumError {
    message: &'static str,
    txt: Box<[u8]>,
    position: usize,
    cause: Option<Cause>,
}

impl UcumError {
    /// Build a new error with a given message, parsed string and position.
    ///
    /// # Panic
    /// Panics if `position > txt.len()`.
    pub fn new(message: &'static str, txt: &[u8], position: usize) -> Self {
        assert!(position <= txt.len());
        UcumError {
            message,
            txt: txt.into(),
            position,
            cause: None,
        }
    }

    /// Add parsed string and position to an existing `UcumError`,
    /// unless it already has a location.
    ///
    /// # Panic
    /// Panics if `position > txt.len()`.
    pub fn at_location(mut self, txt: &[u8], position: usize) -> Self {
        if self.txt.is_empty() {
            assert!(position <= txt.len());
            self.txt = txt.into();
            self.position = position;
        }
        self
    }

    /// Add a cause error to an existing `UcumError`.
    pub fn with_cause(mut self, cause: Cause) -> Self {
        self.cause = Some(cause);
        self
    }

    /// The error message.
    pub fn message(&self) -> &'static str {
        self.message
    }

    /// The text in which the error occurred (empty if unknown).
    pub fn text(&self) -> &[u8] {
        &self.txt
    }

    /// The byte position of the error in [`text`](#method.text).
    pub fn position(&self) -> usize {
        self.position
    }
}

impl From<&'static str> for UcumError {
    fn from(message: &'static str) -> Self {
        UcumError {
            message,
            txt: Box::default(),
            position: 0,
            cause: None,
        }
    }
}

impl std::fmt::Display for UcumError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.txt.is_empty() {
            write!(f, "UcumError: {}", self.message)?;
        } else {
            writeln!(f, "UcumError at {}: {}", self.position, self.message)?;
            let inf = self.position.saturating_sub(10);
            let sup = if self.txt.len() < self.position + 10 {
                self.txt.len()
            } else {
                self.position + 10
            };
            let prefix = if inf == 0 { "" } else { "..." };
            let suffix = if sup < self.txt.len() { "..." } else { "" };
            let printable = String::from_utf8_lossy(&self.txt[inf..sup]);
            writeln!(f, "{}{}{}", prefix, printable, suffix)?;
            let spaces = " ".repeat(prefix.len() + self.position.min(10));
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
    /// See [`UcumError::at_location`](./struct.UcumError.html#method.at_location)
    fn at_location(self, txt: &[u8], position: usize) -> Self;
    /// See [`UcumError::with_cause`](./struct.UcumError.html#method.with_cause)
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

/// Type alias for result whose error type is [`UcumError`](./struct.UcumError.html).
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
}
