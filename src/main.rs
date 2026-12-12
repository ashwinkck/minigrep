use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Parser)]
#[command(name = "sys-tool", version, about = "A working Linux system CLI")]
struct Cli {
    /// Enable detailed debug output
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show real Linux kernel, uptime, memory, and disk info
    Status,

    /// Search for text inside a file (minigrep functionality)
    Search {
        /// Text pattern to search for
        query: String,
        /// Path to the file
        file: PathBuf,
        /// Ignore uppercase/lowercase differences
        #[arg(short, long)]
        ignore_case: bool,
    },

    /// Check or manage a systemd service (e.g., NetworkManager, bluetooth)
    Service {
        /// Name of the systemd service
        name: String,
        /// Action: status, start, stop, restart
        #[arg(short, long, default_value = "status")]
        action: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Status => {
            println!("=== System Status ===");

            // 1. Kernel from /proc/version
            if let Ok(kernel) = fs::read_to_string("/proc/version") {
                let short = kernel.split('(').next().unwrap_or(&kernel).trim();
                println!("Kernel : {short}");
            }

            // 2. Uptime via `uptime -p`
            if let Ok(out) = Command::new("uptime").arg("-p").output() {
                println!("Uptime : {}", String::from_utf8_lossy(&out.stdout).trim());
            }

            // 3. Memory via `free -h`
            if let Ok(out) = Command::new("free").arg("-h").output() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(mem_line) = text.lines().nth(1) {
                    let parts: Vec<&str> = mem_line.split_whitespace().collect();
                    if parts.len() >= 3 {
                        println!("Memory : {} used / {} total", parts[2], parts[1]);
                    }
                }
            }

            // 4. Root disk space via `df -h /`
            if let Ok(out) = Command::new("df").args(["-h", "/"]).output() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(disk_line) = text.lines().nth(1) {
                    let parts: Vec<&str> = disk_line.split_whitespace().collect();
                    if parts.len() >= 5 {
                        println!("Disk / : {} used / {} total ({})", parts[2], parts[1], parts[4]);
                    }
                }
            }
        }

        Commands::Search { query, file, ignore_case } => {
            if cli.verbose {
                println!("[DEBUG] Searching '{}' in {:?}", query, file);
            }

            let content = match fs::read_to_string(file) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("Error reading {:?}: {}", file, e);
                    std::process::exit(1);
                }
            };

            let mut matches = 0;
            for (line_num, line) in content.lines().enumerate() {
                let is_match = if *ignore_case {
                    line.to_lowercase().contains(&query.to_lowercase())
                } else {
                    line.contains(query)
                };

                if is_match {
                    println!("{}: {}", line_num + 1, line);
                    matches += 1;
                }
            }

            if matches == 0 {
                println!("No matches found.");
            }
        }

        Commands::Service { name, action } => {
            if cli.verbose {
                println!("[DEBUG] Running: systemctl {action} {name}");
            }

            let _ = Command::new("systemctl")
                .args([action, name])
                .status();
        }
    }
}
