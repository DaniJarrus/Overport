use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::{fs, path::PathBuf};

#[derive(Serialize, Deserialize, Default)]
pub struct Favorites {
    pub ports: HashSet<u16>,
}

impl Favorites {
    fn get_file_path() -> PathBuf {
        // Usamos dirs::data_local_dir() que resuelve a:
        // - macOS: ~/Library/Application Support
        // - Windows: ~\AppData\Local
        // - Linux: ~/.local/share
        let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("port_master_favs.json");
        path
    }

    pub fn load() -> Self {
        if let Ok(content) = fs::read_to_string(Self::get_file_path()) {
            if let Ok(favs) = serde_json::from_str(&content) { return favs; }
        }
        Favorites::default()
    }

    pub fn save(&self) {
        if let Ok(content) = serde_json::to_string_pretty(self) {
            let _ = fs::write(Self::get_file_path(), content);
        }
    }

    pub fn toggle(&mut self, port: u16) {
        if self.ports.contains(&port) { self.ports.remove(&port); } 
        else { self.ports.insert(port); }
        self.save();
    }
}