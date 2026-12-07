// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-monitor — SigmaOS monitor component SigmaOS-native component
//!
//! Registry of named entries with fail-fast duplicate/missing handling.
//! Principles: single responsibility, fail-fast, defensive programming,
//! component isolation, stable API, deterministic tests.

#![forbid(unsafe_code)]

/// System monitor daemon module.
pub mod sigmamonitor;

use std::collections::BTreeMap;
use std::fmt;

/// Display monitor configuration and power state model.
pub mod monitor;

/// Errors for `RegistryError` operations. Fail-fast: invalid input is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// An entry with this key is already registered
    Duplicate(String),
    /// No entry exists for the requested key
    NotFound(String),
    /// Registration key must not be empty
    EmptyKey,
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(x) => write!(f, "an entry with this key is already registered: {x}"),
            Self::NotFound(x) => write!(f, "no entry exists for the requested key: {x}"),
            Self::EmptyKey => write!(f, "registration key must not be empty"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// Named-entry registry (SRP: storage only; callers own semantics).
#[derive(Debug, Default)]
pub struct Registry {
    items: BTreeMap<String, String>,
}

impl Registry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register `key -> value`. Fails on empty key or duplicate.
    pub fn register(
        &mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<(), RegistryError> {
        let key = key.into();
        if key.trim().is_empty() {
            return Err(RegistryError::EmptyKey);
        }
        if self.items.contains_key(&key) {
            return Err(RegistryError::Duplicate(key));
        }
        self.items.insert(key, value.into());
        Ok(())
    }

    /// Look up a value by key.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.items.get(key).map(String::as_str)
    }

    /// Remove an entry; fails if absent.
    pub fn remove(&mut self, key: &str) -> Result<String, RegistryError> {
        self.items
            .remove(key)
            .ok_or_else(|| RegistryError::NotFound(key.to_string()))
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    /// Iterate all entries in key-sorted order.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.items.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Persist entries to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let mut out = String::new();
        for (k, v) in &self.items {
            out.push_str(&format!(
                "{}\t{}\n",
                k.replace('\t', " "),
                v.replace('\t', " ")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entries written by `save_to`; missing file yields empty registry.
    pub fn load_from(path: &std::path::Path) -> Result<Self, RegistryError> {
        let mut r = Self::new();
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(r),
            Err(e) => return Err(RegistryError::Io(e.to_string())),
        };
        for (n, line) in text.lines().enumerate() {
            let (k, v) = line
                .split_once('\t')
                .ok_or(RegistryError::CorruptLine(n + 1))?;
            r.register(k, v)
                .map_err(|_| RegistryError::CorruptLine(n + 1))?;
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg() -> Registry {
        let mut r = Registry::new();
        r.register("alpha", "one").unwrap();
        r.register("beta", "two").unwrap();
        r
    }

    #[test]
    fn register_and_get() {
        let r = reg();
        assert_eq!(r.get("alpha"), Some("one"));
        assert_eq!(r.len(), 2);
    }

    #[test]
    fn duplicate_key_fails() {
        let mut r = Registry::new();
        r.register("x", "1").unwrap();
        assert!(matches!(
            r.register("x", "2"),
            Err(RegistryError::Duplicate(_))
        ));
    }

    #[test]
    fn remove_missing_fails() {
        assert!(matches!(
            Registry::new().remove("nope"),
            Err(RegistryError::NotFound(_))
        ));
    }

    #[test]
    fn empty_key_fails() {
        assert_eq!(
            Registry::new().register("  ", "v"),
            Err(RegistryError::EmptyKey)
        );
    }
}

/// Backwards-compatible component handle (kept for existing callers/tests).
#[derive(Debug, Default)]
pub struct Component;

impl Component {
    /// Create the component handle.
    pub fn new() -> Self {
        Self
    }
}

/// Module extracted from the SigmaOS-system monolith.
pub mod sysmon_framework;
