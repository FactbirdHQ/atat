//! Deserialize AT Command strings to a Rust data structure

use core::str::FromStr;
use core::{fmt, str};

use serde::de::{self, Visitor};

use self::enum_::VariantAccess;
use self::map::MapAccess;
use self::seq::SeqAccess;

#[cfg(feature = "log")]
use log;

mod enum_;
#[cfg(feature = "heapless")]
pub mod length_delimited;
mod map;
mod seq;

/// Hex string helper module
pub mod hex_str;

/// Deserialization result
pub type Result<T> = core::result::Result<T, Error>;

/// This type represents all possible errors that can occur when deserializing AT Command strings
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum Error {
    /// EOF while parsing an object.
    EofWhileParsingObject,

    /// EOF while parsing a string.
    EofWhileParsingString,

    /// EOF while parsing an AT Command string.
    EofWhileParsingNumber,

    /// EOF while parsing an AT Command string.
    EofWhileParsingValue,

    /// Expected to parse either a `true`, `false`, or a `null`.
    ExpectedSomeIdent,

    /// Expected this character to start an AT Command string.
    ExpectedSomeValue,

    /// Invalid number.
    InvalidNumber,

    /// Invalid type
    InvalidType,

    /// Invalid unicode code point.
    InvalidUnicodeCodePoint,

    /// AT Command string has non-whitespace trailing characters after the value.
    TrailingCharacters,

    /// AT Command string has a comma after the last value in an array or map.
    TrailingComma,

    /// Error with a custom message that we had to discard.
    CustomError,

    /// Error with a custom message that was preserved.
    #[cfg(feature = "custom-error-messages")]
    CustomErrorWithMessage(heapless::String<128>),
}

pub(crate) struct Deserializer<'a> {
    slice: &'a [u8],
    index: usize,
    struct_size_hint: Option<usize>,
    is_trailing_parsing: bool,
    /// More comma separated values follow the one being parsed, so an
    /// unquoted string ends at the next `,`.
    more_values_follow: bool,
}

impl<'a> Deserializer<'a> {
    const fn new(slice: &'a [u8]) -> Self {
        Self {
            slice,
            index: 0,
            struct_size_hint: None,
            is_trailing_parsing: false,
            more_values_follow: false,
        }
    }

    fn eat_char(&mut self) {
        self.index += 1;
    }

    fn end(&mut self) -> Result<()> {
        match self.parse_whitespace() {
            Some(_) => Err(Error::TrailingCharacters),
            None => Ok(()),
        }
    }

    fn next_char(&mut self) -> Option<&u8> {
        if let Some(ch) = self.slice.get(self.index) {
            self.index += 1;
            return Some(ch);
        }
        None
    }

    fn set_is_trailing_parsing(&mut self) {
        self.is_trailing_parsing = true;
    }

    fn struct_size_hint(&self) -> Option<usize> {
        self.struct_size_hint
    }

    fn parse_ident(&mut self, ident: &[u8]) -> Result<()> {
        for c in ident {
            if Some(c) != self.next_char() {
                return Err(Error::ExpectedSomeIdent);
            }
        }

        Ok(())
    }

    fn parse_str(&mut self) -> Result<&'a str> {
        let start = self.index;
        if self.is_trailing_parsing {
            self.index = self.slice.len();
            str::from_utf8(&self.slice[start..]).map_err(|_| Error::InvalidUnicodeCodePoint)
        } else {
            loop {
                match self.peek() {
                    Some(b'"') => {
                        // Counts the number of backslashes in front of the current index.
                        //
                        // "some string with \\\" included."
                        //                  ^^^^^
                        //                  |||||
                        //       loop run:  4321|
                        //                      |
                        //                   `index`
                        //
                        // Since we only get in this code branch if we found a " starting the string and `index` is greater
                        // than the start position, we know the loop will end no later than this point.
                        let leading_backslashes = |index: usize| -> usize {
                            let mut count = 0;
                            loop {
                                if self.slice[index - count - 1] == b'\\' {
                                    count += 1;
                                } else {
                                    return count;
                                }
                            }
                        };

                        let is_escaped = leading_backslashes(self.index) % 2 == 1;
                        if is_escaped {
                            self.eat_char(); // just continue
                        } else {
                            let end = self.index;
                            self.eat_char();
                            return str::from_utf8(&self.slice[start..end])
                                .map_err(|_| Error::InvalidUnicodeCodePoint);
                        }
                    }
                    Some(_) => self.eat_char(),
                    None => {
                        return Err(Error::EofWhileParsingString);
                    }
                }
            }
        }
    }

    fn parse_bytes(&mut self) -> Result<&'a [u8]> {
        let start = self.index;
        loop {
            if self.is_trailing_parsing {
                self.index = self.slice.len();
                return Ok(&self.slice[start..]);
            } else if let Some(c) = self.peek() {
                if c == b',' && self.more_values_follow {
                    return Ok(&self.slice[start..self.index]);
                } else if (c as char).is_ascii() && c >= 32 {
                    self.eat_char();
                } else {
                    return Err(Error::EofWhileParsingString);
                }
            } else {
                return Ok(&self.slice[start..self.index]);
            }
        }
    }

    fn parse_at(&mut self) -> Result<Option<()>> {
        // match AT command identifier starting in known prefixes and ending in ':'
        if self
            .parse_whitespace()
            .map(|c| matches!(c, b'+' | b'#' | b'$' | b'&' | b'%'))
            == Some(true)
        {
            let index = self.index;
            loop {
                match self.peek() {
                    Some(b':') => {
                        self.eat_char();
                        self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;
                        return Ok(Some(()));
                    }
                    Some(_) => {
                        self.eat_char();
                    }
                    None => {
                        // Doesn't seem to be an AT command identifier. Reset index and continue
                        self.index = index;
                        break;
                    }
                }
            }
        }
        Ok(None)
    }

    /// Consumes all the whitespace characters and returns a peek into the next character
    fn parse_whitespace(&mut self) -> Option<u8> {
        loop {
            match self.peek() {
                Some(b' ' | b'\n' | b'\t' | b'\r') => {
                    self.eat_char();
                }
                other => {
                    return other;
                }
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.slice.get(self.index).copied()
    }
}

// NOTE(deserialize_*signed) we avoid parsing into u64 and then casting to a smaller integer, which
// is what upstream does, to avoid pulling in 64-bit compiler intrinsics, which waste a few KBs of
// Flash, when targeting non 64-bit architectures
macro_rules! deserialize_unsigned {
    ($self:ident, $visitor:ident, $uxx:ident, $visit_uxx:ident) => {{
        let peek = $self
            .parse_whitespace()
            .ok_or(Error::EofWhileParsingValue)?;

        match peek {
            b'-' => Err(Error::InvalidNumber),
            b'0'..=b'9' => {
                $self.eat_char();

                let mut number = (peek - b'0') as $uxx;
                loop {
                    match $self.peek() {
                        Some(c @ b'0'..=b'9') => {
                            $self.eat_char();
                            number = number
                                .checked_mul(10)
                                .ok_or(Error::InvalidNumber)?
                                .checked_add((c - b'0') as $uxx)
                                .ok_or(Error::InvalidNumber)?;
                        }
                        _ => return $visitor.$visit_uxx(number),
                    }
                }
            }
            _ => Err(Error::InvalidType),
        }
    }};
}

macro_rules! deserialize_signed {
    ($self:ident, $visitor:ident, $ixx:ident, $visit_ixx:ident) => {{
        let signed = match $self
            .parse_whitespace()
            .ok_or(Error::EofWhileParsingValue)?
        {
            b'-' => {
                $self.eat_char();
                true
            }
            _ => false,
        };

        match $self.peek().ok_or(Error::EofWhileParsingValue)? {
            c @ b'0'..=b'9' => {
                $self.eat_char();

                let mut number = (c - b'0') as $ixx * if signed { -1 } else { 1 };
                loop {
                    match $self.peek() {
                        Some(c @ b'0'..=b'9') => {
                            $self.eat_char();
                            number = number
                                .checked_mul(10)
                                .ok_or(Error::InvalidNumber)?
                                .checked_add((c - b'0') as $ixx * if signed { -1 } else { 1 })
                                .ok_or(Error::InvalidNumber)?;
                        }
                        _ => return $visitor.$visit_ixx(number),
                    }
                }
            }
            _ => return Err(Error::InvalidType),
        }
    }};
}

macro_rules! deserialize_fromstr {
    ($self:ident, $visitor:ident, $typ:ident, $visit_fn:ident, $pattern:expr) => {{
        let start = $self.index;
        loop {
            match $self.peek() {
                Some(c) if $pattern.iter().find(|&&d| d == c).is_some() => {
                    $self.eat_char();
                }
                Some(_) | None => {
                    // either found a character not in the pattern, or reached end of input
                    // in both cases, parse the accumulated string
                    let s = unsafe {
                        // already checked that it contains only ascii
                        str::from_utf8_unchecked(&$self.slice[start..$self.index])
                    };
                    let v = $typ::from_str(s).or(Err(Error::InvalidNumber))?;
                    return $visitor.$visit_fn(v);
                }
            }
        }
    }};
}

impl<'de> de::Deserializer<'de> for &mut Deserializer<'de> {
    type Error = Error;

    /// Unsupported. Can’t parse a value without knowing its expected type.
    fn deserialize_any<V>(self, _visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        unreachable!()
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        let peek = self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;
        match peek {
            b't' => {
                self.eat_char();
                self.parse_ident(b"rue")?;
                visitor.visit_bool(true)
            }
            b'f' => {
                self.eat_char();
                self.parse_ident(b"alse")?;
                visitor.visit_bool(false)
            }
            _ => Err(Error::InvalidType),
        }
    }

    fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_signed!(self, visitor, i8, visit_i8)
    }

    fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_signed!(self, visitor, i16, visit_i16)
    }

    fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_signed!(self, visitor, i32, visit_i32)
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_signed!(self, visitor, i64, visit_i64)
    }

    fn deserialize_i128<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_signed!(self, visitor, i128, visit_i128)
    }

    fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_unsigned!(self, visitor, u8, visit_u8)
    }

    fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_unsigned!(self, visitor, u16, visit_u16)
    }

    fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_unsigned!(self, visitor, u32, visit_u32)
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_unsigned!(self, visitor, u64, visit_u64)
    }

    fn deserialize_u128<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        deserialize_unsigned!(self, visitor, u128, visit_u128)
    }

    fn deserialize_f32<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;
        deserialize_fromstr!(self, visitor, f32, visit_f32, b"0123456789+-.eE")
    }

    fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;
        deserialize_fromstr!(self, visitor, f64, visit_f64, b"0123456789+-.eE")
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        let peek = self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;
        self.eat_char();
        visitor.visit_char(peek as char)
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        let peek = self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;

        match peek {
            b'"' => {
                self.eat_char();
                visitor.visit_borrowed_str(self.parse_str()?)
            }
            _ => {
                if (peek as char).is_ascii() && peek >= 32 {
                    visitor.visit_borrowed_bytes(self.parse_bytes()?)
                } else {
                    Err(Error::InvalidType)
                }
            }
        }
    }

    /// Supported only if alloc feature is enabled
    fn deserialize_string<V>(self, _visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        #[cfg(feature = "alloc")]
        {
            self.deserialize_str(_visitor)
        }
        #[cfg(not(feature = "alloc"))]
        {
            unreachable!()
        }
    }

    fn deserialize_bytes<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.parse_at()?;
        let idx = self.slice[self.index..]
            .iter()
            .position(|b| *b == b',')
            .unwrap_or(self.slice.len() - self.index);

        visitor
            .visit_borrowed_bytes(&self.slice[self.index..self.index + idx])
            .inspect(|_| {
                self.index += idx;
            })
    }

    /// Supported only if alloc feature is enabled
    fn deserialize_byte_buf<V>(self, _visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        #[cfg(feature = "alloc")]
        {
            self.deserialize_bytes(_visitor)
        }
        #[cfg(not(feature = "alloc"))]
        {
            unreachable!()
        }
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        match self.parse_whitespace() {
            Some(b'+' | b',') | None => visitor.visit_none(),
            Some(_) => visitor.visit_some(self),
        }
    }

    /// Unsupported. Use a more specific deserialize_* method
    fn deserialize_unit<V>(self, _visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        unreachable!()
    }

    /// Unsupported. Use a more specific deserialize_* method
    fn deserialize_unit_struct<V>(self, _name: &'static str, _visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        unreachable!()
    }

    fn deserialize_newtype_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.parse_at()?;
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        visitor.visit_seq(SeqAccess::new(self))
    }

    /// deserialize_tuple is (mis)used for parsing LengthDelimited types.
    /// They can only be used as the last param as we cannot yet communicate the length
    /// back to from the visitor to slice the slice.
    fn deserialize_tuple<V>(self, _len: usize, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        visitor
            .visit_borrowed_bytes(self.slice[self.index..].as_ref())
            .inspect(|_| {
                self.index = self.slice.len(); // Since we know it is the last param.
            })
    }

    /// Unsupported
    fn deserialize_tuple_struct<V>(
        self,
        _name: &'static str,
        _len: usize,
        _visitor: V,
    ) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        unreachable!()
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;
        visitor.visit_map(MapAccess::new(self))
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.parse_at()?;

        // Misuse EofWhileParsingObject here to indicate finished object in vec
        // cases. Don't start a new sequence if this is not the first, and we
        // have passed the last character in the buffer
        //
        // TODO: is there a better way of doing this?!
        if self.index == self.slice.len() && self.index > 0 {
            return Err(Error::EofWhileParsingObject);
        }
        self.struct_size_hint = Some(fields.len());
        let result = self.deserialize_seq(visitor);
        self.struct_size_hint = None;

        result
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.parse_whitespace().ok_or(Error::EofWhileParsingValue)?;
        visitor.visit_enum(VariantAccess::new(self))
    }

    fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        self.deserialize_str(visitor)
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value>
    where
        V: Visitor<'de>,
    {
        match self.parse_whitespace().ok_or(Error::EofWhileParsingValue)? {
            b'"' => self.deserialize_str(visitor),
            b',' | b'}' | b']' => Err(Error::ExpectedSomeValue),
            _ => loop {
                match self.peek() {
                    // The visitor is expected to be UnknownAny’s visitor, which
                    // implements visit_unit to return its unit Ok result.
                    Some(b',' | b'}' | b']') => break visitor.visit_unit(),
                    Some(_) => self.eat_char(),
                    None => break Err(Error::EofWhileParsingString),
                }
            },
        }
    }
}

impl de::Error for Error {
    #[cfg_attr(not(feature = "custom-error-messages"), allow(unused_variables))]
    fn custom<T>(msg: T) -> Self
    where
        T: fmt::Display,
    {
        #[cfg(not(feature = "custom-error-messages"))]
        {
            Self::CustomError
        }
        #[cfg(feature = "custom-error-messages")]
        {
            use core::fmt::Write;

            let mut string = heapless::String::new();
            write!(string, "{:.64}", msg).unwrap();
            Self::CustomErrorWithMessage(string)
        }
    }
}

impl de::StdError for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::EofWhileParsingObject => "EOF while parsing an object.",
                Self::EofWhileParsingString => "EOF while parsing a string.",
                Self::EofWhileParsingValue => "EOF while parsing an AT Command string.",
                Self::ExpectedSomeIdent => {
                    "Expected to parse either a `true`, `false`, or a \
                     `null`."
                }
                Self::ExpectedSomeValue => "Expected this character to start an AT Command string.",
                Self::InvalidNumber => "Invalid number.",
                Self::InvalidType => "Invalid type",
                Self::InvalidUnicodeCodePoint => "Invalid unicode code point.",
                Self::TrailingCharacters => {
                    "AT Command string has non-whitespace trailing characters after \
                     the \
                     value."
                }
                Self::CustomError =>
                    "AT Command string does not match deserializer\u{2019}s expected format.",
                #[cfg(feature = "custom-error-messages")]
                Self::CustomErrorWithMessage(msg) => msg.as_str(),
                _ => "Invalid AT Command string",
            }
        )
    }
}

/// Deserializes an instance of type `T` from bytes of AT Response text
pub fn from_slice<'a, T>(v: &'a [u8]) -> Result<T>
where
    T: de::Deserialize<'a>,
{
    fn _from_slice<'a, T>(v: &'a [u8]) -> Result<T>
    where
        T: de::Deserialize<'a>,
    {
        let mut de = Deserializer::new(v.trim_ascii());
        let value = de::Deserialize::deserialize(&mut de)?;
        de.end()?;
        Ok(value)
    }

    #[allow(clippy::map_identity)]
    _from_slice(v).map_err(|error| {
        #[cfg(feature = "log")]
        log::warn!(
            "Unable to deserialize the slice {:?} into the type {}. Error: {error}",
            str::from_utf8(v).unwrap_or("<~~ invalid UTF-8 ~~>"),
            core::any::type_name::<T>(),
        );

        error
    })
}

/// Deserializes an instance of type T from a string of AT Response text
pub fn from_str<'a, T>(s: &'a str) -> Result<T>
where
    T: de::Deserialize<'a>,
{
    from_slice(s.as_bytes())
}

#[cfg(all(test, feature = "heapless"))]
#[allow(clippy::upper_case_acronyms, clippy::approx_constant)]
mod tests {
    use super::length_delimited::LengthDelimited;
    use heapless::String;
    use heapless_bytes::Bytes;
    use serde_derive::Deserialize;

    #[derive(Debug, Clone, Deserialize, PartialEq)]
    struct CFG {
        p1: u8,
        p2: i16,
        p3: bool,
    }

    #[derive(Debug, Deserialize, PartialEq)]
    struct CFGOption {
        p1: u8,
        p2: i16,
        p3: Option<bool>,
    }

    #[derive(Debug, Deserialize, PartialEq)]
    struct OptionEmpty {
        p1: u8,
        p2: i16,
        p3: Option<bool>,
        p4: bool,
    }

    #[derive(Clone, Debug, Deserialize, PartialEq)]
    pub struct CCID {
        pub ccid: u128,
    }

    #[derive(Clone, Debug, PartialEq, Deserialize)]
    struct Handle(pub usize);

    #[derive(Clone, Debug, PartialEq, Deserialize)]
    struct CharHandle(pub char);

    #[test]
    fn simple_struct() {
        assert_eq!(
            crate::from_str("+CFG: 2,56,false"),
            Ok(CFG {
                p1: 2,
                p2: 56,
                p3: false
            })
        );
    }

    #[test]
    fn simple_struct_optionals() {
        assert_eq!(
            crate::from_str("+CFG: 2,56"),
            Ok(CFGOption {
                p1: 2,
                p2: 56,
                p3: None
            })
        );

        assert_eq!(
            crate::from_str("+CFG: 2,56,,true"),
            Ok(OptionEmpty {
                p1: 2,
                p2: 56,
                p3: None,
                p4: true
            })
        );

        assert_eq!(
            crate::from_str("+CFG: 2,56, true"),
            Ok(CFGOption {
                p1: 2,
                p2: 56,
                p3: Some(true)
            })
        );
        assert_eq!(
            crate::from_str("+CFG: 2,56,false"),
            Ok(CFGOption {
                p1: 2,
                p2: 56,
                p3: Some(false)
            })
        );
    }
    #[test]
    fn simple_string() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct StringTest {
            pub string: String<32>,
        }

        assert_eq!(
            crate::from_str("+CCID: \"89883030000005421166\""),
            Ok(StringTest {
                string: String::try_from("89883030000005421166").unwrap()
            })
        );
    }

    #[test]
    fn cgmi_string() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct CGMI {
            pub id: Bytes<32>,
        }

        let expectation = CGMI {
            id: Bytes::from(b"u-blox"),
        };

        assert_eq!(core::str::from_utf8(&expectation.id), Ok("u-blox"));
        assert_eq!(crate::from_slice(b"u-blox"), Ok(expectation));
    }

    #[test]
    fn u128_test() {
        assert_eq!(
            crate::from_str("+CCID: 89883030000005421166"),
            Ok(CCID {
                ccid: 89883030000005421166
            })
        );
    }

    #[test]
    fn char_test() {
        assert_eq!(crate::from_str("+CCID: B"), Ok(CharHandle('B')));
    }

    #[test]
    fn newtype_struct() {
        assert_eq!(crate::from_str("+CCID: 15"), Ok(Handle(15)));
    }

    #[test]
    fn char_vec_struct() {
        let res: Bytes<4> = crate::from_str("+CCID: IMP_").unwrap();
        assert_eq!(res, Bytes::<4>::from(b"IMP_"));

        assert_eq!(&res, b"IMP_");
    }

    #[test]
    fn trailing_cmgr_parsing() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct Message {
            state: String<256>,
            sender: String<256>,
            size: Option<usize>,
            date: String<256>,
            message: String<256>,
        }

        assert_eq!(
            crate::from_str(
                "+CMGR: \"REC UNREAD\",\"+48788899722\",12,\"23/11/21,13:31:39+04\"\r\nINFO,WWW\"\"a"
            ),
            Ok(Message {
                state: String::try_from("REC UNREAD").unwrap(),
                sender: String::try_from("+48788899722").unwrap(),
                size: Some(12),
                date: String::try_from("23/11/21,13:31:39+04").unwrap(),
                message: String::try_from("INFO,WWW\"\"a").unwrap(),
            })
        );
    }

    #[test]
    fn unquoted_string_fields() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct SecurityData {
            cert_type: String<2>,
            internal_name: String<200>,
            common_name: Option<String<100>>,
            expiration_date: Option<String<100>>,
        }

        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct Example {
            a: String<8>,
            b: String<8>,
            c: String<80>,
            d: String<4>,
        }

        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct Inner {
            s: String<8>,
        }

        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct Outer {
            inner: Inner,
            n: u8,
        }

        assert_eq!(
            crate::from_str("CA,\"MyRootCA\",\"IssuerRootCA\",\"2022/05/21 04:00:00\""),
            Ok(SecurityData {
                cert_type: String::try_from("CA").unwrap(),
                internal_name: String::try_from("MyRootCA").unwrap(),
                common_name: String::try_from("IssuerRootCA").ok(),
                expiration_date: String::try_from("2022/05/21 04:00:00").ok(),
            })
        );

        assert_eq!(
            crate::from_str("+USECMNG: CA,\"MyRootCA\""),
            Ok(SecurityData {
                cert_type: String::try_from("CA").unwrap(),
                internal_name: String::try_from("MyRootCA").unwrap(),
                common_name: None,
                expiration_date: None,
            })
        );

        assert_eq!(
            crate::from_str("+EXAMPLE: 42,-1,\"Test\",00F0"),
            Ok(Example {
                a: String::try_from("42").unwrap(),
                b: String::try_from("-1").unwrap(),
                c: String::try_from("Test").unwrap(),
                d: String::try_from("00F0").unwrap(),
            })
        );

        // The last field of a nested struct stops at the comma if the outer struct continues.
        assert_eq!(
            crate::from_str("+TEST: ab,7"),
            Ok(Outer {
                inner: Inner {
                    s: String::try_from("ab").unwrap(),
                },
                n: 7,
            })
        );

        // A value that does not fit is still an error.
        assert!(crate::from_str::<SecurityData>("CAB,\"MyRootCA\"").is_err());
    }

    #[test]
    fn unquoted_string_last_field() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct Single {
            s: String<16>,
        }

        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct Last {
            n: u8,
            s: String<16>,
        }

        // An unquoted string that is the last value still takes the rest of the line.
        assert_eq!(
            crate::from_str("+TEST: a,b,c"),
            Ok(Single {
                s: String::try_from("a,b,c").unwrap(),
            })
        );

        assert_eq!(
            crate::from_str("+TEST: 1,a,b"),
            Ok(Last {
                n: 1,
                s: String::try_from("a,b").unwrap(),
            })
        );

        assert_eq!(
            crate::from_str("+TEST: 1,a,b"),
            Ok(heapless::Vec::<Last, 4>::from_slice(&[Last {
                n: 1,
                s: String::try_from("a,b").unwrap(),
            }])
            .unwrap())
        );
    }

    #[test]
    fn length_delimited() {
        #[derive(Clone, Debug, Deserialize)]
        pub struct PayloadResponse {
            pub ctx: u8, // Some other params
            pub id: i8,  // Some other params
            pub payload: LengthDelimited<32>,
        }

        let res: PayloadResponse = crate::from_slice(b"1,-1,9,\"ABCD,1234\"").unwrap();
        assert_eq!(res.ctx, 1);
        assert_eq!(res.id, -1);
        assert_eq!(res.payload.len, 9);
        assert_eq!(res.payload.bytes, Bytes::<32>::from(b"ABCD,1234"));
    }

    #[test]
    fn length_delimited_no_quotes() {
        #[derive(Clone, Debug, Deserialize)]
        pub struct PayloadResponse {
            pub ctx: u8, // Some other params
            pub id: i8,  // Some other params
            pub payload: LengthDelimited<32>,
        }

        let res: PayloadResponse = crate::from_slice(b"1,-1,9,ABCD,1234").unwrap();
        assert_eq!(res.ctx, 1);
        assert_eq!(res.id, -1);
        assert_eq!(res.payload.len, 9);
        assert_eq!(res.payload.bytes, Bytes::<32>::from(b"ABCD,1234"));
    }

    #[test]
    fn length_delimited_line_break() {
        #[derive(Clone, Debug, Deserialize)]
        pub struct PayloadResponse {
            pub ctx: u8, // Some other params
            pub id: i8,  // Some other params
            pub payload: LengthDelimited<32, 2>,
        }

        let res: PayloadResponse = crate::from_slice(b"1,-1,9\r\nABCD,1234").unwrap();
        assert_eq!(res.ctx, 1);
        assert_eq!(res.id, -1);
        assert_eq!(res.payload.len, 9);
        assert_eq!(res.payload.bytes, Bytes::<32>::from(b"ABCD,1234"));
    }

    #[test]
    fn length_delimited_json() {
        #[derive(Clone, Debug, Deserialize)]
        pub struct PayloadResponse {
            pub ctx: u8, // Some other params
            pub id: i8,  // Some other params
            pub payload: LengthDelimited<32>,
        }
        let res: PayloadResponse =
            crate::from_slice(b"1,-2,28,\"{\"cmd\": \"blink\", \"pin\": \"2\"}\"").unwrap();
        assert_eq!(res.ctx, 1);
        assert_eq!(res.id, -2);
        assert_eq!(res.payload.len, 28);
        assert_eq!(
            res.payload.bytes,
            Bytes::<32>::from(b"{\"cmd\": \"blink\", \"pin\": \"2\"}")
        );
    }

    #[test]
    fn f32_basic_numbers() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct F32Test {
            pub value: f32,
        }

        assert_eq!(crate::from_str("+TEST: 42"), Ok(F32Test { value: 42.0 }));

        assert_eq!(crate::from_str("+TEST: -42"), Ok(F32Test { value: -42.0 }));

        assert_eq!(crate::from_str("+TEST: 0"), Ok(F32Test { value: 0.0 }));

        assert_eq!(crate::from_str("+TEST: 3.14"), Ok(F32Test { value: 3.14 }));

        assert_eq!(
            crate::from_str("+TEST: -2.718"),
            Ok(F32Test { value: -2.718 })
        );
    }

    #[test]
    fn f32_scientific_notation() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct F32Test {
            pub value: f32,
        }

        assert_eq!(
            crate::from_str("+TEST: 1.23e4"),
            Ok(F32Test { value: 1.23e4 })
        );

        assert_eq!(
            crate::from_str("+TEST: 1.23E4"),
            Ok(F32Test { value: 1.23E4 })
        );

        assert_eq!(
            crate::from_str("+TEST: 1.23e-4"),
            Ok(F32Test { value: 1.23e-4 })
        );

        assert_eq!(
            crate::from_str("+TEST: 1.23e+4"),
            Ok(F32Test { value: 1.23e+4 })
        );

        assert_eq!(
            crate::from_str("+TEST: -1.23e4"),
            Ok(F32Test { value: -1.23e4 })
        );
    }

    #[test]
    fn f64_basic_numbers() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct F64Test {
            pub value: f64,
        }

        assert_eq!(crate::from_str("+TEST: 42"), Ok(F64Test { value: 42.0 }));

        assert_eq!(crate::from_str("+TEST: -42"), Ok(F64Test { value: -42.0 }));

        assert_eq!(crate::from_str("+TEST: 0"), Ok(F64Test { value: 0.0 }));

        assert_eq!(
            crate::from_str("+TEST: 3.141592653589793"),
            Ok(F64Test {
                value: 3.141592653589793
            })
        );

        assert_eq!(
            crate::from_str("+TEST: -2.718281828459045"),
            Ok(F64Test {
                value: -2.718281828459045
            })
        );
    }

    #[test]
    fn f64_scientific_notation() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct F64Test {
            pub value: f64,
        }

        assert_eq!(
            crate::from_str("+TEST: 1.23456789e15"),
            Ok(F64Test {
                value: 1.23456789e15
            })
        );

        assert_eq!(
            crate::from_str("+TEST: 1.23456789E15"),
            Ok(F64Test {
                value: 1.23456789E15
            })
        );

        assert_eq!(
            crate::from_str("+TEST: 1.23456789e-15"),
            Ok(F64Test {
                value: 1.23456789e-15
            })
        );

        assert_eq!(
            crate::from_str("+TEST: 1.23456789e+15"),
            Ok(F64Test {
                value: 1.23456789e+15
            })
        );

        assert_eq!(
            crate::from_str("+TEST: -1.23456789e15"),
            Ok(F64Test {
                value: -1.23456789e15
            })
        );
    }

    #[test]
    fn float_edge_cases() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct F32Test {
            pub value: f32,
        }

        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct F64Test {
            pub value: f64,
        }

        assert_eq!(crate::from_str("+TEST: .5"), Ok(F32Test { value: 0.5 }));

        assert_eq!(crate::from_str("+TEST: -.5"), Ok(F32Test { value: -0.5 }));

        assert_eq!(crate::from_str("+TEST: 42."), Ok(F32Test { value: 42.0 }));

        assert_eq!(
            crate::from_str("+TEST: 1e-10"),
            Ok(F64Test { value: 1e-10 })
        );

        assert_eq!(crate::from_str("+TEST: 1e10"), Ok(F64Test { value: 1e10 }));
    }

    #[test]
    fn float_in_struct_with_multiple_fields() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct MixedTest {
            pub id: u8,
            pub temperature: f32,
            pub pressure: f64,
            pub active: bool,
        }

        assert_eq!(
            crate::from_str("+SENSOR: 1,23.5,-1.013e5,true"),
            Ok(MixedTest {
                id: 1,
                temperature: 23.5,
                pressure: -1.013e5,
                active: true,
            })
        );
    }

    #[test]
    fn float_with_whitespace() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct F32Test {
            pub value: f32,
        }
        assert_eq!(
            crate::from_str("+TEST:   3.14"),
            Ok(F32Test { value: 3.14 })
        );

        assert_eq!(
            crate::from_str("+TEST: \t\n 2.718 "),
            Ok(F32Test { value: 2.718 })
        );
    }

    #[test]
    fn qgpsloc() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct GpsLocation {
            pub utc: Option<f64>,
            pub latitude: Option<f64>,
            pub longitude: Option<f64>,
            pub hdop: Option<f32>,
            pub altitude: Option<f32>,
            pub fix: Option<i16>,
            pub course_over_ground: Option<f32>,
            pub speed_km: Option<f32>,
            pub speed_knots: Option<f32>,
            pub date: Option<i32>,
            pub nsat: Option<i8>,
        }

        let res = crate::from_str(
            "+QGPSLOC: 000040.000,30.28653,120.03266,1.2,84.1,3,0.00,0.0,0.0,240725,07",
        );

        assert_eq!(
            res,
            Ok(GpsLocation {
                utc: Some(40.0),
                latitude: Some(30.28653),
                longitude: Some(120.03266),
                hdop: Some(1.2),
                altitude: Some(84.1),
                fix: Some(3),
                course_over_ground: Some(0.0),
                speed_km: Some(0.0),
                speed_knots: Some(0.0),
                date: Some(240725),
                nsat: Some(7),
            })
        );

        let res = crate::from_str("+QGPSLOC: , , , , , , , , , ,");

        assert_eq!(
            res,
            Ok(GpsLocation {
                utc: None,
                latitude: None,
                longitude: None,
                hdop: None,
                altitude: None,
                fix: None,
                course_over_ground: None,
                speed_km: None,
                speed_knots: None,
                date: None,
                nsat: None,
            })
        );
    }

    #[test]
    fn gpsant() {
        #[derive(Clone, Debug, Deserialize, PartialEq)]
        pub struct GpsAntenna {
            pub ant_type: u8,
        }

        let res = crate::from_str("$GPSAT: 1");

        assert_eq!(res, Ok(GpsAntenna { ant_type: 1 }));
    }
}
