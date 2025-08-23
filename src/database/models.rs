use chrono::{DateTime, Utc};

#[derive(Debug)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug)]
pub enum PaidStatus {
    Pending,
    Paid,
    Unpaid,
}

#[derive(Debug)]
pub struct Job {
    pub id: u64,
    pub name: String,
    pub status: JobStatus,
    pub paid_status: PaidStatus,
    pub created_at: DateTime<Utc>,
    pub duration: u64, // Duration in seconds
    pub ended_at: Option<DateTime<Utc>>,
}
