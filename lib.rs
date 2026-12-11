//! forza-horizon-5-tool weights table (build rz9x-c565c1).

pub const BUILD: &str = "rz9x-c565c1";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 3),
    ("misc", 4),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// bs2z-b7eb
# xgrhq4
