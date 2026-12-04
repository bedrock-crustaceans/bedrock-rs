//! The writer: a typed value to JSON, through [`ToJson`] and one [`Writer`].
//!
//! A type writes itself as a stream of events on the writer: an object opened, a member key,
//! a scalar, the object closed. The writer keeps what every backend shares (where it is, for
//! the path of a refusal; how deep it is, for the nesting limit; whether the events make one
//! JSON value) and hands each event to its backend:
//!
//! - text ([`Writer::text`]): the layout of a [`WriteStyle`], the escapes of a string, the
//!   spelling of a number;
//! - value ([`Writer::value`]): the `Value` that parsing the text backend's output gives,
//!   numbers with the same int / real tag, so a writer that needs the tree (to merge members
//!   into it, to look at it before it writes) has no text to write and read back.
//!
//! The settings ([`Writing`]) say what a type leaves open (the form of an `f32`) and what a
//! caller refuses; an impl reads them with [`Writer::writing`].
//!
//! A failure is an [`EncodeError`] at the path the writer is at. After one the writer's output
//! is unspecified; the entry points ([`write_text`], [`to_text`], [`to_text_with`], [`to_value`]) give nothing
//! of it back, and [`write_text`] appends nothing to its buffer.

mod leaves;
mod members;
mod number;
mod text;
mod tree;
mod writing;

pub use leaves::JsonKey;
pub use members::{Members, ToJsonMembers};
pub use text::write_escaped;
pub use writing::{Floats, Unknowns, Writing};

use crate::{EncodeError, JsonPath, MAX_JSON_DEPTH, Unrepresentable, Value, WriteStyle};
pub(crate) use number::shortest_f64;
use text::Text;
use tree::Tree;

/// A type that writes itself as JSON.
///
/// The impl writes exactly one value at the writer's position: a scalar, or an object or an
/// array it opens and closes. A member or element below it is written with
/// [`Writer::write`] (or [`Writer::member`]), which gives the walk the stack its depth may take.
/// The trait is object-safe: `&dyn ToJson` writes as the value behind it.
pub trait ToJson {
    /// Writes the value at the position of `w`.
    ///
    /// # Errors
    ///
    /// `EncodeError::NotRepresentable` at the path of the first part of the value with no
    /// JSON form: a float that is not finite, a value nested past `MAX_JSON_DEPTH`, a part the
    /// writer's settings refuse, or events that make no JSON value.
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError>;
}

/// The writer of a typed value: the position and depth every backend shares, and one backend
/// (text or `Value`). See [`write_text`] and [`to_value`].
#[derive(Debug)]
pub struct Writer {
    writing: Writing,
    /// The open objects and arrays, outermost first.
    frames: Vec<Frame>,
    /// Whether the root value has begun.
    started: bool,
    /// The frame depth below which [`Writer::write`] runs on the stack it is on: a stack
    /// check made at one depth covers the [`STACK_SEGMENT`] levels below it.
    stack_until: usize,
    backend: Backend,
}

/// The levels of open objects and arrays one stack check of [`Writer::write`] covers. The
/// stack asked for is [`stack::to_stay`](crate::stack::to_stay) of them, whose base already
/// holds the levels a type has of its own above the first object, so a value that opens no
/// container between two checks runs within it as well.
const STACK_SEGMENT: usize = 16;

/// One open object or array.
#[derive(Debug)]
struct Frame {
    /// An object (`{}`) or an array (`[]`).
    object: bool,
    /// Members (elements) begun so far.
    count: usize,
    /// The key of the member being written (an object's); kept as a buffer between members.
    key: String,
    /// An object's key is written and its value is not begun.
    pending: bool,
}

/// What the events become.
#[derive(Debug)]
enum Backend {
    Text(Text),
    Value(Tree),
}

/// Calls `$method` with `$args` on the backend of `$self`.
macro_rules! emit {
    ($self:ident.$method:ident($($arg:expr),*)) => {
        match &mut $self.backend {
            Backend::Text(text) => text.$method($($arg),*),
            Backend::Value(tree) => tree.$method($($arg),*),
        }
    };
}

impl Writer {
    /// A writer of JSON text laid out by `style`.
    pub fn text(style: WriteStyle, writing: Writing) -> Self {
        Self::with(Backend::Text(Text::new(Vec::new(), style)), writing)
    }

    /// A writer of the `Value` that parsing the text of [`Writer::text`] gives.
    pub fn value(writing: Writing) -> Self {
        Self::with(Backend::Value(Tree::default()), writing)
    }

    fn with(backend: Backend, writing: Writing) -> Self {
        Self {
            writing,
            frames: Vec::new(),
            started: false,
            stack_until: 0,
            backend,
        }
    }

    /// The settings the writer writes by.
    pub fn writing(&self) -> Writing {
        self.writing
    }

    /// The text written, with the style's trailing newline.
    ///
    /// # Errors
    ///
    /// `Unrepresentable::Unsupported` at the root when the events made no complete value (an
    /// object left open, nothing written), or when the writer is a value writer.
    pub fn into_text(self) -> Result<Vec<u8>, EncodeError> {
        self.complete()?;
        match self.backend {
            Backend::Text(text) => Ok(text.finish()),
            Backend::Value(_) => Err(unsupported_at_root()),
        }
    }

    /// The value written.
    ///
    /// # Errors
    ///
    /// As [`Writer::into_text`], for a text writer or events that made no complete value.
    pub fn into_value(self) -> Result<Value, EncodeError> {
        self.complete()?;
        match self.backend {
            Backend::Value(tree) => tree.finish().ok_or_else(unsupported_at_root),
            Backend::Text(_) => Err(unsupported_at_root()),
        }
    }

    fn complete(&self) -> Result<(), EncodeError> {
        if self.started && self.frames.is_empty() {
            Ok(())
        } else {
            Err(unsupported_at_root())
        }
    }

    /// Where the writer is: the key of each open object's member and the index of each open
    /// array's element, outermost first.
    pub fn path(&self) -> JsonPath {
        self.path_of(false)
    }

    /// Where the value about to be written goes: [`Writer::path`], but the innermost open
    /// array's next element is counted as begun. The path an error about that value is at.
    pub fn value_path(&self) -> JsonPath {
        self.path_of(true)
    }

    fn path_of(&self, next: bool) -> JsonPath {
        let mut path = JsonPath::new();
        let innermost = self.frames.len().saturating_sub(1);
        for (depth, frame) in self.frames.iter().enumerate() {
            if frame.object {
                if frame.count > 0 {
                    path.push(&frame.key);
                }
            } else if next && depth == innermost {
                path.push_index(frame.count);
            } else if frame.count > 0 {
                path.push_index(frame.count - 1);
            }
        }
        path
    }

    /// The refusal of the value about to be written at the writer's position, as `what`: the
    /// error at [`Writer::value_path`].
    ///
    /// The writer is dead after an error: what it holds is no document, and what a caller does
    /// with it is nothing but drop it.
    #[must_use]
    pub fn refuse(&self, what: Unrepresentable) -> EncodeError {
        EncodeError::not_representable(self.value_path(), what)
    }

    /// Writes `value` at the writer's position, with the stack its depth may take: on the
    /// thread's own where enough is left, else on one made for it ([`stack`](crate::stack)).
    ///
    /// # Errors
    ///
    /// The error of `value`'s [`ToJson::write_to`].
    pub fn write<T: ToJson + ?Sized>(&mut self, value: &T) -> Result<(), EncodeError> {
        if self.frames.len() < self.stack_until {
            return value.write_to(self);
        }
        // One check serves the next `STACK_SEGMENT` levels of open values: a scalar, or a
        // value inside the segment, pays a comparison and nothing else.
        let outer = std::mem::replace(&mut self.stack_until, self.frames.len() + STACK_SEGMENT);
        let written = crate::stack::with_stack_for(STACK_SEGMENT, || value.write_to(self));
        self.stack_until = outer;
        written
    }

    /// Writes the member `key` of the open object, of the value `value`.
    ///
    /// # Errors
    ///
    /// As [`Writer::key`] and [`Writer::write`].
    pub fn member<T: ToJson + ?Sized>(&mut self, key: &str, value: &T) -> Result<(), EncodeError> {
        self.key(key)?;
        self.write(value)
    }

    /// Writes the member `key` when `value` holds one and leaves it out when it is `None`: an
    /// absent named member is no `null` (a `None` elsewhere, an element or a map's value, is).
    ///
    /// # Errors
    ///
    /// As [`Writer::member`].
    pub fn member_opt<T: ToJson>(
        &mut self,
        key: &str,
        value: &Option<T>,
    ) -> Result<(), EncodeError> {
        match value {
            Some(value) => self.member(key, value),
            None => Ok(()),
        }
    }

    /// Begins a value at the writer's position: an array's next element, the value of the
    /// open object's key, or the root.
    fn begin_value(&mut self) -> Result<(), EncodeError> {
        match self.frames.last_mut() {
            None if self.started => Err(self.refuse(Unrepresentable::Unsupported)),
            None => {
                self.started = true;
                Ok(())
            }
            Some(frame) if frame.object => {
                if frame.pending {
                    frame.pending = false;
                    Ok(())
                } else {
                    // A value in an object without its key.
                    Err(self.refuse(Unrepresentable::Unsupported))
                }
            }
            Some(frame) => {
                frame.count += 1;
                let (count, depth) = (frame.count, self.frames.len());
                emit!(self.element(count, depth));
                Ok(())
            }
        }
    }

    /// Opens an object at the writer's position; its members follow as [`Writer::key`] and a
    /// value each, then [`Writer::end_object`].
    ///
    /// # Errors
    ///
    /// `Unrepresentable::TooDeep` where the object would nest deeper than `MAX_JSON_DEPTH`: no
    /// reader of the crate family reads such a text. `Unsupported` where no value may begin.
    pub fn begin_object(&mut self) -> Result<(), EncodeError> {
        self.open(true)
    }

    /// Opens an array at the writer's position; its elements follow as a value each, then
    /// [`Writer::end_array`].
    ///
    /// # Errors
    ///
    /// As [`Writer::begin_object`].
    pub fn begin_array(&mut self) -> Result<(), EncodeError> {
        self.open(false)
    }

    fn open(&mut self, object: bool) -> Result<(), EncodeError> {
        if self.frames.len() >= MAX_JSON_DEPTH {
            return Err(self.refuse(Unrepresentable::TooDeep));
        }
        self.begin_value()?;
        emit!(self.open(object));
        self.frames.push(Frame {
            object,
            count: 0,
            key: String::new(),
            pending: false,
        });
        Ok(())
    }

    /// Writes the key of the open object's next member; its value follows.
    ///
    /// # Errors
    ///
    /// `Unsupported` where no object is open, or the last key has no value yet.
    pub fn key(&mut self, key: &str) -> Result<(), EncodeError> {
        let Some(frame) = self
            .frames
            .last_mut()
            .filter(|frame| frame.object && !frame.pending)
        else {
            return Err(self.refuse(Unrepresentable::Unsupported));
        };
        frame.count += 1;
        frame.pending = true;
        frame.key.clear();
        frame.key.push_str(key);
        let (count, depth) = (frame.count, self.frames.len());
        emit!(self.key(key, count, depth));
        Ok(())
    }

    /// Closes the open object.
    ///
    /// # Errors
    ///
    /// `Unsupported` where the innermost open value is no object, or its last key has no value.
    pub fn end_object(&mut self) -> Result<(), EncodeError> {
        self.close(true)
    }

    /// Closes the open array.
    ///
    /// # Errors
    ///
    /// `Unsupported` where the innermost open value is no array.
    pub fn end_array(&mut self) -> Result<(), EncodeError> {
        self.close(false)
    }

    fn close(&mut self, object: bool) -> Result<(), EncodeError> {
        match self.frames.last() {
            Some(frame) if frame.object == object && !frame.pending => {}
            _ => return Err(self.refuse(Unrepresentable::Unsupported)),
        }
        let frame = self.frames.pop().ok_or_else(unsupported_at_root)?;
        let depth = self.frames.len();
        let key = self.frames.last().filter(|parent| parent.object);
        let key = key.map(|parent| parent.key.as_str());
        emit!(self.close(object, frame.count, depth, key));
        Ok(())
    }

    /// The scalar `scalar` at the writer's position: the backend's spelling of it, after the
    /// value is begun.
    fn scalar(&mut self, scalar: &Scalar<'_>) -> Result<(), EncodeError> {
        self.begin_value()?;
        let key = self.frames.last().filter(|frame| frame.object);
        let key = key.map(|frame| frame.key.as_str());
        emit!(self.scalar(scalar, key));
        Ok(())
    }

    /// Writes `null`.
    ///
    /// # Errors
    ///
    /// `Unsupported` where no value may begin (a second root, a value without its key).
    pub fn null(&mut self) -> Result<(), EncodeError> {
        self.scalar(&Scalar::Null)
    }

    /// Writes a bool.
    ///
    /// # Errors
    ///
    /// As [`Writer::null`].
    pub fn bool(&mut self, value: bool) -> Result<(), EncodeError> {
        self.scalar(&Scalar::Bool(value))
    }

    /// Writes a string, escaped as RFC 8259 asks ([`write_escaped`]).
    ///
    /// # Errors
    ///
    /// As [`Writer::null`].
    pub fn str(&mut self, value: &str) -> Result<(), EncodeError> {
        self.scalar(&Scalar::Str(value))
    }

    /// Writes an integer.
    ///
    /// # Errors
    ///
    /// As [`Writer::null`].
    pub fn i64(&mut self, value: i64) -> Result<(), EncodeError> {
        self.scalar(&Scalar::I64(value))
    }

    /// Writes an unsigned integer.
    ///
    /// # Errors
    ///
    /// As [`Writer::null`].
    pub fn u64(&mut self, value: u64) -> Result<(), EncodeError> {
        self.scalar(&Scalar::U64(value))
    }

    /// Writes a 128-bit integer by its digits. A reader of the crate family reads one past 64
    /// bits as the double it spells, so the value backend holds that double.
    ///
    /// # Errors
    ///
    /// As [`Writer::null`].
    pub fn i128(&mut self, value: i128) -> Result<(), EncodeError> {
        match (i64::try_from(value), u64::try_from(value)) {
            (Ok(value), _) => self.i64(value),
            (_, Ok(value)) => self.u64(value),
            #[allow(
                clippy::cast_precision_loss,
                reason = "the double its digits read as, rounded as a reader rounds them"
            )]
            _ => self.scalar(&Scalar::Wide(value.to_string(), value as f64)),
        }
    }

    /// Writes an unsigned 128-bit integer, as [`Writer::i128`].
    ///
    /// # Errors
    ///
    /// As [`Writer::null`].
    pub fn u128(&mut self, value: u128) -> Result<(), EncodeError> {
        match u64::try_from(value) {
            Ok(value) => self.u64(value),
            #[allow(
                clippy::cast_precision_loss,
                reason = "the double its digits read as, rounded as a reader rounds them"
            )]
            Err(_) => self.scalar(&Scalar::Wide(value.to_string(), value as f64)),
        }
    }

    /// Writes an `f32` at its own width, by the writing's float rule ([`Floats`]): the
    /// shortest decimal that reads back as the same `f32` (`0.1`, never the widened
    /// `0.10000000149011612`).
    ///
    /// # Errors
    ///
    /// `NaN`, `Infinity` or `NegativeInfinity` for a float JSON does not spell; as
    /// [`Writer::null`].
    pub fn f32(&mut self, value: f32) -> Result<(), EncodeError> {
        self.f32_with(value, self.writing.floats)
    }

    /// Writes an `f32` by the float rule `floats`, whatever the writing's: a type whose
    /// numbers have a form of their own (a Molang constant's real token is always a real).
    ///
    /// # Errors
    ///
    /// As [`Writer::f32`].
    pub fn f32_with(&mut self, value: f32, floats: Floats) -> Result<(), EncodeError> {
        if let Some(what) = Unrepresentable::of_float(f64::from(value)) {
            return Err(self.refuse(what));
        }
        self.scalar(&number::of_f32(value, floats))
    }

    /// Writes an `f64` as a real, in the shortest form that reads back as the same `f64`.
    ///
    /// # Errors
    ///
    /// As [`Writer::f32`].
    pub fn f64(&mut self, value: f64) -> Result<(), EncodeError> {
        if let Some(what) = Unrepresentable::of_float(value) {
            return Err(self.refuse(what));
        }
        self.scalar(&Scalar::F64(value))
    }

    /// Writes a real by [`Writing::COMPACT`]: a whole one within 64 bits as the integer of its
    /// range nearest to it (the edges `±2^63` and `2^64` as `i64::MIN`, `i64::MAX` and
    /// `u64::MAX`), another finite real in full, a real that is not finite as `null`.
    ///
    /// # Errors
    ///
    /// As [`Writer::null`].
    pub(crate) fn expanded_real(&mut self, real: f64) -> Result<(), EncodeError> {
        /// 2^63 and 2^64, exact as `f64`.
        const I64_EDGE: f64 = 9_223_372_036_854_775_808.0;
        const U64_EDGE: f64 = 18_446_744_073_709_551_616.0;
        let whole = real.fract() == 0.0;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "saturating at the edge is the rule"
        )]
        if !real.is_finite() {
            self.null()
        } else if whole && (-I64_EDGE..=I64_EDGE).contains(&real) {
            self.i64(real as i64)
        } else if whole && (0.0..=U64_EDGE).contains(&real) {
            self.u64(real as u64)
        } else {
            self.scalar(&Scalar::Wide(real.to_string(), real))
        }
    }
}

/// The refusal of events that made no complete value.
fn unsupported_at_root() -> EncodeError {
    EncodeError::unsupported(JsonPath::new())
}

/// A scalar as the backends take it, its number spelled once for both.
#[derive(Debug)]
enum Scalar<'s> {
    Null,
    Bool(bool),
    Str(&'s str),
    I64(i64),
    U64(u64),
    /// An integer past 64 bits: its digits, and the `f64` a reader reads them as.
    Wide(String, f64),
    /// A real with the text it is written as: the shortest decimal of an `f32`, and the
    /// `f64` that text reads as.
    Real(number::Digits, f64),
    /// A real written in the shortest form of the `f64` itself.
    F64(f64),
}

/// Writes `value` as JSON text in `style` by `writing`, appended to `out`. On failure nothing
/// is appended to `out`.
///
/// # Errors
///
/// The error of `value`'s [`ToJson::write_to`], or `Unsupported` at the root for events that
/// made no complete value.
pub fn write_text<T: ToJson + ?Sized>(
    value: &T,
    out: &mut Vec<u8>,
    style: WriteStyle,
    writing: Writing,
) -> Result<(), EncodeError> {
    // An empty buffer is written into, a full one is appended to once the text is whole.
    let reuse = out.is_empty();
    let buffer = if reuse {
        std::mem::take(out)
    } else {
        Vec::new()
    };
    let mut w = Writer::with(Backend::Text(Text::new(buffer, style)), writing);
    w.write(value)?;
    let text = w.into_text()?;
    if reuse {
        *out = text;
    } else {
        out.extend_from_slice(&text);
    }
    Ok(())
}

/// [`write_text`] into a string, in the default style (two spaces, a trailing newline) and
/// [`Writing::REAL`]: the text a document is written as.
///
/// # Errors
///
/// As [`write_text`].
pub fn to_text<T: ToJson + ?Sized>(value: &T) -> Result<String, EncodeError> {
    to_text_with(value, WriteStyle::default(), Writing::REAL)
}

/// [`write_text`] into a string, in `style` by `writing`.
///
/// # Errors
///
/// As [`write_text`].
pub fn to_text_with<T: ToJson + ?Sized>(
    value: &T,
    style: WriteStyle,
    writing: Writing,
) -> Result<String, EncodeError> {
    let mut out = Vec::new();
    write_text(value, &mut out, style, writing)?;
    // Every byte written is a `str`'s or ASCII.
    String::from_utf8(out).map_err(|_| unsupported_at_root())
}

/// `value` as the `Value` that parsing its [`to_text`] gives.
///
/// # Errors
///
/// As [`write_text`].
pub fn to_value<T: ToJson + ?Sized>(value: &T, writing: Writing) -> Result<Value, EncodeError> {
    let mut w = Writer::value(writing);
    w.write(value)?;
    w.into_value()
}

/// `value` on one line, in the spelling of [`Writing::COMPACT`]: no white space, an integral
/// real as an integer, another real written out in full, a real that is not finite `null`. A
/// string escapes as every writer's does.
///
/// This is not [`to_text`] of a `Value`, and differs on purpose: that writer spells a real by
/// the shortest decimal that reads back (`1.0`, `1e300`) and refuses a number no JSON text
/// spells, where this one spells a real the way the callers' fixtures and pins hold it.
///
/// # Errors
///
/// `EncodeError::NotRepresentable` when `value` is nested past `MAX_JSON_DEPTH`
/// ([`Unrepresentable::TooDeep`], at the array or object past the limit).
pub fn compact_text(value: &Value) -> Result<String, EncodeError> {
    to_text_with(value, WriteStyle::COMPACT, Writing::COMPACT)
}

/// The writer of a value no document holds: refused at the writer's path as unsupported. A
/// field or a type names it in `#[schema(write_with = refused)]`, so a write that reaches the
/// value fails instead of writing what its fields hold (a read's scratch value, a cache).
///
/// # Errors
///
/// Always: [`Unrepresentable::Unsupported`] at the writer's path.
pub fn refused<T: ?Sized>(_value: &T, w: &mut Writer) -> Result<(), EncodeError> {
    Err(w.refuse(Unrepresentable::Unsupported))
}

#[cfg(test)]
mod tests;
