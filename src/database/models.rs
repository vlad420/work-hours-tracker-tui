use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use color_eyre::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobStatus {
    Running,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PaidStatus {
    Pending,
    Paid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: u64,
    pub name: String,
    pub status: JobStatus,
    pub paid_status: PaidStatus,
    pub created_at: DateTime<Utc>,
    pub duration: u64, // Duration in seconds
    pub ended_at: Option<DateTime<Utc>>,
}

impl Job {
    /// Create a new job with given name
    pub fn new(id: u64, name: String) -> Result<Self> {
        if name.trim().is_empty() {
            return Err(color_eyre::eyre::eyre!("Job name cannot be empty"));
        }

        Ok(Job {
            id,
            name: name.trim().to_string(),
            status: JobStatus::Running,
            paid_status: PaidStatus::Pending,
            created_at: Utc::now(),
            duration: 0,
            ended_at: None,
        })
    }

    /// Update job name with validation
    pub fn update_name(&mut self, new_name: String) -> Result<()> {
        if new_name.trim().is_empty() {
            return Err(color_eyre::eyre::eyre!("Job name cannot be empty"));
        }
        self.name = new_name.trim().to_string();
        Ok(())
    }

    /// Update job status
    pub fn update_status(&mut self, new_status: JobStatus) {
        self.status = new_status;
        if matches!(self.status, JobStatus::Completed) && self.ended_at.is_none() {
            self.ended_at = Some(Utc::now());
        }
    }

    /// Update job duration
    pub fn update_duration(&mut self, duration_seconds: u64) {
        self.duration = duration_seconds;
    }
}

/// Storage structure for JSON persistence
#[derive(Debug, Serialize, Deserialize)]
pub struct JobStorage {
    pub next_id: u64,
    pub jobs: Vec<Job>,
}

impl Default for JobStorage {
    fn default() -> Self {
        JobStorage {
            next_id: 1,
            jobs: Vec::new(),
        }
    }
}
