use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The fields an update changed, each with its old and new value, serialized as
/// `{"field": [old, new]}`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Changes(BTreeMap<String, Value>);

impl Changes {
    /// Records `field` when its value differs before and after the update.
    pub fn record<T: Serialize>(&mut self, field: &str, old: &T, new: &T) -> serde_json::Result<()> {
        let (old, new) = (serde_json::to_value(old)?, serde_json::to_value(new)?);

        if old != new {
            self.0.insert(field.to_owned(), json!([old, new]));
        }

        Ok(())
    }

    /// Adds `field` as it is, for context, unless the changes already hold it.
    pub fn note<T: Serialize>(&mut self, field: &str, value: &T) -> serde_json::Result<()> {
        if !self.0.contains_key(field) {
            self.0.insert(field.to_owned(), serde_json::to_value(value)?);
        }

        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, field: &str) -> Option<&Value> {
        self.0.get(field)
    }
}

#[cfg(test)]
mod tests;
