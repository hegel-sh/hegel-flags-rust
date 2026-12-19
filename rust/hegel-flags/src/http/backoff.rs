//! Bound retries and respect server deadlines even after a Lambda thaw.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
pub(super) struct Backoff {
    seed: u64,
    seconds: u64,
}
impl Backoff {
    pub fn new() -> Self {
        Self {
            seed: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
                | 1,
            seconds: 1,
        }
    }
    pub fn reset(&mut self) {
        self.seconds = 1
    }
    pub fn next(&mut self) -> Duration {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let delay = Duration::from_millis(self.seed % (self.seconds * 1000 + 1));
        self.seconds = (self.seconds * 2).min(300);
        delay
    }
}
pub(super) fn retry_after(s: &str, now: SystemTime) -> Option<Duration> {
    if let Ok(seconds) = s.parse::<u32>() {
        return Some(Duration::from_secs(seconds.into()));
    }
    // IMF-fixdate, the canonical HTTP response date.
    let mut fields = s.split_ascii_whitespace();
    fields.next()?;
    let day = fields.next()?.parse::<u64>().ok()?;
    let name = fields.next()?;
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|m| *m == name)?;
    let year = fields.next()?.parse::<u64>().ok()?;
    if !(1970..=9999).contains(&year) {
        return None;
    }
    let mut clock = fields.next()?.split(':').map(str::parse::<u64>);
    let (h, m, sec) = (
        clock.next()?.ok()?,
        clock.next()?.ok()?,
        clock.next()?.ok()?,
    );
    if h > 23
        || m > 59
        || sec > 59
        || fields.next()? != "GMT"
        || fields.next().is_some()
        || clock.next().is_some()
    {
        return None;
    }
    let leap = |y: u64| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let lengths = [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if day == 0 || day > *lengths.get(month)? {
        return None;
    }
    let days = (1970..year).map(|y| 365 + u64::from(leap(y))).sum::<u64>()
        + lengths.iter().take(month).sum::<u64>()
        + day
        - 1;
    let at = UNIX_EPOCH.checked_add(Duration::from_secs(days * 86400 + h * 3600 + m * 60 + sec))?;
    Some(at.duration_since(now).unwrap_or_default())
}
#[test]
fn both_retry_formats_are_supported() {
    assert_eq!(retry_after("60", UNIX_EPOCH), Some(Duration::from_secs(60)));
    assert_eq!(
        retry_after("Sun, 06 Nov 1994 08:49:37 GMT", UNIX_EPOCH),
        Some(Duration::from_secs(784111777))
    )
}
