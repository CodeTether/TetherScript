//! Convert hexadecimal digits to a binary64 Number, rounding once, ties to even.

#[cfg(test)]
mod tests;

pub(super) fn parse(digits: &[char]) -> f64 {
    let (mut bits, mut significand) = (0usize, 0u64);
    let (mut guard, mut sticky) = (false, false);
    for digit in digits {
        let nibble = digit.to_digit(16).expect("lexer checked hexadecimal digit");
        for shift in (0..4).rev() {
            let bit = (nibble >> shift) & 1;
            if bits == 0 && bit == 0 {
                continue;
            }
            bits += 1;
            if bits <= 53 {
                significand = (significand << 1) | u64::from(bit);
            } else if bits == 54 {
                guard = bit != 0;
            } else {
                sticky |= bit != 0;
            }
        }
    }
    if bits > 1024 {
        return f64::INFINITY;
    }
    if guard && (sticky || significand & 1 != 0) {
        significand += 1;
    }
    significand as f64 * 2f64.powi(bits.saturating_sub(53) as i32)
}
