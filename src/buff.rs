use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct BuffEntry {
    pub name: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct BuffTranslations {
    #[serde(rename = "buffs")]
    pub buffs: HashMap<String, BuffEntry>,
}

impl BuffTranslations {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let translations: BuffTranslations = toml::from_str(&content)?;
        Ok(translations)
    }

    pub fn get_name(&self, key: &str) -> String {
        self.buffs
            .get(key)
            .map(|entry| entry.name.clone())
            .unwrap_or_else(|| key.to_string())
    }
}
