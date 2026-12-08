//! Parser for UCUM units and UCUM quantities (i.e. value + unit).
//!
//! See <http://unitsofmeasure.org/ucum.html#section-Grammar-of-Units-and-Unit-Terms>.
//!
//! Such a parser is usually used transparently through
//! [`UnitSystem::parse`]
//! but can be built with
//! [`UnitSystem::parser`]
//! in order to configure it prior to use.
//!
//! # Configuration methods
//!
//! These methods can only be called *before* any of the parsing methods (see below) are called.
//!
//! * [`exhaustive(flag: bool)`](Parser::exhaustive):
//!   determines whether the parser expects to parse the whole of its underlying text (true, default)
//!   or accepts to leave the end of the text unparsed (false).
//!
//!   The remaining text can be accessed after parsing with the
//!   [`remaining`](Parser::remaining) method.
//!
//! * [`ignore_ws(flag: bool)`](Parser::ignore_ws):
//!   determines whether the parser will ignore white spaces (true, default);
//!   otherwise (false), whitespaces will not be accepted as part of the UCUM string
//!   (causing the parser to stop or issue an error, depending on the `exhaustive` setting).
//!
//! A single trailing annotation is also accepted after a factor or parenthesized term,
//! as in the UCUM common units. These annotations are discarded.
//!
//! # Limits
//!
//! To protect against stack exhaustion on untrusted input,
//! the parser rejects unit expressions with more than
//! 32 levels of nested parentheses, or more than 256 components
//! (units, factors or annotations).
//!
//! # Parsing methods
//!
//! Only one of these parsing methods can be called.
//! After that, the parser is considered "consumed".
//!
//! * [`parse_value()`](Parser::parse_value):
//!   parse the underlying text,
//!   expecting a value followed by a unit, and returns the corresponding
//!   [`Quantity`].
//!
//! * [`parse_unit()`](Parser::parse_unit):
//!   parse the underlying text,
//!   expecting a single unit (*not* preceded by a value), and returns the corresponding
//!   [`Quantity`].
//!
//! * [`parse_to_ast()`](Parser::parse_to_ast):
//!   parse the underlying text,
//!   expecting a single unit, and returns an Abstract Syntax Tree ([`AST`])
//!   (for debugging or complex post-processing).

use super::*;
use std::str::from_utf8;

/// A parser for UCUM units and UCUM quantities.
///
/// see [module documentation](self)
#[derive(Debug)]
pub struct Parser<'s, 't, T> {
    system: &'s UnitSystem<T>,
    txt: &'t [u8],
    pos: usize,
    options: ParserOptions,
    depth: usize,
    components: usize,
    consumed: bool,
}

/// Maximum nesting level of parentheses.
const MAX_NESTING: usize = 32;
/// Maximum number of components (units, factors, annotations) in a unit expression.
const MAX_COMPONENTS: usize = 256;

#[derive(Clone, Copy, Debug)]
struct ParserOptions {
    exhaustive: bool,
    ignore_ws: bool,
}

impl Default for ParserOptions {
    fn default() -> Self {
        ParserOptions {
            exhaustive: true,
            ignore_ws: true,
        }
    }
}

impl<'s, 't, T> Parser<'s, 't, T> {
    // configuration

    /// see [module documentation](self)
    ///
    /// # Panics
    /// Panics if called after parsing has started.
    #[must_use]
    pub fn exhaustive(mut self, exhaustive: bool) -> Self {
        assert!(!self.consumed, "parser already consumed");
        self.options.exhaustive = exhaustive;
        self
    }

    /// see [module documentation](self)
    ///
    /// # Panics
    /// Panics if called after parsing has started.
    #[must_use]
    pub fn ignore_ws(mut self, ignore_ws: bool) -> Self {
        assert!(!self.consumed, "parser already consumed");
        self.options.ignore_ws = ignore_ws;
        self
    }

    // other public methods

    /// see [module documentation](self)
    ///
    /// # Errors
    /// Returns an error if the input is not a valid UCUM quantity or unit expression.
    ///
    /// # Panics
    /// Panics if this parser has already been used.
    pub fn parse_value(&mut self) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        assert!(!self.consumed, "parser already consumed");
        self.consumed = true;
        self.maybe_consume_whitespace();
        let value_start = self.pos;
        let value = self.consume_value();
        // we know that value contains only ASCII chars
        let value: &str = from_utf8(value).expect("consume_value only accepts ASCII");
        let value: Option<T> = if value.is_empty() {
            None
        } else {
            match value.parse() {
                Ok(v) => Some(v),
                Err(e) => {
                    return Err(
                        UcumError::new("unable to parse value", self.txt, value_start)
                            .with_cause(Box::new(e)),
                    );
                }
            }
        };
        if let Some(value) = &value {
            self.maybe_consume_whitespace();
            if self.pos == self.txt.len()
                || (!self.options.exhaustive && !can_start_term(self.txt[self.pos]))
            {
                // a value without unit is dimensionless (the unit is "1")
                return Ok(Quantity::new(value.clone(), Dimension::less()));
            }
        }

        let ast = self.ast(true)?;
        // a unit without a value is interpreted as the value 1 in that unit
        // (this matters for special units, e.g. "Cel" means "1 Cel")
        ast.make_quantity_in(value.unwrap_or_else(|| 1.into()), self.system, self.txt)
    }

    /// see [module documentation](self)
    ///
    /// # Errors
    /// Returns an error if the input is not a valid UCUM unit expression
    /// or evaluates to a special unit (such as `Cel`).
    ///
    /// # Panics
    /// Panics if this parser has already been used.
    pub fn parse_unit(&mut self) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        assert!(!self.consumed, "parser already consumed");
        self.consumed = true;
        self.ast(true)?.as_unit_quantity_in(self.system, self.txt)
    }

    /// see [module documentation](self)
    ///
    /// # Errors
    /// Returns an error if the input is not syntactically a valid UCUM unit expression.
    ///
    /// # Panics
    /// Panics if this parser has already been used.
    pub fn parse_to_ast(&mut self) -> UcumResult<Box<AST<'t>>> {
        assert!(!self.consumed, "parser already consumed");
        self.consumed = true;
        self.ast(true)
    }

    /// see [module documentation](self)
    #[must_use]
    pub fn remaining(&self) -> &[u8] {
        &self.txt[self.pos..]
    }

    // private methods

    pub(crate) fn new(system: &'s UnitSystem<T>, txt: &'t [u8]) -> Self {
        Parser {
            system,
            txt,
            pos: 0,
            options: ParserOptions::default(),
            depth: 0,
            components: 0,
            consumed: false,
        }
    }

    fn err<U>(&self, message: &'static str) -> UcumResult<U> {
        Err(UcumError::new(message, self.txt, self.pos))
    }

    fn ast(&mut self, root: bool) -> UcumResult<Box<AST<'t>>> {
        let txt_len = self.txt.len();
        self.maybe_consume_whitespace();
        if self.pos >= txt_len {
            return self.err("unexpected end of string while looking for term");
        }
        let mut ast = if root && self.txt[self.pos] == b'/' {
            AST::factor(&b"1"[..])
        } else {
            let component = self.ast_component()?;
            self.maybe_consume_whitespace();
            component
        };
        while self.pos < txt_len {
            match self.txt[self.pos] {
                b'.' => {
                    self.pos += 1;
                    self.maybe_consume_whitespace();
                    let rhs = self.ast_component()?;
                    ast = AST::product(ast, rhs);
                }
                b'/' => {
                    self.pos += 1;
                    self.maybe_consume_whitespace();
                    let rhs = self.ast_component()?;
                    ast = AST::division(ast, rhs);
                }
                _ => break,
            }
            self.maybe_consume_whitespace();
        }
        if root {
            if self.options.exhaustive && self.pos < txt_len {
                let c = self.txt[self.pos];
                return self.err(match c {
                    MIN_CHAR..=MAX_CHAR => "spurious characters",
                    _ => "invalid character",
                });
            }
        } else if self.pos >= txt_len || self.txt[self.pos] != b')' {
            return self.err("expected closing parenthesis ')'");
        } else {
            self.pos += 1;
        }
        Ok(ast)
    }

    fn ast_component(&mut self) -> UcumResult<Box<AST<'t>>> {
        self.maybe_consume_whitespace();
        if self.pos >= self.txt.len() {
            self.err("unexpected end of string while looking for component")
        } else if self.txt[self.pos] == b'(' {
            if self.depth >= MAX_NESTING {
                return self.err("parentheses nested too deeply");
            }
            self.pos += 1;
            self.depth += 1;
            let ast = self.ast(false);
            self.depth -= 1;
            let ast = ast?;
            self.maybe_consume_whitespace();
            self.consume_annotation()?;
            Ok(ast)
        } else {
            self.components += 1;
            if self.components > MAX_COMPONENTS {
                return self.err("too many components in unit expression");
            }
            let unit = self.consume_unit()?;
            if unit.is_empty() {
                // try factor
                let factor_start = self.pos;
                let factor = self.consume_factor();
                if factor.is_empty() {
                    // try lone annotation
                    let annotation = self.consume_annotation()?;
                    if annotation.is_none() {
                        self.err("expected component (unit, annotation, factor or parenthesis)")
                    } else {
                        Ok(AST::unit(unit, 1, annotation))
                    }
                } else if factor.iter().all(|&b| b == b'0') {
                    Err(UcumError::new(
                        "factor can not be 0",
                        self.txt,
                        factor_start,
                    ))
                } else {
                    self.maybe_consume_whitespace();
                    self.consume_annotation()?;
                    Ok(AST::factor(factor))
                }
            } else {
                self.maybe_consume_whitespace();
                let has_exp = self.pos < self.txt.len()
                    && matches!(self.txt[self.pos], b'-' | b'+' | b'0'..=b'9');
                let exponent = self.consume_exponent()?;
                if has_exp
                    && let Ok(unit_str) = from_utf8(unit)
                    && let Some((_, ud)) = self.system.get_descriptions(unit_str)
                    && ud.is_special()
                {
                    return Err(ast::located_error(ast::SPECIAL_UNIT_ERROR, unit, self.txt));
                }
                self.maybe_consume_whitespace();
                let annotation = self.consume_annotation()?;
                Ok(AST::unit(unit, exponent, annotation))
            }
        }
    }

    fn maybe_consume_whitespace(&mut self) {
        if self.options.ignore_ws {
            let txt_len = self.txt.len();
            while self.pos < txt_len && self.txt[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }
    }

    fn consume_value(&mut self) -> &[u8] {
        let txt_len = self.txt.len();
        if self.pos == txt_len {
            return &self.txt[txt_len..];
        }
        // if unit starts with "10*" or "10^", avoid considering 10 as the value
        if self.txt[self.pos..].starts_with(b"10*") || self.txt[self.pos..].starts_with(b"10^") {
            return &self.txt[txt_len..];
        }
        enum State {
            Start,
            IntPart,
            DecPart,
            Exp,
            ExpInt,
            EndNotEmpty,
        }
        use State::*;
        let start_pos = self.pos;
        let mut state = Start;
        let mut checkpoint = self.pos;
        let mut digits = 0;
        loop {
            // Transitions
            state = match state {
                Start => match self.txt[self.pos] {
                    b'-' | b'+' => IntPart,
                    b'0'..=b'9' => {
                        digits += 1;
                        IntPart
                    }
                    b'.' => DecPart,
                    _ => break,
                },
                IntPart => match self.txt[self.pos] {
                    b'0'..=b'9' => {
                        digits += 1;
                        IntPart
                    }
                    b'.' => {
                        if self.txt[start_pos].is_ascii_digit()
                            && (self.txt[self.pos..].starts_with(b".10*")
                                || self.txt[self.pos..].starts_with(b".10^"))
                        {
                            self.pos = start_pos;
                            break;
                        }
                        DecPart
                    }
                    b'e' | b'E' => Exp,
                    _ => EndNotEmpty,
                },
                DecPart => match self.txt[self.pos] {
                    b'0'..=b'9' => {
                        digits += 1;
                        DecPart
                    }
                    b'e' | b'E' => Exp,
                    _ => EndNotEmpty,
                },
                Exp => match self.txt[self.pos] {
                    b'-' | b'+' => ExpInt,
                    b'0'..=b'9' => {
                        digits += 1;
                        ExpInt
                    }
                    _ => EndNotEmpty,
                },
                ExpInt => match self.txt[self.pos] {
                    b'0'..=b'9' => {
                        digits += 1;
                        ExpInt
                    }
                    _ => EndNotEmpty,
                },
                EndNotEmpty => {
                    if digits == 0 {
                        // no digits since checkpoint; cutting there
                        self.pos = checkpoint;
                    }
                    break;
                }
            };
            // Before entering new state
            match state {
                Exp => {
                    if digits == 0 {
                        // no digit before exponent; not a proper number
                        self.pos = start_pos;
                        break;
                    } else {
                        checkpoint = self.pos;
                        digits = 0;
                    }
                }
                EndNotEmpty => continue, // no need to increase pos
                _ => {}
            }
            self.pos += 1;
            if self.pos == txt_len {
                state = EndNotEmpty;
            }
        }
        &self.txt[start_pos..self.pos]
    }

    // as a heuristics, we consider that digits are never part of unit names,
    // except in square brackets and in the special case of 10* and 10^.
    fn consume_unit(&mut self) -> UcumResult<&'t [u8]> {
        let txt_len = self.txt.len();
        let start = self.pos;
        // special cases
        if self.txt[self.pos..].starts_with(b"10*") || self.txt[self.pos..].starts_with(b"10^") {
            self.pos += 3;
            return Ok(&self.txt[start..self.pos]);
        }
        // parse unit name
        while self.pos < txt_len {
            match self.txt[self.pos] {
                b'[' => {
                    self.consume_square_brackets()?;
                }
                b'}'
                | b'{'
                | b'='
                | b'-'
                | b')'
                | b'('
                | b'.'
                | b'+'
                | b'"'
                | b'/'
                | b']'
                | b'0'..=b'9' => {
                    break;
                }
                c if !(MIN_CHAR..=MAX_CHAR).contains(&c) => {
                    break;
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        Ok(&self.txt[start..self.pos])
    }

    fn consume_square_brackets(&mut self) -> UcumResult<()> {
        let txt_len = self.txt.len();
        debug_assert!(self.pos < txt_len && self.txt[self.pos] == b'[');
        self.pos += 1;
        let content_start = self.pos;
        while self.pos < txt_len {
            match self.txt[self.pos] {
                b']' => {
                    if self.pos == content_start {
                        return self.err("empty square brackets");
                    }
                    self.pos += 1;
                    return Ok(());
                }
                b'[' => return self.err("square brackets must not be nested"),
                c if (MIN_CHAR..=MAX_CHAR).contains(&c) => {
                    self.pos += 1;
                }
                _ => return self.err("invalid character in square brackets"),
            }
        }
        self.err("missing closing square bracket ']'")
    }

    fn consume_factor(&mut self) -> &'t [u8] {
        let txt_len = self.txt.len();
        let start = self.pos;
        while self.pos < txt_len && self.txt[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        &self.txt[start..self.pos]
    }

    fn consume_exponent(&mut self) -> UcumResult<i8> {
        let txt_len = self.txt.len();
        if self.pos >= txt_len || !matches!(self.txt[self.pos], b'-' | b'+' | b'0'..=b'9') {
            return Ok(1);
        }
        let start = self.pos;
        self.pos += 1;
        while self.pos < txt_len && self.txt[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        let end = self.pos;
        // we know that txt[start..end] contains only ASCII characters
        let exp_str: &str =
            from_utf8(&self.txt[start..end]).expect("consume_exponent only accepts ASCII");
        let exp = exp_str.parse::<i8>().map_err(|err| {
            UcumError::new("invalid exponent", self.txt, start).with_cause(Box::new(err))
        })?;
        if exp == 0 {
            return Err(UcumError::new("exponent can not be 0", self.txt, start));
        }
        Ok(exp)
    }

    fn consume_annotation(&mut self) -> UcumResult<Option<&'t [u8]>> {
        let txt_len = self.txt.len();
        if self.pos == txt_len || self.txt[self.pos] != b'{' {
            return Ok(None);
        }
        self.pos += 1;
        let start = self.pos;
        while self.pos < txt_len {
            match self.txt[self.pos] {
                b'}' => {
                    let end = self.pos;
                    self.pos += 1;
                    return Ok(Some(&self.txt[start..end]));
                }
                b'{' => return self.err("curly braces must not be nested"),
                c if (MIN_CHAR..=MAX_CHAR).contains(&c)
                    || self.options.ignore_ws && c.is_ascii_whitespace() =>
                {
                    self.pos += 1;
                }
                _ => return self.err("invalid character in annotation"),
            }
        }
        self.err("missing closing curly bracket '}'")
    }
}

const MIN_CHAR: u8 = 33;
const MAX_CHAR: u8 = 126;

fn can_start_term(b: u8) -> bool {
    matches!(b, b'/' | b'(' | b'{' | b'[' | b'0'..=b'9')
        || ((MIN_CHAR..=MAX_CHAR).contains(&b)
            && !matches!(b, b'}' | b'=' | b'-' | b')' | b'.' | b'+' | b'"' | b']'))
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test_case("m"; "empty")]
    #[test_case("42m"; "42")]
    #[test_case("+42m"; "p42")]
    #[test_case("-42m"; "m42")]
    #[test_case("0042m"; "0042")]
    #[test_case("3.14m"; "3p14")]
    #[test_case("+3.14m"; "p3p14")]
    #[test_case("-3.14m"; "m3p14")]
    #[test_case("1.m"; "1p")]
    #[test_case(".5m"; "p5")]
    #[test_case("+.5m"; "pp5")]
    #[test_case("-.5m"; "mp5")]
    #[test_case("9e12m"; "9e12")]
    #[test_case("9E12m"; "9ee12")]
    #[test_case("9e+12m"; "9ep12")]
    #[test_case("9e-12m"; "9em12")]
    #[test_case("3.14e3m"; "3p14e3")]
    #[test_case("-3.14e+3m"; "-3p14ep3")]
    #[test_case("+987.6543e-210m"; "p987p6543em210")]
    fn consume_value_ok(txt: &str) {
        let txt = txt.as_bytes();
        let number = &txt[..txt.len() - 1];
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert_eq!(p.consume_value(), number);
        let mut p = units.parser(number);
        assert_eq!(p.consume_value(), number);
    }

    // followed by invalid
    #[test_case("42 ", "42" ; "space")]
    #[test_case("42é", "42" ; "out of range")]
    // wrong sequence of acceptable characters
    #[test_case("2+2", "2" ; "2 plus 2")]
    #[test_case("1.2.3", "1.2" ; "1p2p3")]
    #[test_case("1.2+3", "1.2" ; "1p2 plus 3")]
    #[test_case("1e2.3", "1e2" ; "1e2p3")]
    // pathological case ("syntactically" ok, semantically wrong)
    #[test_case(".", "" ; "point")]
    #[test_case("+", "" ; "plus")]
    #[test_case("-", "" ; "minus")]
    #[test_case("+.", "" ; "plus point")]
    #[test_case("-.", "" ; "minus point")]
    #[test_case("e12", "" ; "number less exponent")]
    #[test_case(".e12", "" ; "point number less exponent")]
    #[test_case("+.e12", "" ; "plus point number less exponent")]
    #[test_case("42e", "42" ; "42e")]
    #[test_case("42e-", "42" ; "42em")]
    fn consume_value_partial(txt: &str, exp: &str) {
        let txt = txt.as_bytes();
        let exp = exp.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert_eq!(p.consume_value(), exp);
    }

    #[test_case(""; "empty")]
    #[test_case("m")]
    #[test_case("kg")]
    #[test_case("K")]
    #[test_case("rad")]
    #[test_case("%"; "percent")]
    #[test_case("10*"; "ten star")]
    #[test_case("10^"; "ten caret")]
    #[test_case("[pi]")]
    #[test_case("ab[c+ef]")]
    #[test_case("ab[{]")]
    fn consume_unit_ok(txt: &str) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert_eq!(p.consume_unit().unwrap(), txt);
    }

    #[test_case("m ", "m"; "space")]
    #[test_case("m2", "m"; "digit")]
    #[test_case("m+", "m"; "plus")]
    #[test_case("m-", "m"; "minus")]
    #[test_case("m.", "m"; "period")]
    #[test_case("m/", "m"; "solidus")]
    #[test_case("m{", "m"; "curly open")]
    #[test_case("m}", "m"; "curly close")]
    #[test_case("m(", "m"; "paren open")]
    #[test_case("m)", "m"; "paren close")]
    #[test_case("m]", "m"; "square close")]
    #[test_case("m=", "m"; "equal")]
    #[test_case("m\"", "m"; "quote")]
    #[test_case("mé", "m"; "invalid")]
    fn consume_unit_partial(txt: &str, exp: &str) {
        let txt = txt.as_bytes();
        let exp = exp.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert_eq!(p.consume_unit().unwrap(), exp);
        // trying with an empty unit and the same suffix
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(&txt[exp.len()..]);
        assert_eq!(p.consume_unit().unwrap(), &b""[..]);
    }

    #[test_case("m["; "unclosed square bracket")]
    #[test_case("[]"; "empty square brackets")]
    #[test_case("m[]"; "unit with empty square brackets")]
    #[test_case("m[a[b]c]"; "nested square brackets")]
    #[test_case("m[é"; "invalid character")]
    fn consume_unit_err(txt: &str) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert!(p.consume_unit().is_err());
    }

    #[test_case("", 1; "empty")]
    #[test_case("a", 1; "spurious")]
    #[test_case("{", 1; "annotation")]
    #[test_case(" ", 1; "space")]
    #[test_case("2", 2)]
    #[test_case("42", 42)]
    #[test_case("+42", 42; "plus 42")]
    #[test_case("-42", -42; "minus 42")]
    fn consume_exponent_ok(txt: &str, exp: i8) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert_eq!(p.consume_exponent().unwrap(), exp);
    }

    #[test_case("+"; "plus")]
    #[test_case("-"; "minus")]
    #[test_case("0"; "zero")]
    #[test_case("+0"; "plus zero")]
    #[test_case("-0"; "minus zero")]
    fn consume_exponent_err(txt: &str) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert!(p.consume_exponent().is_err());
    }

    #[test_case("{}"; "empty braces")]
    #[test_case("{a}")]
    #[test_case("{vol}")]
    #[test_case("{a+- \"=][)(}"; "special characters")]
    fn consume_annotation_ok(txt: &str) {
        let txt = txt.as_bytes();
        let exp = &txt[1..txt.len() - 1];
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert_eq!(p.consume_annotation().unwrap(), Some(exp));
    }

    #[test_case(""; "empty")]
    #[test_case(" "; "space")]
    #[test_case("."; "period")]
    #[test_case("/"; "solidus")]
    #[test_case("a"; "letter")]
    fn consume_annotation_empty(txt: &str) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert_eq!(p.consume_annotation().unwrap(), None);
    }

    #[test_case("{"; "unclosed square bracket")]
    #[test_case("{a{b}c}"; "nested square brackets")]
    #[test_case("{aé"; "invalid character")]
    fn consume_annotation_err(txt: &str) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt);
        assert!(p.consume_annotation().is_err());
    }

    #[test_case("42",  AST::factor(b"42"); "42")]
    #[test_case("m", AST::unit(b"m", 1, None); "m")]
    #[test_case("m2", AST::unit(b"m", 2, None); "m2")]
    #[test_case(" m 2 ", AST::unit(b"m", 2, None); "m2 with spaces")]
    #[test_case("s-1", AST::unit(b"s", -1, None); "s minus 1")]
    #[test_case("m.s", AST::product(AST::unit(b"m", 1, None), AST::unit(b"s", 1, None)); "m s")]
    #[test_case("m/s", AST::division(AST::unit(b"m", 1, None), AST::unit(b"s", 1, None)); "m per s")]
    #[test_case("/s", AST::division(AST::factor(b"1"), AST::unit(b"s", 1, None)); "per s")]
    #[test_case("rad/s", AST::division(AST::unit(b"rad", 1, None), AST::unit(b"s", 1, None)); "rad per s")]
    #[test_case("[pi].rad", AST::product(AST::unit(b"[pi]", 1, None), AST::unit(b"rad", 1, None)); "pi rad")]
    #[test_case("2.[pi].rad", AST::product(AST::product(AST::factor(b"2"), AST::unit(b"[pi]", 1, None)), AST::unit(b"rad", 1, None)); "2pi rad")]
    #[test_case("% {vol}", AST::unit(b"%", 1, Some(b"vol")); "percent vol")]
    #[test_case("{pcs}", AST::unit(b"", 1, Some(b"pcs")); "pcs")]
    #[test_case("1/2.3", AST::product(AST::division(AST::factor(b"1"), AST::factor(b"2")), AST::factor(b"3")); "half three")]
    #[test_case("1/(2.[pi])", AST::division(AST::factor(b"1"), AST::product(AST::factor(b"2"), AST::unit(b"[pi]", 1, None))); "one on 2pi")]
    #[test_case("(((1)/(2)).((3)))", AST::product(AST::division(AST::factor(b"1"), AST::factor(b"2")), AST::factor(b"3")); "many parenthesis")]
    // spurious characters
    #[test_case("m a", AST::unit(b"m", 1, None); "spurious letters after space")]
    #[test_case("m)", AST::unit(b"m", 1, None); "spurious closing paren")]
    #[test_case("m 2 {a} x", AST::unit(b"m", 2, Some(b"a")); "spurious after complex unit")]
    #[test_case("2 {a} x", AST::factor(b"2"); "annotation after factor")]
    #[test_case("2{a}", AST::factor(b"2"); "annotation glued to factor")]
    #[test_case("/100{WBC}", AST::division(AST::factor(b"1"), AST::factor(b"100")); "annotated factor denominator")]
    #[test_case("(m){a}", AST::unit(b"m", 1, None); "annotation after group")]
    #[test_case("(m) {a}", AST::unit(b"m", 1, None); "annotation after group and space")]
    fn ast<'a>(txt: &'a str, ast: Box<AST<'a>>) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt).exhaustive(false);
        assert_eq!(p.parse_to_ast().unwrap(), ast);
    }

    #[test_case("(42"; "missing closing parenthesis at eof")]
    #[test_case("(42a"; "missing closing parenthesis at spurious")]
    #[test_case("m-"; "wrong exponent")]
    #[test_case("m{{}}"; "wrong annotation")]
    #[test_case("[]"; "empty square brackets")]
    #[test_case("m[]"; "unit with empty square brackets")]
    #[test_case("m[[]]"; "wrong square brackets")]
    #[test_case("2{a"; "unclosed annotation after factor")]
    #[test_case("(m){a"; "unclosed annotation after group")]
    #[test_case("2{a{b}}"; "nested annotation after factor")]
    fn ast_err(txt: &str) {
        let txt = txt.as_bytes();
        let units = UnitSystem::<f64>::default();
        let mut p = units.parser(txt).exhaustive(false);
        assert!(p.parse_to_ast().is_err());
    }

    #[test_case("10*m"; "ten star followed by m")]
    #[test_case("10*[pi]"; "ten star followed by pi")]
    #[test_case("10^m"; "ten caret followed by m")]
    fn ten_power_exhaustive_err(txt: &str) {
        let units = UnitSystem::<f64>::default();
        assert!(units.parser(txt.as_bytes()).parse_to_ast().is_err());
    }

    #[test]
    fn ignore_ws_false() {
        let units = UnitSystem::<f64>::default();
        let ok = units
            .parser(b"3.5km/h{speed}")
            .ignore_ws(false)
            .parse_value()
            .unwrap();
        assert_eq!(ok.dimension(), Dimension::meter() / Dimension::second());

        for rejected in [
            b" 1m".as_slice(),
            b"1m ".as_slice(),
            b"1 m".as_slice(),
            b"1 (m)".as_slice(),
            b"1 m{a b}".as_slice(),
        ] {
            assert!(
                units
                    .parser(rejected)
                    .ignore_ws(false)
                    .parse_value()
                    .is_err(),
                "expected ignore_ws(false) to reject {:?}",
                rejected
            );
        }
    }

    #[test]
    fn at_most_one_annotation_after_factor_or_group() {
        // the trailing annotation is optional and single: a second one is spurious
        let units = UnitSystem::<f64>::default();
        for txt in ["2{a}{b}", "(m){a}{b}"] {
            assert!(
                units.parser(txt.as_bytes()).parse_to_ast().is_err(),
                "{txt}"
            );
        }
    }

    #[test]
    fn annotation_after_factor_without_whitespace_option() {
        // with ignore_ws(false), only a glued annotation is part of the factor
        let units = UnitSystem::<f64>::default();
        let parse = |txt: &'static str| {
            units
                .parser(txt.as_bytes())
                .ignore_ws(false)
                .parse_to_ast()
                .map(|ast| *ast)
        };
        assert_eq!(parse("2{a}").unwrap(), AST::Factor("2"));
        assert!(parse("2 {a}").is_err());
    }
}
