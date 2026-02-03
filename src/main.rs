use clap::{Parser, ValueHint};
use worktime::{config::Config, time_utils};

/// Calculate time remaining until end of workday
#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Calculate time remaining until end of workday",
    long_about = None
)]
struct Args {
    /// Start time in 24-hour format (HH:MM)
    #[arg(short, long, value_hint = ValueHint::Other, default_value = "09:00")]
    start: String,

    /// Work duration in hours
    #[arg(short, long, value_hint = ValueHint::Other, default_value = "8")]
    duration: f64,
}

fn main() {
    let args = Args::parse();

    // Create configuration
    let config = Config::new(args.start.clone(), args.duration);

    // Validate configuration
    if let Err(e) = config.validate() {
        eprintln!("错误：{}", e);
        eprintln!("请使用 HH:MM 格式，如 09:00");
        std::process::exit(1);
    }

    // Calculate work time remaining
    match time_utils::calculate_work_time_remaining(&config.start_time, config.work_duration_hours) {
        Ok(result) => println!("{}", result),
        Err(e) => {
            eprintln!("错误：{}", e);
            std::process::exit(1);
        }
    }
}
