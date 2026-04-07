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

impl SsvType for i8 {
    fn ssv_type() -> FieldType {
        FieldType::Int8
    }
    fn to_value(&self) -> Value {
        Value::Int8(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Int8(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int8".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for i16 {
    fn ssv_type() -> FieldType {
        FieldType::Int16
    }
    fn to_value(&self) -> Value {
        Value::Int16(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Int16(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int16".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for i64 {
    fn ssv_type() -> FieldType {
        FieldType::Int64
    }
    fn to_value(&self) -> Value {
        Value::Int64(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Int64(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int64".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for i128 {
    fn ssv_type() -> FieldType {
        FieldType::Int128
    }
    fn to_value(&self) -> Value {
        Value::Int128(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Int128(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "int128".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for usize {
    fn ssv_type() -> FieldType {
        FieldType::UInt
    }
    fn to_value(&self) -> Value {
        Value::UInt(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::UInt(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for u8 {
    fn ssv_type() -> FieldType {
        FieldType::UInt8
    }
    fn to_value(&self) -> Value {
        Value::UInt8(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::UInt8(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint8".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for u16 {
    fn ssv_type() -> FieldType {
        FieldType::UInt16
    }
    fn to_value(&self) -> Value {
        Value::UInt16(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::UInt16(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint16".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for u64 {
    fn ssv_type() -> FieldType {
        FieldType::UInt64
    }
    fn to_value(&self) -> Value {
        Value::UInt64(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::UInt64(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint64".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for u128 {
    fn ssv_type() -> FieldType {
        FieldType::UInt128
    }
    fn to_value(&self) -> Value {
        Value::UInt128(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::UInt128(n) => Ok(n),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "uint128".into(),
            }),
        }
    }
    fn empty() -> Self {
        0
    }
}

impl SsvType for f64 {
    fn ssv_type() -> FieldType {
        FieldType::Float64
    }
    fn to_value(&self) -> Value {
        Value::Float64(*self)
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Float64(f) => Ok(f),
            other => Err(Error::ConversionError {
                field: String::new(),
                value: format!("{:?}", other),
                expected: "float64".into(),
            }),
        }
    }
    fn empty() -> Self {
        0.0
    }
}

// ── Option<T> ─────────────────────────────────────────────────────────────────

impl<T: SsvType> SsvType for Option<T> {
    fn ssv_type() -> FieldType {
        FieldType::Nullable(Box::new(T::ssv_type()))
    }
    fn to_value(&self) -> Value {
        match self {
            None => Value::Null,
            Some(v) => v.to_value(),
        }
    }
    fn from_value(v: Value) -> Result<Self, Error> {
        match v {
            Value::Null => Ok(None),
            other => T::from_value(other).map(Some),
        }
    }
    fn empty() -> Self {
        None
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
                let items: Vec<Value> = match v {
                    Value::Tuple(items) => items,
                    Value::NamedTuple(named) => named.into_iter().map(|(_, v)| v).collect(),
                    other => return Err(Error::ConversionError {
                        field: String::new(),
                        value: format!("{:?}", other),
                        expected: format!("tuple of {} elements", $count),
                    }),
                };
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
            fn empty() -> Self { ($($T::empty(),)+) }
        }
    }
}

impl_ssv_tuple!(2;  A => 0, B => 1);
impl_ssv_tuple!(3;  A => 0, B => 1, C => 2);
impl_ssv_tuple!(4;  A => 0, B => 1, C => 2, D => 3);
impl_ssv_tuple!(5;  A => 0, B => 1, C => 2, D => 3, E => 4);
impl_ssv_tuple!(6;  A => 0, B => 1, C => 2, D => 3, E => 4, F => 5);
impl_ssv_tuple!(7;  A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6);
impl_ssv_tuple!(8;  A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7);
impl_ssv_tuple!(9;  A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8);
impl_ssv_tuple!(10; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9);
impl_ssv_tuple!(11; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10);
impl_ssv_tuple!(12; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11);
impl_ssv_tuple!(13; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12);
impl_ssv_tuple!(14; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12, N => 13);
impl_ssv_tuple!(15; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12, N => 13, O => 14);
impl_ssv_tuple!(16; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12, N => 13, O => 14, P => 15);
impl_ssv_tuple!(17; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12, N => 13, O => 14, P => 15, Q => 16);
impl_ssv_tuple!(18; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12, N => 13, O => 14, P => 15, Q => 16, R => 17);
impl_ssv_tuple!(19; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12, N => 13, O => 14, P => 15, Q => 16, R => 17, S => 18);
impl_ssv_tuple!(20; A => 0, B => 1, C => 2, D => 3, E => 4, F => 5, G => 6, H => 7, I => 8, J => 9, K => 10, L => 11, M => 12, N => 13, O => 14, P => 15, Q => 16, R => 17, S => 18, T => 19);
