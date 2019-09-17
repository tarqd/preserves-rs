use crate::value::Value;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Symbol(pub String);

impl serde::Serialize for Symbol {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer {
        Value::symbol(&self.0).serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Symbol {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: serde::Deserializer<'de> {
        let v = Value::deserialize(deserializer)?;
        let s = v.as_symbol().ok_or(serde::de::Error::custom("Expected symbol"))?;
        Ok(Symbol(s.clone()))
    }
}
