//! Nexus Cargo Toml — Manifest helpers for Esslinger / LuminaOS crates.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PackageMeta {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    package: PackageMeta,
}

pub fn parse_package(toml_src: &str) -> Result<PackageMeta, toml::de::Error> {
    toml::from_str::<Manifest>(toml_src).map(|m| m.package)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_package_name() {
        let src = r#"
            [package]
            name = "nexus-cargo"
            version = "0.1.0"
        "#;
        let pkg = parse_package(src).expect("parse");
        assert_eq!(pkg.name, "nexus-cargo");
    }
}
