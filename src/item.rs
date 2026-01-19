use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct ItemEntry {
    pub id: i32,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ItemTranslations {
    #[serde(rename = "items")]
    pub buffs: HashMap<String, ItemEntry>,
}

impl ItemTranslations {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let translations: ItemTranslations = toml::from_str(&content)?;
        Ok(translations)
    }

    pub fn get_name(&self, key: &str) -> String {
        self.buffs
            .get(key)
            .map(|entry| entry.name.clone())
            .unwrap_or_else(|| key.to_string())
    }
}
