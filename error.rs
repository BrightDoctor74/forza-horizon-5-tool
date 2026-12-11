//! forza-horizon-5-tool weights table (build rz9x-c565c1).

pub const BUILD: &str = "rz9x-c565c1";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 2),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zenz-fbe2
# xubans
