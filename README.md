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