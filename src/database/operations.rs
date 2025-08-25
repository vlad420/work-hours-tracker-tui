use color_eyre::Result;
use std::fs;
use std::path::Path;
use super::models::{Job, JobStorage, JobStatus, PaidStatus};

/// Database operations for the work hours tracker using JSON persistence
#[derive(Debug)]
pub struct Database {
    file_path: String,
    storage: JobStorage,
}

impl Database {
    /// Create a new database instance and load existing data
    pub fn new() -> Result<Self> {
        log::info!("Database::new - Initializing JSON database");
        let file_path = "jobs.json".to_string();
        
        let storage = if Path::new(&file_path).exists() {
            log::info!("Loading existing jobs from {}", file_path);
            let json_data = fs::read_to_string(&file_path)?;
            serde_json::from_str(&json_data)?
        } else {
            log::info!("Creating new jobs database at {}", file_path);
            let new_storage = JobStorage::default();
            // Create the file immediately with empty storage
            let json_data = serde_json::to_string_pretty(&new_storage)?;
            fs::write(&file_path, json_data)?;
            log::info!("Created new database file at {}", file_path);
            new_storage
        };

        log::info!("Database initialized with {} jobs, next_id: {}", 
                  storage.jobs.len(), storage.next_id);
        
        Ok(Database { file_path, storage })
    }

    /// Save the current storage to JSON file
    fn save_to_file(&self) -> Result<()> {
        let json_data = serde_json::to_string_pretty(&self.storage)?;
        fs::write(&self.file_path, json_data)?;
        log::debug!("Storage saved to {}", self.file_path);
        Ok(())
    }

    /// Create a new job
    pub fn create_job(&mut self, name: String) -> Result<Job> {
        log::info!("Database::create_job - Creating job with name '{}'", name);
        
        let job = Job::new(self.storage.next_id, name)?;
        self.storage.next_id += 1;
        self.storage.jobs.push(job.clone());
        
        self.save_to_file()?;
        
        log::info!("Created job with id {} successfully", job.id);
        Ok(job)
    }

    /// Save or update an existing job
    pub fn save_job(&mut self, job: &Job) -> Result<()> {
        log::info!("Database::save_job - Saving job with id {} and name '{}'", job.id, job.name);
        log::debug!("Job details: duration={}s, status={:?}, paid_status={:?}", 
                   job.duration, job.status, job.paid_status);
        
        if let Some(existing_job) = self.storage.jobs.iter_mut().find(|j| j.id == job.id) {
            *existing_job = job.clone();
        } else {
            self.storage.jobs.push(job.clone());
        }
        
        self.save_to_file()?;
        log::info!("Job {} saved successfully", job.id);
        Ok(())
    }

    /// Load all jobs
    pub fn load_jobs(&self) -> Result<Vec<Job>> {
        log::info!("Database::load_jobs - Loading all jobs from database");
        Ok(self.storage.jobs.clone())
    }

    /// Update an existing job
    pub fn update_job(&mut self, job: &Job) -> Result<()> {
        log::info!("Database::update_job - Updating job with id {}", job.id);
        log::debug!("Updated job duration: {}s", job.duration);
        
        let job_found = self.storage.jobs.iter_mut()
            .find(|j| j.id == job.id)
            .map(|existing_job| {
                *existing_job = job.clone();
            })
            .is_some();
        
        if !job_found {
            return Err(color_eyre::eyre::eyre!("Job with id {} not found", job.id));
        }
        
        self.save_to_file()?;
        log::info!("Job {} updated successfully", job.id);
        Ok(())
    }

    /// Update job name
    pub fn update_job_name(&mut self, job_id: u64, new_name: String) -> Result<()> {
        log::info!("Database::update_job_name - Updating job {} name to '{}'", job_id, new_name);
        
        let job = self.storage.jobs.iter_mut()
            .find(|j| j.id == job_id)
            .ok_or_else(|| color_eyre::eyre::eyre!("Job with id {} not found", job_id))?;
        
        job.update_name(new_name)?;
        self.save_to_file()?;
        
        log::info!("Job {} name updated successfully", job_id);
        Ok(())
    }

    /// Update job status
    pub fn update_job_status(&mut self, job_id: u64, new_status: JobStatus) -> Result<()> {
        log::info!("Database::update_job_status - Updating job {} status to {:?}", job_id, new_status);
        
        let job = self.storage.jobs.iter_mut()
            .find(|j| j.id == job_id)
            .ok_or_else(|| color_eyre::eyre::eyre!("Job with id {} not found", job_id))?;
        
        job.update_status(new_status);
        self.save_to_file()?;
        
        log::info!("Job {} status updated successfully", job_id);
        Ok(())
    }

    /// Update job duration
    pub fn update_job_duration(&mut self, job_id: u64, duration_seconds: u64) -> Result<()> {
        log::info!("Database::update_job_duration - Updating job {} duration to {}s", job_id, duration_seconds);
        
        let job = self.storage.jobs.iter_mut()
            .find(|j| j.id == job_id)
            .ok_or_else(|| color_eyre::eyre::eyre!("Job with id {} not found", job_id))?;
        
        job.update_duration(duration_seconds);
        self.save_to_file()?;
        
        log::info!("Job {} duration updated successfully", job_id);
        Ok(())
    }

    /// Update job paid status
    pub fn update_job_paid_status(&mut self, job_id: u64, paid_status: PaidStatus) -> Result<()> {
        log::info!("Database::update_job_paid_status - Updating job {} paid status to {:?}", job_id, paid_status);
        
        let job = self.storage.jobs.iter_mut()
            .find(|j| j.id == job_id)
            .ok_or_else(|| color_eyre::eyre::eyre!("Job with id {} not found", job_id))?;
        
        job.paid_status = paid_status;
        self.save_to_file()?;
        
        log::info!("Job {} paid status updated successfully", job_id);
        Ok(())
    }

    /// Delete a job
    pub fn delete_job(&mut self, job_id: u64) -> Result<()> {
        log::info!("Database::delete_job - Deleting job with id {}", job_id);
        
        let initial_len = self.storage.jobs.len();
        self.storage.jobs.retain(|job| job.id != job_id);
        
        if self.storage.jobs.len() == initial_len {
            return Err(color_eyre::eyre::eyre!("Job with id {} not found", job_id));
        }
        
        self.save_to_file()?;
        log::info!("Job {} deleted successfully", job_id);
        Ok(())
    }

    /// Filter jobs by project name (case-insensitive)
    pub fn filter_jobs_by_name(&self, pattern: &str) -> Vec<Job> {
        log::info!("Database::filter_jobs_by_name - Filtering jobs by pattern '{}'", pattern);
        
        let pattern_lower = pattern.to_lowercase();
        let filtered_jobs: Vec<Job> = self.storage.jobs
            .iter()
            .filter(|job| job.name.to_lowercase().contains(&pattern_lower))
            .cloned()
            .collect();
        
        log::info!("Found {} jobs matching pattern '{}'", filtered_jobs.len(), pattern);
        filtered_jobs
    }

    /// Get job by ID
    pub fn get_job_by_id(&self, job_id: u64) -> Option<Job> {
        self.storage.jobs.iter().find(|job| job.id == job_id).cloned()
    }

    /// Get count of total jobs
    pub fn job_count(&self) -> usize {
        self.storage.jobs.len()
    }
}