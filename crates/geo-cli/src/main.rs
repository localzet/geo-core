#![forbid(unsafe_code)]
use std::io::{self, Read, Write};
use localzet_geo_core::{GroupRequest, Request, compare, group_cartographic};

const MAX_INPUT_BYTES: u64 = 32 * 1024 * 1024;

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--version"] {
        println!("geo-core {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.as_slice() != ["compare"] && args.as_slice() != ["group"] {
        return Err("usage: geo-core compare|group < request.json > report.json".into());
    }
    let mut bytes = Vec::new();
    io::stdin().lock().take(MAX_INPUT_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err("input exceeds 32 MiB".into());
    }
    let mut out = io::stdout().lock();
    if args[0] == "compare" {
        let request: Request = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut out, &compare(&request)?).map_err(|e| e.to_string())?;
    } else {
        let request: GroupRequest = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut out, &group_cartographic(&request)?).map_err(|e| e.to_string())?;
    }
    out.write_all(b"\n").map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("geo-core: {e}");
        std::process::exit(1);
    }
}
