//! Reading Rust types from data with serde: `#[derive(Deserialize)]` on the
//! type, then `from_data::<Sprite>(&data)`. Every error carries the file and
//! line of the value that was wrong.

use serde::de::value::BorrowedStrDeserializer;
use serde::de::{
    self, DeserializeOwned, DeserializeSeed, IntoDeserializer, MapAccess, SeqAccess, Visitor,
};
use serde::forward_to_deserialize_any;

use crate::data::tree::{Data, DataError, DataKind, Key};

/// Reads a `T` from data: `let sprite: Sprite = from_data(&data)?`.
pub fn from_data<T: DeserializeOwned>(data: &Data) -> Result<T, DataError> {
    T::deserialize(data).map_err(|e| e.at(&data.loc))
}

/// serde builds its messages ("unknown field `colour`") without a location;
/// the deserializer below adds the location of the value it was reading.
impl de::Error for DataError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        DataError { loc: None, msg: msg.to_string() }
    }
}

impl<'de> de::Deserializer<'de> for &'de Data {
    type Error = DataError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DataError> {
        let value = match &self.kind {
            DataKind::Null => visitor.visit_unit(),
            DataKind::Bool(b) => visitor.visit_bool(*b),
            DataKind::Int(i) => visitor.visit_i64(*i),
            DataKind::Float(f) => visitor.visit_f64(*f),
            DataKind::Str(s) => visitor.visit_borrowed_str(s),
            DataKind::List(items) => {
                let mut seq = Items(items.iter());
                let value = visitor.visit_seq(&mut seq)?;
                if seq.0.len() > 0 {
                    let read = items.len() - seq.0.len();
                    let msg = format!("expected {read} values, got {}", items.len());
                    return Err(DataError::new(&self.loc, msg));
                }
                Ok(value)
            }
            DataKind::Map(entries) => {
                visitor.visit_map(Entries { iter: entries.iter(), value: None })
            }
        };
        value.map_err(|e| e.at(&self.loc))
    }

    /// Null is `None`; anything else is `Some`.
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DataError> {
        match self.kind {
            DataKind::Null => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    /// A component without fields is written `PlayerControlled: {}`.
    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, DataError> {
        match &self.kind {
            DataKind::Null => visitor.visit_unit(),
            DataKind::Map(entries) if entries.is_empty() => visitor.visit_unit(),
            _ => Err(DataError::new(&self.loc, format!("expected {{}}, got {}", self.type_name()))),
        }
    }

    /// A struct needs a mapping of fields.
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, DataError> {
        match &self.kind {
            DataKind::Map(_) => self.deserialize_any(visitor),
            _ => {
                let msg = format!("expected a mapping of fields, got {}", self.type_name());
                Err(DataError::new(&self.loc, msg))
            }
        }
    }

    /// An enum is written as the name of its variant: `shape: circle`.
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, DataError> {
        match &self.kind {
            DataKind::Str(s) => {
                let name: de::value::StrDeserializer<DataError> = s.as_str().into_deserializer();
                visitor.visit_enum(name).map_err(|e| e.at(&self.loc))
            }
            _ => {
                Err(DataError::new(&self.loc, format!("expected a name, got {}", self.type_name())))
            }
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, DataError> {
        visitor.visit_newtype_struct(self)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit seq tuple tuple_struct map identifier ignored_any
    }
}

/// The items of a list, one at a time.
struct Items<'de>(std::slice::Iter<'de, Data>);

impl<'de> SeqAccess<'de> for Items<'de> {
    type Error = DataError;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, DataError> {
        match self.0.next() {
            Some(item) => seed.deserialize(item).map(Some).map_err(|e| e.at(&item.loc)),
            None => Ok(None),
        }
    }
}

/// The entries of a mapping: a key, then its value.
struct Entries<'de> {
    iter: std::slice::Iter<'de, (Key, Data)>,
    value: Option<&'de Data>,
}

impl<'de> MapAccess<'de> for Entries<'de> {
    type Error = DataError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, DataError> {
        let Some((key, value)) = self.iter.next() else { return Ok(None) };
        self.value = Some(value);
        let name = BorrowedStrDeserializer::<DataError>::new(&key.name);
        // An unknown field is reported here, at the key's line.
        seed.deserialize(name).map(Some).map_err(|e| e.at(&key.loc))
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, DataError> {
        let value = self.value.take().expect("serde asks for a key before its value");
        seed.deserialize(value).map_err(|e| e.at(&value.loc))
    }
}
