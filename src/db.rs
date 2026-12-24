//! SQLite storage. Only `name` and `username` are stored in plain text (for search);
//! passwords and notes are encrypted blobs produced by [`crate::crypto`].

use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub type Result<T> = rusqlite::Result<T>;

#[derive(Clone, Debug)]
pub struct EntryMeta {
    pub id: i64,
    pub name: String,
    pub username: String,
}

pub struct NewEntry<'a> {
    pub name: &'a str,
    pub username: &'a str,
    pub secret: Vec<u8>,
    pub notes: Option<Vec<u8>>,
}

pub struct Vault {
    conn: Connection,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl Vault {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init_schema(Connection::open(path)?)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        Self::init_schema(Connection::open_in_memory()?)
    }

    fn init_schema(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA secure_delete = ON;
             CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value BLOB NOT NULL);
             CREATE TABLE IF NOT EXISTS entries (
                 id INTEGER PRIMARY KEY,
                 name TEXT NOT NULL,
                 username TEXT NOT NULL DEFAULT '',
                 secret BLOB NOT NULL,
                 notes BLOB,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL
             );",
        )?;
        Ok(Self { conn })
    }

    fn meta(&self, key: &str) -> Result<Option<Vec<u8>>> {
        self.conn
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
            .optional()
    }

    /// Returns `(salt, verifier)` if a PIN has been set up.
    pub fn credentials(&self) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
        Ok(match (self.meta("salt")?, self.meta("verifier")?) {
            (Some(salt), Some(verifier)) => Some((salt, verifier)),
            _ => None,
        })
    }

    pub fn set_credentials(&self, salt: &[u8], verifier: &[u8]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("INSERT OR REPLACE INTO meta VALUES ('salt', ?1)", [salt])?;
        tx.execute("INSERT OR REPLACE INTO meta VALUES ('verifier', ?1)", [verifier])?;
        tx.commit()
    }

    pub fn search(&self, query: &str) -> Result<Vec<EntryMeta>> {
        let pattern = format!("%{}%", query.trim());
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, name, username FROM entries
             WHERE name LIKE ?1 OR username LIKE ?1
             ORDER BY name COLLATE NOCASE",
        )?;
        stmt.query_map([pattern], |r| {
            Ok(EntryMeta {
                id: r.get(0)?,
                name: r.get(1)?,
                username: r.get(2)?,
            })
        })?
        .collect()
    }

    pub fn secret(&self, id: i64) -> Result<Vec<u8>> {
        self.conn
            .query_row("SELECT secret FROM entries WHERE id = ?1", [id], |r| r.get(0))
    }

    pub fn notes(&self, id: i64) -> Result<Option<Vec<u8>>> {
        self.conn
            .query_row("SELECT notes FROM entries WHERE id = ?1", [id], |r| r.get(0))
    }

    pub fn insert(&self, e: NewEntry) -> Result<i64> {
        let t = now();
        self.conn.execute(
            "INSERT INTO entries (name, username, secret, notes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![e.name, e.username, e.secret, e.notes, t],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Updates an entry. `secret: None` keeps the stored password.
    pub fn update(
        &self,
        id: i64,
        name: &str,
        username: &str,
        secret: Option<Vec<u8>>,
        notes: Option<Vec<u8>>,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE entries SET name = ?2, username = ?3, secret = COALESCE(?4, secret),
                 notes = ?5, updated_at = ?6
             WHERE id = ?1",
            params![id, name, username, secret, notes, now()],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM entries WHERE id = ?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry<'a>(name: &'a str, username: &'a str) -> NewEntry<'a> {
        NewEntry {
            name,
            username,
            secret: vec![1, 2, 3],
            notes: None,
        }
    }

    #[test]
    fn credentials_roundtrip() {
        let v = Vault::open_in_memory().unwrap();
        assert!(v.credentials().unwrap().is_none());
        v.set_credentials(b"salt", b"verifier").unwrap();
        assert_eq!(v.credentials().unwrap(), Some((b"salt".to_vec(), b"verifier".to_vec())));
    }

    #[test]
    fn crud_and_search() {
        let v = Vault::open_in_memory().unwrap();
        let gh = v.insert(entry("GitHub", "beyto")).unwrap();
        v.insert(entry("Gmail", "me@example.com")).unwrap();
        v.insert(entry("Bank", "")).unwrap();

        assert_eq!(v.search("").unwrap().len(), 3);
        assert_eq!(v.search("g").unwrap().len(), 2);
        assert_eq!(v.search("example").unwrap()[0].name, "Gmail");

        v.update(gh, "GitHub Work", "beyto", None, Some(vec![9])).unwrap();
        assert_eq!(v.secret(gh).unwrap(), vec![1, 2, 3]);
        assert_eq!(v.notes(gh).unwrap(), Some(vec![9]));
        v.update(gh, "GitHub Work", "beyto", Some(vec![4]), None).unwrap();
        assert_eq!(v.secret(gh).unwrap(), vec![4]);

        v.delete(gh).unwrap();
        assert!(v.search("github").unwrap().is_empty());
    }
}
