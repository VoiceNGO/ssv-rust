use crate::{
    error::Error,
    types::{FieldType, Value},
};

/// Implemented by structs that can be deserialized from an SSV row.
/// Use `#[derive(FromRow)]` to generate this automatically.
pub trait FromRow: Sized {
    fn from_row(fields: &[(&str, Value)]) -> Result<Self, Error>;
}

/// Implemented by structs that can be serialized to an SSV row.
/// Use `#[derive(ToRow)]` to generate this automatically.
pub trait ToRow {
    fn ssv_header() -> Vec<(&'static str, FieldType)>;
    fn to_row(&self) -> Vec<Value>;
}

/// Mapping between a Rust type and its SSV representation.
/// Implemented for all supported primitive and composite types.
pub trait SsvType: Sized {
    fn ssv_type() -> FieldType;
    fn to_value(&self) -> Value;
    fn from_value(v: Value) -> Result<Self, Error>;
    fn empty() -> Self;
}

// ── Primitives ────────────────────────────────────────────────────────────────

impl SsvType for String {
    fn ssv_type() -> FieldType {
        FieldType::String
    }
    fn to_value(&self) -> Value {
        Value::String(self.clone())
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::String(s) => Ok(s),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "string".into(),
            }),
        }
    }
    fn empty() -> Self {
        String::new()
    }
}

impl SsvType for i32 {
    fn ssv_type() -> FieldType {
        FieldType::Int32
    }
    fn to_value(&self) -> Value {
        Value::Int32(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Int32(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for f32 {
    fn ssv_type() -> FieldType {
        FieldType::Float32
    }
    fn to_value(&self) -> Value {
        Value::Float32(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Float32(f) => Ok(f),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "float".into(),
            }),
        }
    }
    fn empty() -> Self {
        0.0
    }
}

impl SsvType for bool {
    fn ssv_type() -> FieldType {
        FieldType::Bool
    }
    fn to_value(&self) -> Value {
        Value::Bool(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Bool(b) => Ok(b),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "bool".into(),
            }),
        }
    }
    fn empty() -> Self {
        false
    }
}

// ── Vec<T> ────────────────────────────────────────────────────────────────────

impl<T: SsvType> SsvType for Vec<T> {
    fn ssv_type() -> FieldType {
        FieldType::List(Box::new(T::ssv_type()))
    }
    fn to_value(&self) -> Value {
        Value::List(self.iter().map(SsvType::to_value).collect())
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::List(items) => items.into_iter().map(T::from_value).collect(),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "list".into(),
            }),
        }
    }
    fn empty() -> Self {
        vec![]
    }
}

// ── Tuples ────────────────────────────────────────────────────────────────────

macro_rules! impl_ssv_tuple {
    ( $count:expr; $( $T:ident => $idx:tt ),+ ) => {
        impl<$($T: SsvType),+> SsvType for ($($T,)+) {
            fn ssv_type() -> FieldType {
                FieldType::Tuple(vec![$($T::ssv_type()),+])
            }
            fn to_value(&self) -> Value {
                Value::Tuple(vec![$(self.$idx.to_value()),+])
            }
            fn from_value(v: Value) -> Result<Self, Error> {
                match v {
                    Value::Tuple(items) => {
                        if items.len() != $count {
                            return Err(Error::ConversionError {
                                field: String::new(),
                                value: format!("tuple of {} elements", items.len()),
                                expected: format!("tuple of {} elements", $count),
                            });
                        }
                        let mut it = items.into_iter();
                        Ok(( $( $T::from_value(it.next().unwrap())?, )+ ))
                    }
                    other => Err(Error::ConversionError {
                        field: String::new(),
                        value: format!("{:?}", other),
                        expected: format!("tuple of {} elements", $count),
                    }),
                }
            }
            fn empty() -> Self { ($($T::empty(),)+) }
        }
    }
}

impl_ssv_tuple!(2; A => 0, B => 1);
impl_ssv_tuple!(3; A => 0, B => 1, C => 2);
impl_ssv_tuple!(4; A => 0, B => 1, C => 2, D => 3);
impl_ssv_tuple!(5; A => 0, B => 1, C => 2, D => 3, E => 4);
impl_ssv_tuple!(6; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5);
impl_ssv_tuple!(7; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6);
impl_ssv_tuple!(8; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7);
