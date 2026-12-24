//! Room codes: what the host reads out and friends type in.
//!
//! The host's network identity is derived from the code, so a guest who knows the code knows
//! exactly which machine to look for and nothing has to be registered anywhere. The flip side is
//! that anyone with the code could pose as the host; it's a party invite, not a password.

/// No vowels (so no words) and nothing that reads like something else (0/O, 1/I/L, 2/Z, 5/S, 8/B).
const ALPHABET: &[u8; 22] = b"34679CDFGHJKMNPQRTVWXY";
/// 22^8 is about 55 billion codes.
pub const LEN: usize = 8;

/// A normalised room code: [`LEN`] characters of the alphabet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code(String);

impl Code {
    /// A code nobody else has.
    pub fn random() -> Code {
        let key = iroh::SecretKey::generate().to_bytes();
        Code::from_entropy(std::array::from_fn(|i| key[i]))
    }

    pub fn from_entropy(bytes: [u8; 8]) -> Code {
        let mut n = u64::from_le_bytes(bytes);
        let base = ALPHABET.len() as u64;
        let mut digit = || {
            let c = ALPHABET[(n % base) as usize] as char;
            n /= base;
            c
        };
        Code((0..LEN).map(|_| digit()).collect())
    }

    /// Read a typed code. Case, spaces and dashes don't matter.
    pub fn parse(s: &str) -> Option<Code> {
        let code: String =
            s.chars().filter(|c| !c.is_whitespace() && *c != '-').map(|c| c.to_ascii_uppercase()).collect();
        (code.len() == LEN && code.chars().all(is_code_char)).then_some(Code(code))
    }

    /// The seed for the host's identity key.
    pub fn seed(&self) -> [u8; 32] {
        blake3::derive_key("golds-gains no-whey-out room code v1", self.0.as_bytes())
    }
}

/// Can this (upper case) character appear in a code?
pub fn is_code_char(c: char) -> bool {
    c.is_ascii() && ALPHABET.contains(&(c as u8))
}

impl std::fmt::Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", &self.0[..LEN / 2], &self.0[LEN / 2..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_codes_are_forgiving_about_case_and_dashes() {
        let code = Code::from_entropy(*b"whey out");
        let shown = code.to_string();
        assert_eq!(shown.len(), LEN + 1);
        assert_eq!(Code::parse(&shown), Some(code.clone()));
        assert_eq!(Code::parse(&format!(" {} ", shown.to_lowercase().replace('-', " "))), Some(code));
        assert_eq!(Code::parse("CDFG-HJK"), None, "too short");
        assert_eq!(Code::parse("CDFG-HJK0"), None, "0 is never in a code");
    }
}
