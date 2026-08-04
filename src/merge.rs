//! Merge parsed layers and remember where each winning key came from.

use crate::parse::Layer;
use std::collections::BTreeMap;

/// One winning key after every layer has been applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub value: String,
    pub source: String,
}

/// The effective configuration produced by a stack of layers.
#[derive(Debug, Default, Clone)]
pub struct Merged {
    entries: BTreeMap<String, Entry>,
}

impl Merged {
    /// Look up the winning entry for a key.
    pub fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.get(key)
    }

    /// Iterate keys in sorted order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Entry)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Number of keys in the effective map.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when no layer contributed a key.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Apply layers left to right; later layers override earlier ones.
pub fn merge_layers(layers: &[(String, Layer)]) -> Merged {
    let mut merged = Merged::default();
    for (name, layer) in layers {
        for (key, value) in layer.iter() {
            merged.entries.insert(
                key.to_string(),
                Entry {
                    value: value.to_string(),
                    source: name.clone(),
                },
            );
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_document;

    fn layer(name: &str, text: &str) -> (String, Layer) {
        (name.to_string(), parse_document(text).unwrap())
    }

    #[test]
    fn later_layer_wins() {
        let layers = vec![
            layer("base.conf", "port = 80\nhost = localhost\n"),
            layer("local.conf", "port = 8080\n"),
        ];
        let merged = merge_layers(&layers);
        assert_eq!(merged.get("port").unwrap().value, "8080");
        assert_eq!(merged.get("port").unwrap().source, "local.conf");
        assert_eq!(merged.get("host").unwrap().source, "base.conf");
    }

    #[test]
    fn empty_override_leaves_base_intact() {
        let layers = vec![layer("base.conf", "a = 1\n"), layer("local.conf", "")];
        let merged = merge_layers(&layers);
        assert_eq!(merged.len(), 1);
    }
}
