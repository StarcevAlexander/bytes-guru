//! bytes-style byte size formatting and parsing: SI (1000) and IEC (1024)
//! scales, KB/KiB units with optional space, bit units and fractional
//! precision control. Zero dependencies.
//!
//! ```rust,ignore
//! use bytes_guru::{format, parse};
//!
//! assert_eq!(format(1024, false, 0), "1KB");
//! assert_eq!(parse("1KiB"), Some(1024));
//! ```

/// Шкала единиц.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    /// Десятичная: 1000 байт в KB (SI).
    Si,
    /// Двоичная: 1024 байта в KiB (IEC).
    Iec,
}

const SI_UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"];
const IEC_UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB", "ZiB", "YiB"];

/// Форматирует байты: выбирает наибольшую единицу, дающую значение < базы,
/// округляет до `decimals` знаков, хвостовые нули убираются.
pub fn format(bytes: u64, iec: bool, decimals: usize) -> String {
    let units = if iec { IEC_UNITS } else { SI_UNITS };
    let base = if iec { 1024f64 } else { 1000f64 };
    let mut value = bytes as f64;
    let mut unit_index = 0usize;
    while value >= base && unit_index + 1 < units.len() {
        value /= base;
        unit_index += 1;
    }
    let rounded = round_to(value, decimals);
    let rendered = trim_zeros(&rounded);
    format!("{rendered}{}", units[unit_index])
}

/// Форматирует биты: kbit/Mbit/Gbit по 1000.
pub fn format_bits(bits: u64, decimals: usize) -> String {
    let units = ["bit", "kbit", "Mbit", "Gbit", "Tbit", "Pbit"];
    let mut value = bits as f64;
    let mut unit_index = 0usize;
    while value >= 1000.0 && unit_index + 1 < units.len() {
        value /= 1000.0;
        unit_index += 1;
    }
    let rounded = round_to(value, decimals);
    format!("{}{}", trim_zeros(&rounded), units[unit_index])
}

/// Разбирает строку вида `1KB`, `1.5MiB`, `10 kbit` в число (байт или бит).
pub fn parse(text: &str) -> Option<u64> {
    let lower = text.trim().to_ascii_lowercase();
    let is_bits = lower.ends_with("bit");
    let body = if is_bits {
        let without_bit = lower.strip_suffix("bit")?;
        let without_i = without_bit.strip_suffix('i').unwrap_or(without_bit);
        without_i.strip_suffix('b').unwrap_or(without_i)
    } else {
        lower.strip_suffix('b')?
    };
    let split_at = body
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(body.len());
    let (number_text, unit) = body.split_at(split_at);
    let number: f64 = number_text.trim().parse().ok()?;
    let (base, index): (f64, i32) = match unit.trim() {
        "" | "b" => (1000.0, 0),
        "k" | "kb" => (1000.0, 1),
        "m" | "mb" => (1000.0, 2),
        "g" | "gb" => (1000.0, 3),
        "t" | "tb" => (1000.0, 4),
        "ki" | "kib" => (1024.0, 1),
        "mi" | "mib" => (1024.0, 2),
        "gi" | "gib" => (1024.0, 3),
        "ti" | "tib" => (1024.0, 4),
        _ => return None,
    };
    Some((number * base.powi(index)).round() as u64)
}

fn round_to(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

fn trim_zeros(rendered: &str) -> String {
    if rendered.contains('.') {
        rendered
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        rendered.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_si_and_iec() {
        assert_eq!(format(0, false, 0), "0B");
        assert_eq!(format(999, false, 1), "999B");
        assert_eq!(format(1000, false, 0), "1KB");
        assert_eq!(format(1500, false, 1), "1.5KB");
        assert_eq!(format(1024, true, 0), "1KiB");
        assert_eq!(format(1536, true, 1), "1.5KiB");
        assert_eq!(format(1_048_576, true, 0), "1MiB");
    }

    #[test]
    fn bit_formatting_uses_decimal() {
        assert_eq!(format_bits(1000, 0), "1kbit");
        assert_eq!(format_bits(1_500_000, 1), "1.5Mbit");
    }

    #[test]
    fn parses_si_iec_and_bits() {
        assert_eq!(parse("1KB"), Some(1000));
        assert_eq!(parse("1.5MB"), Some(1_500_000));
        assert_eq!(parse("1KiB"), Some(1024));
        assert_eq!(parse("2GiB"), Some(2 * 1024 * 1024 * 1024));
        assert_eq!(parse("10 kbit"), Some(10_000));
    }

    #[test]
    fn round_trips_small_values() {
        for bytes in [1u64, 999, 1000, 1500] {
            let rendered = format(bytes, false, 1);
            assert_eq!(parse(&rendered), Some(bytes), "round trip {bytes}");
        }
        let rendered = format(1024, true, 1);
        assert_eq!(parse(&rendered), Some(1024), "IEC round trip");
    }
}
