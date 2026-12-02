pub const COLORS: usize = 6;

pub fn color_index(color: u8) -> usize {
    b"roygbv"
        .iter()
        .position(|&c| c == color)
        .unwrap_or_else(|| panic!("invalid color: {}", color as char))
}

pub fn distance(from: usize, to: usize) -> usize {
    match (to + COLORS - from) % COLORS {
        0 => COLORS,
        d => d,
    }
}
