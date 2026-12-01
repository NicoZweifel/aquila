use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The "Manifest" is the source of truth for a game version.
/// It maps file paths ("textures/test.png") to content hashes ("x1b2c3...").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetManifest {
    /// The Version ID e.g., "v1.0" or P4 Changelist "1205" or Git SHA "a8f3b".
    pub version: String,

    /// Standard UTC timestamp.
    pub published_at: Timestamp,

    /// Who triggered the build.
    pub published_by: String,

    /// - Key: Game Path e.g., "assets/textures/test.png"
    /// - Value: Metadata
    pub assets: HashMap<String, AssetInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetInfo {
    /// The SHA256 hash. This is the filename in the blob storage.
    pub hash: String,

    /// Size in bytes
    pub size: u64,

    /// Optional: Media Type
    pub mime_type: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_rfc3339_utc_timestamp() {
        // Arrange
        let json = r#"{
            "version": "v1.0",
            "published_at": "2026-01-01T12:34:56.789Z",
            "published_by": "ci",
            "assets": {}
        }"#;
        let expected: Timestamp = "2026-01-01T12:34:56.789Z".parse().expect("valid timestamp");

        // Act
        let manifest: AssetManifest = serde_json::from_str(json).expect("deserialize RFC3339");

        // Assert
        assert_eq!(manifest.published_at, expected);
    }

    #[test]
    fn deserializes_rfc3339_offset_timestamp_as_utc() {
        // Arrange
        let json = r#"{
            "version": "v1.0",
            "published_at": "2026-01-01T14:34:56.789+02:00",
            "published_by": "ci",
            "assets": {}
        }"#;

        // Act
        let manifest: AssetManifest = serde_json::from_str(json).expect("deserialize offset");

        // Assert
        assert_eq!(
            manifest.published_at.to_string(),
            "2026-01-01T12:34:56.789Z"
        );
    }

    #[test]
    fn serializes_timestamp_as_rfc3339_utc() {
        // Arrange
        let manifest = AssetManifest {
            version: "v1.0".to_string(),
            published_at: "2026-01-01T12:34:56.789Z".parse().expect("valid timestamp"),
            published_by: "ci".to_string(),
            assets: HashMap::new(),
        };

        // Act
        let value = serde_json::to_value(&manifest).expect("serialize manifest");

        // Assert
        assert_eq!(value["published_at"], "2026-01-01T12:34:56.789Z");
    }

    #[test]
    fn rejects_invalid_timestamp_string() {
        // Arrange
        let json = r#"{
            "version": "v1.0",
            "published_at": "not-a-timestamp",
            "published_by": "ci",
            "assets": {}
        }"#;

        // Act
        let result = serde_json::from_str::<AssetManifest>(json);

        // Assert
        assert!(result.is_err());
    }
}
