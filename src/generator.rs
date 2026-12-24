use rand::Rng;
use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use zeroize::Zeroizing;

const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const DIGITS: &[u8] = b"23456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{};:,.?";

#[derive(Clone, Copy)]
pub struct Options {
    pub length: usize,
    pub lower: bool,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            length: 20,
            lower: true,
            upper: true,
            digits: true,
            symbols: true,
        }
    }
}

/// Generates a password that contains at least one character from every enabled class.
pub fn generate(opts: Options) -> Zeroizing<String> {
    let mut classes: Vec<&[u8]> = Vec::new();
    if opts.lower {
        classes.push(LOWER);
    }
    if opts.upper {
        classes.push(UPPER);
    }
    if opts.digits {
        classes.push(DIGITS);
    }
    if opts.symbols {
        classes.push(SYMBOLS);
    }
    if classes.is_empty() {
        classes.push(LOWER);
    }
    let length = opts.length.max(classes.len());
    let all: Vec<u8> = classes.concat();

    let mut rng = OsRng;
    let mut chars = Zeroizing::new(Vec::with_capacity(length));
    for class in &classes {
        chars.push(class[rng.gen_range(0..class.len())]);
    }
    while chars.len() < length {
        chars.push(all[rng.gen_range(0..all.len())]);
    }
    chars.shuffle(&mut rng);
    Zeroizing::new(chars.iter().map(|&b| b as char).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_length_and_classes() {
        let opts = Options {
            length: 32,
            ..Default::default()
        };
        for _ in 0..50 {
            let p = generate(opts);
            assert_eq!(p.len(), 32);
            assert!(p.bytes().any(|b| LOWER.contains(&b)));
            assert!(p.bytes().any(|b| UPPER.contains(&b)));
            assert!(p.bytes().any(|b| DIGITS.contains(&b)));
            assert!(p.bytes().any(|b| SYMBOLS.contains(&b)));
        }
    }

    #[test]
    fn digits_only() {
        let p = generate(Options {
            length: 8,
            lower: false,
            upper: false,
            digits: true,
            symbols: false,
        });
        assert!(p.bytes().all(|b| DIGITS.contains(&b)));
    }
}
