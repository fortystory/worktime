# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

`worktime` 是一个命令行工具，用于计算到下班时间的剩余时间。这是一个 Rust 二进制项目，使用 clap 进行命令行参数解析，chrono 进行时间处理。

## 常用命令

### 构建与运行
```bash
# 开发构建
cargo build

# 发布构建
cargo build --release

# 直接运行（带默认参数）
cargo run

# 运行带自定义参数
cargo run -- --start 08:30 --duration 7.5
```

### 测试
```bash
# 运行所有测试
cargo test

# 运行特定测试（根据测试函数名）
cargo test test_function_name

# 运行集成测试
cargo test --test integration_test_name
```

### 代码质量
```bash
# 代码格式化
cargo fmt

# Clippy 检查
cargo clippy

# Clippy 检查并自动修复
cargo clippy --fix
```

### 安装与发布
```bash
# 本地安装
cargo install --path .

# 运行已安装的工具
worktime --start 09:00 --duration 8
```

## 架构概览

### 模块结构
- `src/main.rs` - 二进制入口点，处理命令行参数解析
- `src/lib.rs` - 库入口点，导出 `config` 和 `time_utils` 模块
- `src/config.rs` - 配置结构体定义和验证逻辑
- `src/time_utils.rs` - 时间计算、解析和格式化功能

### 数据流
1. 命令行参数通过 clap 解析为 `Args` 结构体
2. `Args` 转换为 `Config` 并进行验证
3. `Config` 传递给 `time_utils::calculate_work_time_remaining()`
4. 时间计算流程：
   - 解析时间字符串为 `NaiveTime`
   - 计算下班时间（考虑跨午夜情况）
   - 计算当前时间与下班时间的差值
   - 格式化为自然语言输出

### 关键设计要点
- **错误处理**：使用自定义 `TimeError` 枚举，实现 `std::error::Error` trait
- **时间处理**：使用 `chrono` 库，所有时间计算基于 `NaiveTime`
- **配置验证**：`Config::validate()` 方法检查时间格式和工作时长有效性
- **国际化**：输出消息使用中文，但错误处理支持国际化扩展
- **时间格式**：使用24小时制(HH:MM)，不解析AM/PM
- **输出格式**：自然语言描述（如"还有2小时30分钟下班"）
- **参数设计**：可选参数带默认值（--start默认09:00，--duration默认8小时）
- **休息时间**：不考虑休息时间，简单计算从上班时间开始的工作时长

### 测试策略
- **开发依赖**：使用 `assert_cmd` 和 `predicates` 进行命令行集成测试
- **测试位置**：测试通常位于 `tests/` 目录（当前为空）或使用 `#[cfg(test)]` 模块
- **测试重点**：验证命令行参数解析、时间计算正确性、错误处理

## 开发注意事项

1. **时间格式**：所有时间使用 24 小时制 (HH:MM)，解析逻辑在 `time_utils::parse_time_string()`
2. **浮点精度**：工作时长使用 `f64`，计算时转换为分钟进行整数运算
3. **跨午夜处理**：`calculate_end_time()` 函数处理工作时间跨越午夜的情况
4. **输出格式化**：`format_time_difference()` 根据时间差生成自然语言描述

## 扩展建议

当添加新功能时：
- 新的命令行参数应添加到 `Args` 结构体并更新 `Config`
- 时间计算逻辑应放在 `time_utils` 模块中
- 配置验证逻辑应扩展 `Config::validate()` 方法
- 集成测试应验证命令行行为