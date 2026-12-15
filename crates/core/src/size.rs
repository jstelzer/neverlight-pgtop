//! A size as people write it in a config file: `16GiB`, `512MB`, `8G`.
//! Units count in 1024s, as Postgres reads `kB`, `MB` and `GB`; `KiB`,
//! `MiB`, `GiB` and `TiB` mean the same. Kept in the file as written.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteSize {
    bytes: u64,
    written: String,
}

impl ByteSize {
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl FromStr for ByteSize {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let written = s.trim();
        let split = written
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(written.len());
        let (number, unit) = written.split_at(split);
        let invalid =
            || format!("not a size: {written:?} (a whole number and a unit: 16GiB, 512MB, 8G)");
        let n: u64 = number.parse().map_err(|_| invalid())?;
        let shift = match unit.trim() {
            "" | "B" => 0,
            "k" | "kB" | "K" | "KB" | "KiB" => 10,
            "M" | "MB" | "MiB" => 20,
            "G" | "GB" | "GiB" => 30,
            "T" | "TB" | "TiB" => 40,
            _ => return Err(invalid()),
        };
        let bytes = n
            .checked_shl(shift)
            .filter(|b| b >> shift == n)
            .ok_or_else(invalid)?;
        if bytes == 0 {
            return Err(format!("not a size: {written:?} is zero"));
        }
        Ok(ByteSize {
            bytes,
            written: written.to_string(),
        })
    }
}

impl fmt::Display for ByteSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.written)
    }
}

impl Serialize for ByteSize {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.written)
    }
}

impl<'de> Deserialize<'de> for ByteSize {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
#[path = "size_tests.rs"]
mod tests;
