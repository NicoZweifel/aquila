use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A request to run a new compute job on the server's [`ComputeBackend`](crate::traits::ComputeBackend).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JobRequest {
    /// The image to use for the job. If [`None`], the default image will be used.
    ///
    /// [`None`] if the [`ComputeBackend`](crate::traits::ComputeBackend) doesn't support it, or if using the default image.
    pub img: Option<String>,
    /// The profile to use (e.g., "default", "deploy", "gpu")
    /// Can be used to map to a specific Job Definition on the server.
    pub profile: Option<String>,
    /// The queue to use for the job.
    ///
    /// [`None`] if the [`ComputeBackend`](crate::traits::ComputeBackend) doesn't support it, or if using the default queue.
    pub queue: Option<String>,
    /// Command to execute.
    pub cmd: Vec<String>,
    /// Environment variables (e.g. --env REPO_URL=... --env FOO=bar)
    pub env: Vec<(String, String)>,
    /// Override vCPU count
    pub cpu: Option<String>,
    /// Override Memory in MiB
    pub memory: Option<String>,
    /// GPU driver to use. If [`None`], no gpu is attached.
    pub gpu: Option<String>,
    /// Remove the job/container after it finishes.
    pub remove: bool,
    /// Tags attached to the compute backend job (e.g. AWS tags or Docker labels).
    #[serde(default)]
    pub tags: HashMap<String, String>,
}

/// The result of a compute job request on the server's [`ComputeBackend`](crate::traits::ComputeBackend).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    /// The ID of the compute job.
    pub id: String,
    /// The status of the compute job.
    pub status: JobStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum JobState {
    #[default]
    Pending,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

/// Detailed status of a job.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JobStatus {
    pub state: JobState,
    pub message: Option<String>,
    pub exit_code: Option<i32>,
    /// Dynamic record of key-value pairs (e.g., CI artifact URLs, test counts).
    #[serde(default)]
    pub outputs: HashMap<String, String>,
    /// RFC3339 timestamp.
    pub timestamp: Option<String>,
}

impl JobStatus {
    pub fn pending() -> Self {
        Self {
            timestamp: Some(jiff::Timestamp::now().to_string()),
            state: JobState::Pending,
            ..Default::default()
        }
    }

    pub fn running() -> Self {
        Self {
            timestamp: Some(jiff::Timestamp::now().to_string()),
            state: JobState::Running,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogSource {
    Stdout,
    Stderr,
    Console,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogOutput {
    pub source: LogSource,
    /// RFC3339 timestamp string ,e.g., "2026-01-01T01:00:00Z".
    pub timestamp: Option<String>,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_sets_pending_state() {
        // Arrange & Act
        let status = JobStatus::pending();

        // Assert
        assert_eq!(status.state, JobState::Pending);
    }

    #[test]
    fn pending_sets_valid_rfc3339_timestamp() {
        // Arrange & Act
        let status = JobStatus::pending();

        // Assert
        let timestamp = status.timestamp.as_deref().expect("timestamp present");
        assert!(timestamp.parse::<jiff::Timestamp>().is_ok());
    }

    #[test]
    fn running_sets_running_state() {
        // Arrange & Act
        let status = JobStatus::running();

        // Assert
        assert_eq!(status.state, JobState::Running);
    }

    #[test]
    fn running_sets_valid_rfc3339_timestamp() {
        // Arrange & Act
        let status = JobStatus::running();

        // Assert
        let timestamp = status.timestamp.as_deref().expect("timestamp present");
        assert!(timestamp.parse::<jiff::Timestamp>().is_ok());
    }
}
