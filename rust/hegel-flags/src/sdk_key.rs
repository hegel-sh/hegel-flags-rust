//! SDK tokens are printable only in redacted form.
const ALPHABET: &[u8] = b"0123456789abcdefghjkmnpqrstvwxyz";
/// Validated environment credential.
pub struct SdkKey(pub(crate) String);
/// Invalid prefix, encoding or checksum.
#[derive(Debug)]
pub struct InvalidSdkKey;
impl std::fmt::Display for InvalidSdkKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Invalid Hegel SDK key")
    }
}
impl std::error::Error for InvalidSdkKey {}
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for b in bytes {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 == 1 { 0xedb88320 } else { 0 }
        }
    }
    !crc
}
impl SdkKey {
    /// Check local token syntax before attempting a request.
    pub fn parse(s: &str) -> Result<Self, InvalidSdkKey> {
        let payload = s.strip_prefix("hegel_sdk_").ok_or(InvalidSdkKey)?;
        if payload.len() != 84
            || !payload.bytes().all(|b| ALPHABET.contains(&b))
            || !payload.starts_with(|c: char| ('0'..='7').contains(&c))
        {
            return Err(InvalidSdkKey);
        }
        let (body, checksum) = s.split_at_checked(88).ok_or(InvalidSdkKey)?;
        let check = checksum.bytes().try_fold(0u32, |n, b| {
            ALPHABET
                .iter()
                .position(|c| *c == b)
                .map(|v| (n << 5) | v as u32)
        });
        if check != Some(crc32(body.as_bytes()) & 0x3fffffff) {
            return Err(InvalidSdkKey);
        }
        Ok(Self(s.into()))
    }
}
impl std::fmt::Display for SdkKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}…", self.0.get(..36).unwrap_or("hegel_sdk_"))
    }
}
impl std::fmt::Debug for SdkKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
