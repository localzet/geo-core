#![forbid(unsafe_code)]
use std::io::{self, Read, Write};
use localzet_geo_core::{Request, compare};

const MAX_INPUT_BYTES: u64 = 32 * 1024 * 1024;

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--version"] {
        println!("geo-core {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.as_slice() != ["compare"] {
        return Err("usage: geo-core compare < request.json > report.json".into());
    }
    let mut bytes = Vec::new();
    io::stdin().lock().take(MAX_INPUT_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err("input exceeds 32 MiB".into());
    }
    let request: Request = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let report = compare(&request)?;
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &report).map_err(|e| e.to_string())?;
    out.write_all(b"\n").map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("geo-core: {e}");
        std::process::exit(1);
    }
}
