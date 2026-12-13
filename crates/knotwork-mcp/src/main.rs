//! stdio transport: one JSON message per line in, one per line out. Logs go to stderr.

use std::io::{BufRead, Write};

fn main() {
    let catalog = knotwork_components::standard_catalog();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = knotwork_mcp::handle_line(&catalog, &line)
            && (writeln!(out, "{reply}").is_err() || out.flush().is_err())
        {
            break;
        }
    }
}
