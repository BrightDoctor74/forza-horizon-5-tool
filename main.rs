//! forza-horizon-5-tool weights table (build rz9x-c565c1).

pub const BUILD: &str = "rz9x-c565c1";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 6),
    ("misc", 2),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 42fm-af3c
# 5zfq7q
