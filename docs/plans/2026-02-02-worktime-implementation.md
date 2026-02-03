# Worktime 命令行工具实现计划

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 实现一个Rust命令行工具，用于计算距离下班还有多少时间，基于上班时间和工作时长参数

**Architecture:** 使用clap进行命令行解析，chrono进行时间处理，模块化设计包含config、time_utils和main模块

**Tech Stack:** Rust, clap 4.0, chrono 0.4

---

## 项目初始化阶段

### Task 1: 初始化项目结构

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `src/lib.rs`
- Create: `src/config.rs`
- Create: `src/time_utils.rs`
- Create: `README.md`

**Step 1: 创建Cargo.toml配置文件**

```toml
[package]
name = "worktime"
version = "0.1.0"
edition = "2021"
description = "Calculate time remaining until end of workday"
authors = ["Your Name"]
license = "MIT"
readme = "README.md"

[dependencies]
clap = { version = "4.0", features = ["derive"] }
chrono = "0.4"

[dev-dependencies]
assert_cmd = "2.0"
predicates = "2.0"
```

**Step 2: 创建基本的main.rs文件**

```rust
fn main() {
    println!("Worktime CLI tool");
}
```

**Step 3: 创建lib.rs模块导出文件**

```rust
pub mod config;
pub mod time_utils;
```

**Step 4: 创建config.rs空文件**

```rust
// Configuration module
```

**Step 5: 创建time_utils.rs空文件**

```rust
// Time utilities module
```

**Step 6: 创建README.md基础文件**

```markdown
# Worktime

A command-line tool to calculate time remaining until end of workday.

## Installation

```bash
cargo install --path .
```

## Usage

```bash
worktime [OPTIONS]

OPTIONS:
    -s, --start <TIME>    Start time in 24-hour format, e.g., 09:00 [default: 09:00]
    -d, --duration <HOURS> Work duration in hours, e.g., 8 [default: 8]
    -h, --help            Show help information
```
```

**Step 7: 运行cargo build验证项目结构**

```bash
cargo build
```
Expected: Successful build with no errors

**Step 8: 初始化git仓库并提交**

```bash
git init
git add .
git commit -m "chore: initialize worktime project structure"
```

---

## 配置模块实现

### Task 2: 实现配置模块

**Files:**
- Modify: `src/config.rs`

**Step 1: 定义配置结构和默认值**

```rust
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
            return Err(format!("Invalid time format: '{}'. Expected HH:MM", self.start_time));
        }

        Ok(())
    }
}
```

**Step 2: 运行测试验证配置模块**

```bash
cargo test --lib config
```
Expected: No tests yet, but compilation should succeed

**Step 3: 提交配置模块**

```bash
git add src/config.rs
git commit -m "feat: add config module with validation"
```

---

## 时间工具模块实现

### Task 3: 实现时间解析功能

**Files:**
- Modify: `src/time_utils.rs`

**Step 1: 添加导入和错误类型**

```rust
use chrono::{NaiveTime, Timelike};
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
```

**Step 2: 实现时间解析函数**

```rust
/// Parse a time string in HH:MM format
pub fn parse_time_string(time_str: &str) -> Result<NaiveTime, TimeError> {
    let parts: Vec<&str> = time_str.split(':').collect();

    if parts.len() != 2 {
        return Err(TimeError::ParseError(
            format!("Invalid time format: '{}'. Expected HH:MM", time_str)
        ));
    }

    let hour: u32 = parts[0]
        .parse()
        .map_err(|_| TimeError::ParseError(format!("Invalid hour: '{}'", parts[0])))?;

    let minute: u32 = parts[1]
        .parse()
        .map_err(|_| TimeError::ParseError(format!("Invalid minute: '{}'", parts[1])))?;

    if hour > 23 {
        return Err(TimeError::InvalidTime(format!("Hour must be 0-23, got: {}", hour)));
    }

    if minute > 59 {
        return Err(TimeError::InvalidTime(format!("Minute must be 0-59, got: {}", minute)));
    }

    NaiveTime::from_hms_opt(hour, minute, 0)
        .ok_or_else(|| TimeError::InvalidTime(format!("Invalid time: {}:{}", hour, minute)))
}
```

**Step 3: 运行测试验证时间解析**

```bash
cargo test --lib time_utils
```
Expected: No tests yet, but compilation should succeed

**Step 4: 提交时间解析功能**

```bash
git add src/time_utils.rs
git commit -m "feat: add time parsing with error handling"
```

### Task 4: 实现时间计算功能

**Files:**
- Modify: `src/time_utils.rs`

**Step 1: 添加时间计算函数**

```rust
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
```

**Step 2: 运行测试验证时间计算**

```bash
cargo test --lib time_utils
```
Expected: Compilation succeeds

**Step 3: 提交时间计算功能**

```bash
git add src/time_utils.rs
git commit -m "feat: add time calculation functions"
```

### Task 5: 实现自然语言格式化

**Files:**
- Modify: `src/time_utils.rs`

**Step 1: 添加格式化函数**

```rust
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
```

**Step 2: 添加辅助函数整合所有功能**

```rust
/// Main function to calculate work time remaining
pub fn calculate_work_time_remaining(start_time_str: &str, work_duration_hours: f64) -> Result<String, TimeError> {
    // Parse start time
    let start_time = parse_time_string(start_time_str)?;

    // Calculate end time
    let end_time = calculate_end_time(&start_time, work_duration_hours);

    // Calculate time difference
    let minutes_diff = calculate_time_difference(&end_time);

    // Format result
    Ok(format_time_difference(minutes_diff))
}
```

**Step 3: 运行完整测试**

```bash
cargo test --lib time_utils
```
Expected: Compilation succeeds

**Step 4: 提交格式化功能**

```bash
git add src/time_utils.rs
git commit -m "feat: add natural language formatting"
```

---

## 命令行界面实现

### Task 6: 实现命令行参数解析

**Files:**
- Modify: `src/main.rs`

**Step 1: 添加导入和命令行参数结构**

```rust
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
    println!("Start time: {}", args.start);
    println!("Work duration: {} hours", args.duration);
}
```

**Step 2: 运行测试验证参数解析**

```bash
cargo run -- --help
```
Expected: Shows help message with options

```bash
cargo run -- -s 09:00 -d 8
```
Expected: Prints the provided values

**Step 3: 提交命令行参数解析**

```bash
git add src/main.rs
git commit -m "feat: add clap argument parsing"
```

### Task 7: 整合所有功能到主程序

**Files:**
- Modify: `src/main.rs`

**Step 1: 更新main函数整合所有功能**

```rust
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
```

**Step 2: 运行完整程序测试**

```bash
cargo run
```
Expected: Calculates time remaining based on default values (09:00, 8 hours)

```bash
cargo run -- -s 13:00 -d 4
```
Expected: Calculates time remaining based on provided values

**Step 3: 提交完整整合**

```bash
git add src/main.rs
git commit -m "feat: integrate all modules into main program"
```

---

## 测试实现

### Task 8: 添加单元测试

**Files:**
- Modify: `src/config.rs`
- Modify: `src/time_utils.rs`

**Step 1: 为config模块添加测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.start_time, "09:00");
        assert_eq!(config.work_duration_hours, 8.0);
    }

    #[test]
    fn test_custom_config() {
        let config = Config::new("10:30".to_string(), 7.5);
        assert_eq!(config.start_time, "10:30");
        assert_eq!(config.work_duration_hours, 7.5);
    }

    #[test]
    fn test_validation_positive_duration() {
        let config = Config::new("09:00".to_string(), 8.0);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validation_negative_duration() {
        let config = Config::new("09:00".to_string(), -1.0);
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validation_zero_duration() {
        let config = Config::new("09:00".to_string(), 0.0);
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validation_invalid_time_format() {
        let config = Config::new("0900".to_string(), 8.0);
        assert!(config.validate().is_err());
    }
}
```

**Step 2: 为time_utils模块添加测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    #[test]
    fn test_parse_valid_time() {
        let result = parse_time_string("09:30");
        assert!(result.is_ok());
        let time = result.unwrap();
        assert_eq!(time.hour(), 9);
        assert_eq!(time.minute(), 30);
    }

    #[test]
    fn test_parse_invalid_format() {
        let result = parse_time_string("09-30");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_hour() {
        let result = parse_time_string("25:30");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_minute() {
        let result = parse_time_string("09:70");
        assert!(result.is_err());
    }

    #[test]
    fn test_calculate_end_time_normal() {
        let start = NaiveTime::from_hms(9, 0, 0);
        let end = calculate_end_time(&start, 8.0);
        assert_eq!(end.hour(), 17);
        assert_eq!(end.minute(), 0);
    }

    #[test]
    fn test_calculate_end_time_overnight() {
        let start = NaiveTime::from_hms(22, 0, 0);
        let end = calculate_end_time(&start, 5.0);
        assert_eq!(end.hour(), 3);
        assert_eq!(end.minute(), 0);
    }

    #[test]
    fn test_format_time_difference_positive() {
        assert_eq!(format_time_difference(90), "还有1小时30分钟下班");
        assert_eq!(format_time_difference(60), "还有1小时下班");
        assert_eq!(format_time_difference(30), "还有30分钟下班");
    }

    #[test]
    fn test_format_time_difference_negative() {
        assert_eq!(format_time_difference(-90), "已下班1小时30分钟");
        assert_eq!(format_time_difference(-60), "已下班1小时");
        assert_eq!(format_time_difference(-30), "已下班30分钟");
    }

    #[test]
    fn test_format_time_difference_zero() {
        assert_eq!(format_time_difference(0), "刚好下班时间");
    }
}
```

**Step 3: 运行所有测试**

```bash
cargo test
```
Expected: All tests pass

**Step 4: 提交测试代码**

```bash
git add src/config.rs src/time_utils.rs
git commit -m "test: add comprehensive unit tests"
```

---

## 集成测试和文档

### Task 9: 添加集成测试

**Files:**
- Create: `tests/integration_test.rs`

**Step 1: 创建集成测试文件**

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_default_parameters() {
    let mut cmd = Command::cargo_bin("worktime").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("下班"));
}

#[test]
fn test_custom_parameters() {
    let mut cmd = Command::cargo_bin("worktime").unwrap();
    cmd.args(&["-s", "13:00", "-d", "4"])
        .assert()
        .success()
        .stdout(predicate::str::contains("下班"));
}

#[test]
fn test_invalid_time_format() {
    let mut cmd = Command::cargo_bin("worktime").unwrap();
    cmd.args(&["-s", "25:00", "-d", "8"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("错误"))
        .stderr(predicate::str::contains("HH:MM"));
}

#[test]
fn test_negative_duration() {
    let mut cmd = Command::cargo_bin("worktime").unwrap();
    cmd.args(&["-s", "09:00", "-d", "-1"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("错误"))
        .stderr(predicate::str::contains("positive"));
}
```

**Step 2: 更新Cargo.toml添加dev依赖**

```toml
[dev-dependencies]
assert_cmd = "2.0"
predicates = "2.0"
```

**Step 3: 运行集成测试**

```bash
cargo test --test integration_test
```
Expected: Integration tests pass

**Step 4: 提交集成测试**

```bash
git add tests/integration_test.rs Cargo.toml
git commit -m "test: add integration tests"
```

### Task 10: 完善文档和构建

**Files:**
- Modify: `README.md`

**Step 1: 完善README.md文档**

```markdown
# Worktime

一个命令行工具，用于计算距离下班还有多少时间。

## 功能

- 计算距离下班还有多少时间
- 支持自定义上班时间和工作时长
- 24小时制时间格式（HH:MM）
- 自然语言输出（中文）
- 错误处理和友好的错误信息

## 安装

### 从源码安装

```bash
# 克隆仓库
git clone <repository-url>
cd work_time_count_down

# 构建并安装
cargo install --path .
```

### 从crates.io安装（未来）

```bash
cargo install worktime
```

## 使用方法

### 基本用法（使用默认值）

```bash
worktime
```
默认值：09:00上班，工作8小时

### 自定义上班时间和工作时长

```bash
worktime -s 10:00 -d 7.5
```

### 显示帮助信息

```bash
worktime --help
```

## 示例输出

```
$ worktime
还有2小时30分钟下班

$ worktime -s 13:00 -d 4
已下班1小时15分钟

$ worktime -s 25:00 -d 8
错误：Invalid time: Hour must be 0-23, got: 25
请使用 HH:MM 格式，如 09:00
```

## 开发

### 运行测试

```bash
cargo test
```

### 构建发布版本

```bash
cargo build --release
```

## 许可证

MIT
```

**Step 2: 构建发布版本**

```bash
cargo build --release
```
Expected: Successful build, binary created at `target/release/worktime`

**Step 3: 测试最终二进制文件**

```bash
./target/release/worktime --help
./target/release/worktime -s 09:00 -d 8
```
Expected: Works correctly

**Step 4: 提交最终版本**

```bash
git add README.md
git commit -m "docs: complete README with usage examples"
```

---

## 完成检查清单

- [x] 项目结构初始化
- [x] 配置模块实现
- [x] 时间工具模块实现
- [x] 命令行界面实现
- [x] 单元测试
- [x] 集成测试
- [x] 文档完善
- [x] 构建验证

计划完成时间：大约2-3小时