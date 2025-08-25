mod input_modes;

use std::time::Duration;

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
};

use color_eyre::Result;

use crate::database::{
    models::Job,
    operations::Database,
};

#[derive(Debug, Default)]
pub enum InputMode {
    #[default]
    Normal,
    EditJob,
    FilterJobs,
}
#[derive(Debug)]
pub struct App {
    exit: bool,
    mode: InputMode,
    pub table_state: ratatui::widgets::TableState,
    pub jobs: Vec<Job>,
    pub current_job_id: Option<u64>,
    pub current_job_session_seconds: Option<u64>,
    pub filter_text: String,
    pub edit_buffer: String,
    timer_running: bool,
    accumulated_session_seconds: u64,
    current_session_start: Option<chrono::DateTime<chrono::Utc>>,
    database: Database,
}

impl App {
    /// Create a new App instance with database connection
    pub fn new() -> Result<Self> {
        log::info!("App::new - Creating new App instance");
        let database = Database::new()?;
        let jobs = database.load_jobs()?;
        
        log::info!("App::new - Loaded {} jobs from database", jobs.len());
        
        Ok(App {
            exit: false,
            mode: InputMode::default(),
            table_state: ratatui::widgets::TableState::default(),
            jobs,
            current_job_id: None,
            current_job_session_seconds: None,
            filter_text: String::new(),
            edit_buffer: String::new(),
            timer_running: false,
            accumulated_session_seconds: 0,
            current_session_start: None,
            database,
        })
    }

    /// Get the current input mode
    pub fn mode(&self) -> &InputMode {
        &self.mode
    }

    /// Check if timer is running
    pub fn is_timer_running(&self) -> bool {
        self.timer_running
    }

    // Application Main loop
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> { 
        log::info!("App::run - Starting application main loop");
        log::debug!("Initial app state: {self:?}");

        // Jobs are already loaded from database in App::new()

        while !self.exit {
            // Draw frame
            if let Err(e) = terminal.draw(|frame| frame.render_widget(&mut self, frame.area())) {
                log::error!("Failed to draw terminal frame: {e}");
                return Err(e.into());
            }

            // Poll for events with 250ms timeout
            match event::poll(Duration::from_millis(250)) {
                Ok(true) => {
                    // Event available - handle it
                    match event::read() {
                        Ok(Event::Key(key)) => {
                            log::trace!("Received key event: {key:?}");
                            self.handle_key(key);
                        },
                        Ok(_) => {}, // Ignore non-key events
                        Err(e) => {
                            log::error!("Failed to read event: {e}");
                            return Err(e.into());
                        }
                    }
                },
                Ok(false) => {
                    // Timeout occurred - update timer if running
                    self.update_timer();
                },
                Err(e) => {
                    log::error!("Failed to poll for events: {e}");
                    return Err(e.into());
                }
            }
        }

        log::info!("App::run - Exiting main loop");
        Ok(())
    }

    fn quit(&mut self) {
        log::info!("App::quit - User requested application exit");
        self.exit = true;
    }

    fn set_edit_mode(&mut self) {
        log::debug!(
            "App::set_edit_mode - Switching from {:?} to EditJob mode",
            self.mode
        );
        self.mode = InputMode::EditJob;
    }

    fn set_normal_mode(&mut self) {
        log::debug!(
            "App::set_normal_mode - Switching from {:?} to Normal mode",
            self.mode
        );
        self.mode = InputMode::Normal;
    }

    pub fn next(&mut self) {
        let i = match self.table_state.selected() {
            Some(i) if i + 1 < self.jobs.len() => i + 1,
            Some(i) if i == self.jobs.len() - 1 => i,
            _ => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn prev(&mut self) {
        let i = match self.table_state.selected() {
            Some(0) | None => 0,
            Some(i) => i - 1,
        };
        self.table_state.select(Some(i));
    }

    pub fn select_job(&mut self) {
        if let Some(selected) = self.table_state.selected() {
            // Save current session to previously selected job
            if let Some(current_id) = self.current_job_id {
                self.save_session_to_job(current_id);
            }

            // Pause job if running
            if self.timer_running {
                self.pause_job();
            }


            // Switch to new job
            self.current_job_id = Some(self.jobs[selected].id);

            // Load session from new job
            self.load_session_from_job(self.jobs[selected].id);
        }
    }

    pub fn exit_selection(&mut self) {
        self.table_state.select(None);
    }

    pub fn delete_job(&mut self) {
        if let Some(selected) = self.table_state.selected() {
            log::info!("App::delete_job - Deleting job at index {selected}");
            let removed_job = self.jobs.remove(selected);
            
            // Delete from database
            if let Err(e) = self.database.delete_job(removed_job.id) {
                log::error!("Failed to delete job from database: {e}");
                // Re-add the job if database deletion failed
                self.jobs.insert(selected, removed_job);
                return;
            }
            
            // Adjust selected job id
            if let Some(current_job_id) = self.current_job_id {
                if current_job_id == removed_job.id {
                    self.current_job_id = None;
                }
            }
            // Adjust table selection
            if self.jobs.is_empty() {
                self.table_state.select(None);
            } else if selected >= self.jobs.len() {
                self.table_state.select(Some(self.jobs.len() - 1));
            } else {
                self.table_state.select(Some(selected));
            }
        } else {
            log::warn!("App::delete_job - No job selected to delete");
        }
    }

    /// Create a new job
    pub fn create_job(&mut self, job_name: String) -> Result<()> {
        log::info!("App::create_job - Creating job with name '{}'", job_name);
        
        let job = self.database.create_job(job_name)?;
        self.jobs.push(job);
        
        // Select the new job
        let new_index = self.jobs.len() - 1;
        self.table_state.select(Some(new_index));
        
        log::info!("Job created successfully");
        Ok(())
    }

    /// Update job name
    pub fn update_job_name(&mut self, job_id: u64, new_name: String) -> Result<()> {
        log::info!("App::update_job_name - Updating job {} name to '{}'", job_id, new_name);
        
        self.database.update_job_name(job_id, new_name)?;
        
        // Update in local jobs list
        if let Some(job) = self.jobs.iter_mut().find(|j| j.id == job_id) {
            job.name = self.database.get_job_by_id(job_id)
                .map(|j| j.name)
                .unwrap_or(job.name.clone());
        }
        
        Ok(())
    }

    /// Filter jobs by name
    pub fn filter_jobs(&mut self, pattern: &str) {
        log::info!("App::filter_jobs - Filtering jobs by pattern '{}'", pattern);
        self.jobs = self.database.filter_jobs_by_name(pattern);
        self.table_state.select(None);
    }

    /// Reload all jobs (clear filter)
    pub fn reload_all_jobs(&mut self) -> Result<()> {
        log::info!("App::reload_all_jobs - Reloading all jobs");
        self.jobs = self.database.load_jobs()?;
        self.table_state.select(None);
        Ok(())
    }

    pub fn start_job(&mut self) {
        log::info!("App::start_job - Starting job");
        
        if self.timer_running {
            log::warn!("App::start_job - Job already running");
            return;
        }
        
        // Start timer from current state
        self.timer_running = true;
        self.current_session_start = Some(chrono::Utc::now());
        
        log::debug!("App::start_job - Timer started with {} accumulated seconds", 
                   self.accumulated_session_seconds);
    }

    pub fn pause_job(&mut self) {
        log::info!("App::pause_job - Pausing job");
        
        if !self.timer_running {
            log::warn!("App::pause_job - Job is not running");
            return;
        }
        
        // Accumulate the current session time
        if let Some(session_start) = self.current_session_start {
            let elapsed = chrono::Utc::now().signed_duration_since(session_start);
            let elapsed_seconds = elapsed.num_seconds().max(0) as u64;
            self.accumulated_session_seconds += elapsed_seconds;
            
            log::debug!("App::pause_job - Added {} seconds, total accumulated: {}", 
                       elapsed_seconds, self.accumulated_session_seconds);
        }
        
        // Stop timer
        self.timer_running = false;
        self.current_session_start = None;
        
        // Save accumulated time to current job
        if let Some(current_id) = self.current_job_id {
            self.save_session_to_job(current_id);
        }
    }

    fn update_timer(&mut self) {
        if self.timer_running {
            if let Some(session_start) = self.current_session_start {
                let elapsed = chrono::Utc::now().signed_duration_since(session_start);
                let current_segment_seconds = elapsed.num_seconds().max(0) as u64;
                
                // Total time = accumulated from previous sessions + current segment
                let total_seconds = self.accumulated_session_seconds + current_segment_seconds;
                self.current_job_session_seconds = Some(total_seconds);
            }
        }
    }
    
    fn save_session_to_job(&mut self, job_id: u64) {
        if let Some(job) = self.jobs.iter_mut().find(|j| j.id == job_id) {
            job.duration = self.accumulated_session_seconds;
            
            // Persist to database
            if let Err(e) = self.database.update_job_duration(job_id, self.accumulated_session_seconds) {
                log::error!("Failed to save job duration to database: {e}");
            }
            
            log::debug!("App::save_session_to_job - Saved {} seconds to job {}", 
                       self.accumulated_session_seconds, job_id);
        }
    }
    
    fn load_session_from_job(&mut self, job_id: u64) {
        if let Some(job) = self.jobs.iter().find(|j| j.id == job_id) {
            self.accumulated_session_seconds = job.duration;
            self.timer_running = false;
            self.current_session_start = None;
            self.current_job_session_seconds = Some(job.duration);
            
            log::debug!("App::load_session_from_job - Loaded {} seconds from job {}", 
                       job.duration, job_id);
        }
    }
    
    pub fn reset_session(&mut self) {
        self.accumulated_session_seconds = 0;
        self.timer_running = false;
        self.current_session_start = None;
        self.current_job_session_seconds = Some(0);
        
        log::debug!("App::reset_session - Session reset to 0");
    }
}
