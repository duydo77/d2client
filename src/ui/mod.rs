use colored::Colorize;
use crate::core::types::D2Response;

pub fn print_separator(name: &str) {
    let line = "#".repeat(60);
    if name.is_empty() {
        eprintln!("{}", line.dimmed());
    } else {
        let label = format!(" {} ", name);
        let pad = 60usize.saturating_sub(label.len());
        let left = pad / 2;
        let right = pad - left;
        eprintln!("\n{}{}{}\n", "#".repeat(left).dimmed(), label.bold(), "#".repeat(right).dimmed());
    }
}

pub fn print_response(res: &D2Response) {
    // Metadata → stderr
    let status_str = format!("HTTP {}", res.status);
    let colored_status = if res.status < 300 {
        status_str.green()
    } else if res.status < 400 {
        status_str.yellow()
    } else {
        status_str.red()
    };
    eprintln!("{} | {}ms", colored_status, res.latency_ms);

    for (k, v) in &res.headers {
        eprintln!("{}: {}", k.cyan(), v);
    }
    eprintln!();

    // Body → stdout (pipeable to jq)
    println!("{}", res.body);
}
