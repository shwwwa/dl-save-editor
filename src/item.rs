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

    pub fn get_name_and_description(&self, key: &str) -> (String, String) {
        let item = self.buffs.get(key);
        let name = item
            .map(|entry| entry.name.clone())
            .unwrap_or_else(|| key.to_string());
        let description = item
            .map(|entry| entry.description.clone())
            .unwrap_or_else(|| key.to_string());

        if description.is_empty() {
            (name, key.to_string())
        } else {
            (name, description)
        }
    }
}
