//! The value backend: the events build the `Value` that parsing the text backend's output
//! gives.

use super::Scalar;
use crate::{Object, Value};

/// The open objects and arrays of the value being built, and the root once it is done.
#[derive(Debug, Default)]
pub(super) struct Tree {
    open: Vec<Open>,
    root: Option<Value>,
}

/// An open object or array.
#[derive(Debug)]
enum Open {
    Object(Object),
    Array(Vec<Value>),
}

impl Tree {
    /// Nothing to do: the element is placed when it is done.
    #[allow(
        clippy::unused_self,
        reason = "the text backend's event, which this one ignores"
    )]
    pub(super) fn element(&mut self, _count: usize, _depth: usize) {}

    pub(super) fn open(&mut self, object: bool) {
        self.open.push(if object {
            Open::Object(Object::new())
        } else {
            Open::Array(Vec::new())
        });
    }

    /// Nothing to do: the writer keeps the key, and hands it over with the member's value.
    #[allow(
        clippy::unused_self,
        reason = "the text backend's event, which this one ignores"
    )]
    pub(super) fn key(&mut self, _key: &str, _count: usize, _depth: usize) {}

    pub(super) fn close(&mut self, _object: bool, _count: usize, _depth: usize, key: Option<&str>) {
        let value = match self.open.pop() {
            Some(Open::Object(object)) => Value::Object(object),
            Some(Open::Array(array)) => Value::Array(array),
            None => return,
        };
        self.place(value, key);
    }

    pub(super) fn scalar(&mut self, scalar: &Scalar<'_>, key: Option<&str>) {
        let value = match *scalar {
            Scalar::Null => Value::NULL,
            Scalar::Bool(flag) => Value::from(flag),
            Scalar::Str(text) => Value::from(text),
            Scalar::I64(n) => Value::from(n),
            Scalar::U64(n) => Value::from(n),
            Scalar::Wide(_, read) | Scalar::Real(_, read) => Value::from(read),
            Scalar::F64(x) => Value::from(x),
        };
        self.place(value, key);
    }

    /// Puts a finished value where the writer is: the open object's member `key`, the open
    /// array's next element, or the root. A key written twice keeps the last value, in the
    /// first one's place.
    fn place(&mut self, value: Value, key: Option<&str>) {
        match self.open.last_mut() {
            Some(Open::Object(object)) => {
                object.insert(key.unwrap_or_default(), value);
            }
            Some(Open::Array(array)) => array.push(value),
            None => self.root = Some(value),
        }
    }

    pub(super) fn finish(self) -> Option<Value> {
        self.root
    }
}
