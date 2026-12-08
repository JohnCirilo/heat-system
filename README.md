# Heat System

A small Rust simulation of an open-world wanted/heat mechanic. Incidents add heat based on severity and witnesses, wanted levels are capped, and heat decays over time.

## Features

- Configurable maximum level and decay rate
- Witness multiplier with an upper bound
- NaN/negative-input handling
- Wanted-level and active-search queries
- Unit tests and a time-stepped example

## Run

```sh
cargo run --example demo
cargo test
```

## Example

```rust
use heat_system::{HeatConfig, HeatSystem};

let mut heat = HeatSystem::new(HeatConfig::default());
heat.record_incident(2.5, 2);
assert!(heat.is_searching());
heat.tick(4.0);
```

This is an independent game-development utility and is not affiliated with or endorsed by Rockstar Games.

## License

MIT
