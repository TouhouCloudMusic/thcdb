use libfp::Empty;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Serializes empty values as null and deserializes null as `T::default()`.
/// Use this when the default represents the empty value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EmptyAsNull<T>(pub T);

impl<T: Serialize + Empty> Serialize for EmptyAsNull<T> {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if self.0.is_empty() {
            serializer.serialize_none()
        } else {
            self.0.serialize(serializer)
        }
    }
}

impl<'de, T: Deserialize<'de> + Default> Deserialize<'de> for EmptyAsNull<T> {
    fn deserialize<D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        Ok(Self(
            Option::<T>::deserialize(deserializer)?.unwrap_or_default(),
        ))
    }
}
