//! The player's name, remembered between sessions.
use std::path::{Path, PathBuf};

pub const MAX_NAME: usize = 12;

/// Adds a typed character if it can be part of a name.
pub fn type_char(name: &mut String, c: char) {
    let fits = name.chars().count() < MAX_NAME;
    let starts_blank = name.is_empty() && c == ' ';
    if fits && !starts_blank && (c.is_alphanumeric() || " -_.".contains(c)) {
        // Some letters, such as ß, have no single capital; leave those out.
        let mut up = c.to_uppercase();
        if let (Some(u), None) = (up.next(), up.next()) { name.push(u); }
    }
}

/// Makes any text, such as a hand-edited file, into a valid name.
pub fn clean(text: &str) -> String {
    let mut name = String::new();
    for c in text.trim().chars() { type_char(&mut name, c); }
    name.trim_end().to_string()
}

pub fn default_path() -> Option<PathBuf> {
    let full = |v: &str| std::env::var_os(v).map(PathBuf::from).filter(|p| p.is_absolute());
    let base = if cfg!(windows) {
        full("APPDATA")?
    } else if cfg!(target_os = "macos") {
        full("HOME")?.join("Library/Application Support")
    } else {
        full("XDG_DATA_HOME").or_else(|| full("HOME").map(|h| h.join(".local/share")))?
    };
    Some(base.join("on-table/name.txt"))
}

pub fn load(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|t| clean(&t)).filter(|n| !n.is_empty())
}

/// The lines of a file, in small letters; none if it cannot be read.
pub fn load_list(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path).map(|t| t.lines().map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

pub fn save(path: &Path, data: impl AsRef<[u8]>) -> std::io::Result<()> {
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
    std::fs::write(path, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_keeps_polish_letters_and_drops_the_rest() {
        assert_eq!(clean("  łucja żółć\n"), "ŁUCJA ŻÓŁĆ");
        assert_eq!(clean("a\tb\u{8}<c>"), "ABC");
        assert_eq!(clean("abcdefghijklmnop").chars().count(), MAX_NAME);
        assert_eq!(clean("   "), "");
    }

    #[test]
    fn name_survives_saving() {
        let dir = std::env::temp_dir().join(format!("on-table-test-{}", std::process::id()));
        let path = dir.join("deep/name.txt");
        assert_eq!(load(&path), None);
        save(&path, "GRZEŚ").unwrap();
        assert_eq!(load(&path), Some("GRZEŚ".into()));
        assert!(load_list(&dir.join("none.txt")).is_empty());
        save(&path, "kitchen\n Desk \n\n").unwrap();
        assert_eq!(load_list(&path), ["kitchen", "desk"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
