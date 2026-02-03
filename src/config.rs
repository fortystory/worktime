/// Configuration for worktime calculation
#[derive(Debug, Clone)]
pub struct Config {
    /// Start time in 24-hour format (HH:MM)
    pub start_time: String,
    /// Work duration in hours
    pub work_duration_hours: f64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            start_time: String::from("09:00"),
            work_duration_hours: 8.0,
        }
    }
}

impl Config {
    /// Create a new Config with custom values
    pub fn new(start_time: String, work_duration_hours: f64) -> Self {
        Config {
            start_time,
            work_duration_hours,
        }
    }

    /// Validate configuration parameters
    pub fn validate(&self) -> Result<(), String> {
        // Validate work duration
        if self.work_duration_hours <= 0.0 {
            return Err("Work duration must be positive".to_string());
        }

        // Validate time format (basic check)
        let parts: Vec<&str> = self.start_time.split(':').collect();
        if parts.len() != 2 {
            return Err(format!(
                "Invalid time format: '{}'. Expected HH:MM",
                self.start_time
            ));
        }

        Ok(())
    }
}
