//! Terminal output. `anstream` removes the colors when the output is not a
//! terminal or when `NO_COLOR` is set.

use std::fmt::Display;

use anstream::{eprintln, println};
use owo_colors::OwoColorize;

pub fn step(verb: &str, id: &str) {
    println!("\n{} {} {}", "==>".blue().bold(), verb.bold(), id.cyan());
}

pub fn success(message: impl Display) {
    println!("{} {message}", "✓".green().bold());
}

pub fn info(message: impl Display) {
    println!("{} {message}", "•".blue().bold());
}

pub fn warn(message: impl Display) {
    eprintln!("{} {message}", "!".yellow().bold());
}

pub fn error(error: &anyhow::Error) {
    eprintln!("{} {error:#}", "error:".red().bold());
}

pub fn summary(parts: &[(usize, &str, owo_colors::AnsiColors)]) {
    let parts: Vec<String> = parts
        .iter()
        .map(|(count, label, color)| {
            if *count == 0 {
                format!("{count} {label}").dimmed().to_string()
            } else {
                format!("{} {label}", count.color(*color).bold())
            }
        })
        .collect();
    println!("\n{}", parts.join(&" · ".dimmed().to_string()));
}
