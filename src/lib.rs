//! SigmaOS font manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum FontError {
    InvalidFont(String),
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFont(e) => write!(f, "invalid font: {e}"),
        }
    }
}

impl std::error::Error for FontError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Font {
    pub id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FontConfig {
    pub fonts: BTreeMap<String, Font>,
}

impl FontConfig {
    pub fn new() -> Self {
        Self {
            fonts: BTreeMap::new(),
        }
    }

    pub fn add_font(&mut self, font: Font) -> Result<(), FontError> {
        if font.name.is_empty() || font.path.is_empty() {
            return Err(FontError::InvalidFont("name or path empty".into()));
        }
        self.fonts.insert(font.id.clone(), font);
        Ok(())
    }

    pub fn list_fonts(&self) -> Vec<&Font> {
        self.fonts.values().collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_font() {
        let mut cfg = FontConfig::new();
        cfg.add_font(Font {
            id: "1".to_string(),
            name: "DejaVu".to_string(),
            path: "/usr/share/fonts".to_string(),
        })
        .unwrap();
        assert_eq!(cfg.list_fonts().len(), 1);
    }
}
