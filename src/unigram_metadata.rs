//! Read the private Unigram unknown ID through its public Serde representation.
//! The tokenizer serializes a struct. Only visit the value of the requested
//! field, so the vocabulary is never traversed or materialized by Serde.
use serde::ser::{Error as _, Impossible, Serialize, SerializeStruct, Serializer};

#[derive(Default)]
pub(crate) struct UnigramUnkId(Option<usize>);

type Error = serde_json::Error;

impl SerializeStruct for UnigramUnkId {
    type Ok = Option<usize>;
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
        if name == "unk_id" {
            self.0 = serde_json::from_value(serde_json::to_value(value)?)?;
        }
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Error> {
        Ok(self.0)
    }
}

// All other root shapes are invalid for a serialized Unigram model.
macro_rules! unsupported {
    ($($name:ident $(<$ty:ident>)? ($($arg:ty),*) => $out:ident;)*) => {
        $(fn $name $(<$ty: ?Sized + Serialize>)?(self, $(_: $arg),*) -> Result<Self::$out, Error> {
            Err(Error::custom("expected a Unigram model struct"))
        })*
    };
}

impl Serializer for UnigramUnkId {
    type Ok = Option<usize>;
    type Error = Error;
    type SerializeSeq = Impossible<Self::Ok, Error>;
    type SerializeTuple = Impossible<Self::Ok, Error>;
    type SerializeTupleStruct = Impossible<Self::Ok, Error>;
    type SerializeTupleVariant = Impossible<Self::Ok, Error>;
    type SerializeMap = Impossible<Self::Ok, Error>;
    type SerializeStruct = Self;
    type SerializeStructVariant = Impossible<Self::Ok, Error>;

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        Ok(self)
    }

    unsupported! {
        serialize_bool(bool) => Ok;
        serialize_i8(i8) => Ok;
        serialize_i16(i16) => Ok;
        serialize_i32(i32) => Ok;
        serialize_i64(i64) => Ok;
        serialize_u8(u8) => Ok;
        serialize_u16(u16) => Ok;
        serialize_u32(u32) => Ok;
        serialize_u64(u64) => Ok;
        serialize_f32(f32) => Ok;
        serialize_f64(f64) => Ok;
        serialize_char(char) => Ok;
        serialize_str(&str) => Ok;
        serialize_bytes(&[u8]) => Ok;
        serialize_none() => Ok;
        serialize_some<T>(&T) => Ok;
        serialize_unit() => Ok;
        serialize_unit_struct(&'static str) => Ok;
        serialize_unit_variant(&'static str, u32, &'static str) => Ok;
        serialize_newtype_struct<T>(&'static str, &T) => Ok;
        serialize_newtype_variant<T>(&'static str, u32, &'static str, &T) => Ok;
        serialize_seq(Option<usize>) => SerializeSeq;
        serialize_tuple(usize) => SerializeTuple;
        serialize_tuple_struct(&'static str, usize) => SerializeTupleStruct;
        serialize_tuple_variant(&'static str, u32, &'static str, usize) => SerializeTupleVariant;
        serialize_map(Option<usize>) => SerializeMap;
        serialize_struct_variant(&'static str, u32, &'static str, usize) => SerializeStructVariant;
    }
}
