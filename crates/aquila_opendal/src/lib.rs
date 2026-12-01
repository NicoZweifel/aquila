//! # Aquila OpenDAL
//! [![Crates.io](https://img.shields.io/crates/v/aquila_opendal.svg)](https://crates.io/crates/aquila_opendal)
//! [![Downloads](https://img.shields.io/crates/d/aquila_opendal.svg)](https://crates.io/crates/aquila_opendal)
//! [![Docs](https://docs.rs/aquila_opendal/badge.svg)](https://docs.rs/aquila_opendal/)
//!
//! A storage backend powered by [Apache OpenDAL](https://opendal.apache.org/).
//!
//! Allows the server to be backed by any storage service supported by OpenDAL, including
//! the file system, AWS S3, GCS, Azure Blob Storage and more.
//!
//! ## Usage
//!
//! ```no_run
//! # use aquila_opendal::OpendalStorage;
//! # use opendal::{Operator, services::Gcs};
//! # async fn run() {
//! let builder = Gcs::default().bucket("my-gcs-bucket");
//!
//! let op = Operator::new(builder).unwrap();
//! let storage = OpendalStorage::new(op);
//! # }
//! ```

use aquila_core::prelude::*;
use bytes::Bytes;
use futures::StreamExt;
use futures::stream::BoxStream;
use opendal::Operator;

#[derive(Clone)]
pub struct OpendalStorage {
    op: Operator,
}

impl OpendalStorage {
    /// Create a new storage from an OpenDAL Operator.
    /// The Operator can be configured for any supported backend e.g., s3, fs, gcs, etc.
    pub fn new(op: Operator) -> Self {
        Self { op }
    }

    /// Private helper to check existence.
    async fn exists(&self, path: &str) -> Result<bool, StorageError> {
        let exists = self
            .op
            .exists(path)
            .await
            .map_err(|e| StorageError::System(e.to_string()))?;

        if exists {
            println!("Blob already exists in opendal storage!");
        }

        Ok(exists)
    }
}

impl StorageBackend for OpendalStorage {
    async fn write_blob(&self, hash: &str, data: Bytes) -> Result<bool, StorageError> {
        let path = hash.to_string();
        let data = data.clone();

        if self.exists(&path).await? {
            return Ok(false);
        }

        self.op
            .write(&path, data)
            .await
            .map_err(|e| StorageError::System(format!("OpenDAL Write Error: {}", e)))?;

        Ok(true)
    }

    async fn write_stream(
        &self,
        hash: &str,
        mut stream: BoxStream<'static, Result<Bytes, std::io::Error>>,
        _content_length: Option<u64>,
    ) -> Result<bool, StorageError> {
        let path = hash.to_string();
        if self.exists(&path).await? {
            return Ok(false);
        }

        let mut writer = self
            .op
            .writer(&path)
            .await
            .map_err(|e| StorageError::System(format!("OpenDAL init error: {e}")))?;

        while let Some(res) = stream.next().await {
            let chunk = res.map_err(StorageError::Io)?;
            writer
                .write(chunk)
                .await
                .map_err(|e| StorageError::System(format!("OpenDAL write error: {e}")))?;
        }

        writer
            .close()
            .await
            .map_err(|e| StorageError::System(format!("OpenDAL close error: {e}")))?;

        Ok(true)
    }

    async fn write_manifest(&self, version: &str, data: Bytes) -> Result<(), StorageError> {
        let path = self.get_manifest_path(version);
        let data = data.clone();

        self.op
            .write(&path, data)
            .await
            .map_err(|e| StorageError::System(format!("OpenDAL Manifest Error: {e}")))?;

        Ok(())
    }

    async fn read_file(&self, path: &str) -> Result<Bytes, StorageError> {
        let path = path.to_string();

        match self.op.read(&path).await {
            Ok(buffer) => Ok(buffer.to_bytes()),
            Err(e) if e.kind() == opendal::ErrorKind::NotFound => Err(StorageError::NotFound(path)),
            Err(e) => Err(StorageError::System(e.to_string())),
        }
    }

    async fn exists(&self, path: &str) -> Result<bool, StorageError> {
        self.exists(path).await
    }

    async fn delete_file(&self, path: &str) -> Result<(), StorageError> {
        let path = path.to_string();

        self.op
            .delete(&path)
            .await
            .map_err(|e| StorageError::System(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opendal::services::Fs;
    use std::path::PathBuf;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "aquila_opendal_test_{}_{}",
                std::process::id(),
                name
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("create temp dir");
            Self(path)
        }

        fn storage(&self) -> OpendalStorage {
            let builder = Fs::default().root(&self.0.to_string_lossy());
            let op = Operator::new(builder).expect("build OpenDAL Fs operator");
            OpendalStorage::new(op)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn write_blob_stores_new_blob_and_returns_true() {
        // Arrange
        let dir = TempDir::new("write_new");
        let storage = dir.storage();

        // Act
        let created = storage
            .write_blob("blob_a", Bytes::from_static(b"hello"))
            .await
            .expect("write blob");

        // Assert
        assert!(created);
    }

    #[tokio::test]
    async fn write_blob_returns_false_when_blob_already_exists() {
        // Arrange
        let dir = TempDir::new("write_existing");
        let storage = dir.storage();
        storage
            .write_blob("blob_b", Bytes::from_static(b"hello"))
            .await
            .expect("seed blob");

        // Act
        let created = storage
            .write_blob("blob_b", Bytes::from_static(b"hello"))
            .await
            .expect("write duplicate blob");

        // Assert
        assert!(!created);
    }

    #[tokio::test]
    async fn read_file_returns_written_blob_contents() {
        // Arrange
        let dir = TempDir::new("read_existing");
        let storage = dir.storage();
        storage
            .write_blob("blob_c", Bytes::from_static(b"payload"))
            .await
            .expect("seed blob");

        // Act
        let data = storage.read_file("blob_c").await.expect("read blob");

        // Assert
        assert_eq!(data, Bytes::from_static(b"payload"));
    }

    #[tokio::test]
    async fn read_file_returns_not_found_for_missing_path() {
        // Arrange
        let dir = TempDir::new("read_missing");
        let storage = dir.storage();

        // Act
        let result = storage.read_file("does_not_exist").await;

        // Assert
        assert!(matches!(result, Err(StorageError::NotFound(_))));
    }
}
