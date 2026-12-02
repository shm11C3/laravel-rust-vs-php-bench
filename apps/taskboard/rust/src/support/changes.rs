use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The fields an update changed, each with its old and new value, serialized as
/// `{"field": [old, new]}`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Changes(BTreeMap<String, [Value; 2]>);

impl Changes {
    /// Records `field` when its value differs before and after the update.
    pub fn record<T: Serialize + PartialEq>(&mut self, field: &str, old: &T, new: &T) -> serde_json::Result<()> {
        if old != new {
            self.0.insert(
                field.to_owned(),
                [serde_json::to_value(old)?, serde_json::to_value(new)?],
            );
        }

        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, field: &str) -> Option<&[Value; 2]> {
        self.0.get(field)
    }
}

#[cfg(test)]
mod tests;
