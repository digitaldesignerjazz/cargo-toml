# nexus-cargo

Rust-Crate und öffentliches Manifest für den Nexus-Stack.

- Repo: https://github.com/digitaldesignerjazz/cargo-toml
- Crate-Name auf crates.io: `nexus-cargo` (frei, Stand 2026-08-31)
- Lizenz: MIT OR Apache-2.0

`cargo-toml` / `cargo_toml` sind auf der Registry bereits vergeben. Deshalb heißt das Paket `nexus-cargo`.

## Lokal

```bash
cargo test
cargo run -- Cargo.toml
cargo publish --dry-run
```

## Veröffentlichen auf crates.io

1. Konto auf https://crates.io — E-Mail bestätigen.
2. API-Token unter https://crates.io/settings/tokens erzeugen.
3. Token als GitHub-Secret `CARGO_REGISTRY_TOKEN` in diesem Repo speichern.
4. Workflow *crates.io* manuell starten, oder ein GitHub-Release `v0.1.0` anlegen.

Direkt von einer Maschine mit Rust:

```bash
export CARGO_REGISTRY_TOKEN=dein_token
cargo publish
```

Nach dem Upload: https://crates.io/crates/nexus-cargo

Teil von LuminaOS / Nexus / Esslinger Consulting Inc.
