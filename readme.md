A native Linux command-line utility written in Rust that combines system diagnostics, systemd service management, and fast text searching into a single zero-dependency binary.

Key Features

• System Health Diagnostics (status): Reads directly from the Linux /proc filesystem and system utilities to display the active kernel version, uptime, RAM usage, and root partition disk capacity.
• Fast File Search (search): Searches files line-by-line for matching patterns with line-number reporting and case-insensitive (-i) support.
• Systemd Service Control (service): Wraps systemctl to quickly inspect or manage background Linux services (e.g., status, start, stop, restart) directly from the command line.
• Ergonomic CLI Parsing: Built with clap derive macros, providing automatic --help documentation, --version info, subcommand routing, and global -v / --verbose debug logging.


Tech Stack

• Language: Rust
• CLI Argument Parsing: clap (with derive features)
• OS & Process Integration: Rust Standard Library (std::fs, std::process::Command)
