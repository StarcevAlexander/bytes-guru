# bytes-guru

**bytes-style byte size formatting and parsing for Rust** — SI (1000) and IEC (1024) scales, KB/KiB units with optional space, bit units (kbit/Mbit) and fractional precision control. Zero dependencies.

## Install

```toml
[dependencies]
bytes-guru = "0.1"
```

## Use

```rust,ignore
use bytes_guru::{format, parse};

assert_eq!(format(1024, false, 0), "1KB");
assert_eq!(parse("1KiB"), Some(1024));
```

## What is covered

- **Format**: picks the largest unit keeping the value below the base, configurable decimals, trailing-zero trimming, SI and IEC scales, decimal bit units.
- **Parse**: case-insensitive unit names, `KiB`/`KB`/`kbit` families, fractional values, round trips at one decimal.
