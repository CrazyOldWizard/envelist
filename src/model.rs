//! Entry model, persistence and the mutations the UI is allowed to perform.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Todo,
    Note,
}

impl Kind {
    pub fn is_todo(self) -> bool {
        matches!(self, Kind::Todo)
    }
}

/// One entry is one block of plain text. Archiving is derived from `done`; it
/// is never stored separately.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub text: String,
    pub kind: Kind,
    pub done: bool,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub done_at: Option<DateTime<Utc>>,
}

impl Entry {
    pub fn is_open_todo(&self) -> bool {
        self.kind.is_todo() && !self.done
    }

    pub fn is_archived(&self) -> bool {
        self.kind.is_todo() && self.done
    }
}
#[derive(Debug, Serialize, Deserialize)]
struct Document {
    #[serde(default = "document_version")]
    version: u32,
    #[serde(default)]
    entries: Vec<Entry>,
}

fn document_version() -> u32 {
    1
}

impl Default for Document {
    fn default() -> Self {
        Self {
            version: document_version(),
            entries: Vec::new(),
        }
    }
}

pub struct Store {
    doc: Document,
    path: PathBuf,
    last_error: Option<String>,
}

impl Store {
    pub fn load() -> Self {
        let path = data_path();
        let legacy = legacy_data_path();
        let (doc, migrated) = read_document(&path, &legacy);
        let mut store = Self {
            doc,
            path,
            last_error: None,
        };
        store.sort();
        if migrated {
            // Copy forward into the Envelist folder; the old file is left untouched.
            store.save();
        }
        store
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn entries(&self) -> &[Entry] {
        &self.doc.entries
    }

    pub fn add(&mut self, kind: Kind, text: &str) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let entry = Entry {
            id: uuid::Uuid::new_v4().to_string(),
            text: text.to_owned(),
            kind,
            done: false,
            created_at: Utc::now(),
            done_at: None,
        };
        let id = entry.id.clone();
        self.doc.entries.push(entry);
        self.sort();
        self.save();
        Some(id)
    }

    /// Ticking never destroys anything: it only flips `done` and stamps `done_at`.
    pub fn tick(&mut self, id: &str) {
        if let Some(entry) = self.find_mut(id)
            && entry.kind.is_todo()
            && !entry.done
        {
            entry.done = true;
            entry.done_at = Some(Utc::now());
        }
        self.save();
    }

    /// Undo and restore are the same operation: clear `done` and `done_at`.
    pub fn untick(&mut self, id: &str) {
        if let Some(entry) = self.find_mut(id) {
            entry.done = false;
            entry.done_at = None;
        }
        self.save();
    }

    pub fn remove(&mut self, id: &str) {
        self.doc.entries.retain(|entry| entry.id != id);
        self.save();
    }

    fn find_mut(&mut self, id: &str) -> Option<&mut Entry> {
        self.doc.entries.iter_mut().find(|entry| entry.id == id)
    }

    fn sort(&mut self) {
        self.doc
            .entries
            .sort_by_key(|entry| std::cmp::Reverse(entry.created_at));
    }

    fn save(&mut self) {
        match self.write() {
            Ok(()) => self.last_error = None,
            Err(err) => {
                eprintln!("envelist: cannot save {}: {err}", self.path.display());
                self.last_error = Some(err.to_string());
            }
        }
    }

    fn write(&mut self) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        self.doc.version = document_version();
        let json = serde_json::to_string_pretty(&self.doc).map_err(io::Error::other)?;
        let temp = self.path.with_extension("json.tmp");
        fs::write(&temp, json.as_bytes())?;
        fs::rename(&temp, &self.path)
    }
}

fn read_document(path: &Path, legacy: &Path) -> (Document, bool) {
    match fs::read_to_string(path) {
        Ok(raw) => (parse_document(&raw, path), false),
        Err(err) if err.kind() == io::ErrorKind::NotFound => match fs::read_to_string(legacy) {
            Ok(raw) => (parse_document(&raw, legacy), true),
            Err(_) => (Document::default(), false),
        },
        Err(err) => {
            eprintln!("envelist: cannot open {}: {err}", path.display());
            (Document::default(), false)
        }
    }
}

fn parse_document(raw: &str, path: &Path) -> Document {
    match serde_json::from_str::<Document>(raw) {
        Ok(doc) => doc,
        Err(err) => {
            eprintln!("envelist: cannot read {}: {err}", path.display());
            Document::default()
        }
    }
}

pub fn data_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("Envelist").join("envelist.json")
}

/// Pre-rename location, read once so an existing store is not orphaned.
pub fn legacy_data_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("Entries").join("entries.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn store_at(path: &Path) -> Store {
        Store {
            doc: Document::default(),
            path: path.to_path_buf(),
            last_error: None,
        }
    }

    fn find<'a>(store: &'a Store, id: &str) -> &'a Entry {
        store
            .entries()
            .iter()
            .find(|entry| entry.id == id)
            .expect("entry exists")
    }

    fn scratch_path(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("envelist-test-{name}-{unique}.json"))
    }

    fn scratch_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("envelist-test-{name}-{unique}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn legacy_store_is_migrated_and_new_store_wins() {
        let dir = scratch_dir("migrate");
        let legacy = dir.join("entries.json");
        let fresh = dir.join("envelist.json");
        fs::write(
            &legacy,
            r#"{"version":1,"entries":[{"id":"x","text":"from entries","kind":"todo","done":false,"created_at":"2026-05-12T09:30:00Z","done_at":null}]}"#,
        )
        .unwrap();

        let (doc, migrated) = read_document(&fresh, &legacy);
        assert!(migrated);
        assert_eq!(doc.entries.len(), 1);
        assert_eq!(doc.entries[0].text, "from entries");

        fs::write(&fresh, r#"{"version":1,"entries":[]}"#).unwrap();
        let (doc, migrated) = read_document(&fresh, &legacy);
        assert!(!migrated);
        assert!(doc.entries.is_empty());

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn tick_sets_done_and_undo_clears_it() {
        let path = scratch_path("tick");
        let mut store = store_at(&path);
        let id = store.add(Kind::Todo, "Buy oat milk").unwrap();

        store.tick(&id);
        let entry = find(&store, &id);
        assert!(entry.done);
        assert!(entry.done_at.is_some());
        assert!(entry.is_archived());

        store.untick(&id);
        let entry = find(&store, &id);
        assert!(!entry.done);
        assert!(entry.done_at.is_none());
        assert!(entry.is_open_todo());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn notes_are_never_ticked_or_archived() {
        let path = scratch_path("note");
        let mut store = store_at(&path);
        let id = store.add(Kind::Note, "A thought").unwrap();

        store.tick(&id);
        let entry = find(&store, &id);
        assert!(!entry.done);
        assert!(!entry.is_open_todo());
        assert!(!entry.is_archived());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn blank_entries_are_rejected() {
        let path = scratch_path("blank");
        let mut store = store_at(&path);
        assert!(store.add(Kind::Todo, "   ").is_none());
        assert!(store.entries().is_empty());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn mutations_round_trip_through_disk() {
        let path = scratch_path("roundtrip");
        let mut store = store_at(&path);
        let keep = store.add(Kind::Todo, "keep me").unwrap();
        let drop = store.add(Kind::Note, "drop me").unwrap();
        store.tick(&keep);
        store.remove(&drop);

        let reloaded = Store {
            doc: serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap(),
            path: path.clone(),
            last_error: None,
        };
        assert_eq!(reloaded.entries().len(), 1);
        assert_eq!(find(&reloaded, &keep).text, "keep me");
        assert!(find(&reloaded, &keep).done);

        let _ = fs::remove_file(path);
    }
}
