use nexus_cargo::parse_package;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "Cargo.toml".into());
    match fs::read_to_string(&path) {
        Ok(src) => match parse_package(&src) {
            Ok(pkg) => {
                println!("LuminaOS / Nexus Cargo");
                println!("  crate   {}", pkg.name);
                println!("  version {}", pkg.version);
                if let Some(d) = pkg.description {
                    println!("  {}", d);
                }
            }
            Err(e) => {
                eprintln!("parse error: {e}");
                std::process::exit(1);
            }
        },
        Err(e) => {
            eprintln!("read {path}: {e}");
            std::process::exit(1);
        }
    }
}
