use chrono::{Local, NaiveTime, Timelike};
use std::fmt;

/// Error types for time parsing and calculation
#[derive(Debug)]
pub enum TimeError {
    ParseError(String),
    InvalidTime(String),
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            TimeError::InvalidTime(msg) => write!(f, "Invalid time: {}", msg),
        }
    }
}

impl std::error::Error for TimeError {}

/// Parse a time string in HH:MM format
pub fn parse_time_string(time_str: &str) -> Result<NaiveTime, TimeError> {
    let parts: Vec<&str> = time_str.split(':').collect();

    if parts.len() != 2 {
        return Err(TimeError::ParseError(format!(
            "Invalid time format: '{}'. Expected HH:MM",
            time_str
        )));
    }

    let hour: u32 = parts[0]
        .parse()
        .map_err(|_| TimeError::ParseError(format!("Invalid hour: '{}'", parts[0])))?;

    let minute: u32 = parts[1]
        .parse()
        .map_err(|_| TimeError::ParseError(format!("Invalid minute: '{}'", parts[1])))?;

    if hour > 23 {
        return Err(TimeError::InvalidTime(format!(
            "Hour must be 0-23, got: {}",
            hour
        )));
    }

    if minute > 59 {
        return Err(TimeError::InvalidTime(format!(
            "Minute must be 0-59, got: {}",
            minute
        )));
    }

    NaiveTime::from_hms_opt(hour, minute, 0)
        .ok_or_else(|| TimeError::InvalidTime(format!("Invalid time: {}:{}", hour, minute)))
}

/// Calculate end time based on start time and work duration in hours
pub fn calculate_end_time(start_time: &NaiveTime, work_duration_hours: f64) -> NaiveTime {
    // Convert hours to minutes for easier calculation
    let work_duration_minutes = (work_duration_hours * 60.0) as i64;

    // Calculate total minutes from midnight
    let start_minutes = start_time.hour() as i64 * 60 + start_time.minute() as i64;
    let end_minutes = start_minutes + work_duration_minutes;

    // Handle wrap-around past midnight
    let total_minutes_in_day = 24 * 60;
    let normalized_minutes = end_minutes % total_minutes_in_day;

    // Convert back to time
    let hour = (normalized_minutes / 60) as u32;
    let minute = (normalized_minutes % 60) as u32;

    NaiveTime::from_hms(hour, minute, 0)
}

/// Calculate time difference between current time and end time
pub fn calculate_time_difference(end_time: &NaiveTime) -> i64 {
    let now = chrono::Local::now().time();

    // Convert both times to minutes from midnight
    let now_minutes = now.hour() as i64 * 60 + now.minute() as i64;
    let end_minutes = end_time.hour() as i64 * 60 + end_time.minute() as i64;

    // Calculate difference (positive = time remaining, negative = time past)
    end_minutes - now_minutes
}

/// Format time difference into natural language
pub fn format_time_difference(minutes_diff: i64) -> String {
    if minutes_diff > 0 {
        // Time remaining until end of work
        let hours = minutes_diff / 60;
        let minutes = minutes_diff % 60;

        if hours > 0 && minutes > 0 {
            format!("还有{}小时{}分钟下班", hours, minutes)
        } else if hours > 0 {
            format!("还有{}小时下班", hours)
        } else {
            format!("还有{}分钟下班", minutes)
        }
    } else if minutes_diff < 0 {
        // Time past end of work
        let minutes_past = -minutes_diff;
        let hours = minutes_past / 60;
        let minutes = minutes_past % 60;

        if hours > 0 && minutes > 0 {
            format!("已下班{}小时{}分钟", hours, minutes)
        } else if hours > 0 {
            format!("已下班{}小时", hours)
        } else {
            format!("已下班{}分钟", minutes)
        }
    } else {
        // Exactly at end time
        String::from("刚好下班时间")
    }
}

/// Main function to calculate work time remaining
pub fn calculate_work_time_remaining(
    start_time_str: &str,
    work_duration_hours: f64,
) -> Result<String, TimeError> {
    // Parse start time
    let start_time = parse_time_string(start_time_str)?;

    // Calculate end time
    let end_time = calculate_end_time(&start_time, work_duration_hours);

    // Calculate time difference
    let minutes_diff = calculate_time_difference(&end_time);

    // Format result
    Ok(format_time_difference(minutes_diff))
}
