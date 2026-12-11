// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/minecraft/ParseUtils.cpp` — `timeToS3Time`.
//!
//! `QDateTime` parsing/formatting stays on the C++ side; this port takes the
//! timestamp body (already formatted `yyyy-MM-ddTHH:mm:ss`) plus the UTC
//! offset in seconds and reproduces the offset arithmetic and formatting
//! verbatim — including the C++'s rounding behaviour (offset seconds are
//! folded into minutes rather than rounded).

/// Mirrors the offset arithmetic of `QString timeToS3Time(QDateTime)`.
///
/// Given `offset_raw` (as `time.offsetFromUtc()`), returns
/// `(negative, hours, minutes)` exactly as the C++ computes them.
pub fn s3_offset_parts(offset_raw: i64) -> (bool, i64, i64) {
    let negative = offset_raw < 0;
    let mut offset_abs = offset_raw.abs();

    let offset_seconds = offset_abs % 60;
    offset_abs -= offset_seconds;

    let mut offset_minutes = offset_abs % 3600;
    offset_abs -= offset_minutes;
    offset_minutes /= 60;

    let offset_hours = offset_abs / 3600;

    (negative, offset_hours, offset_minutes)
}

/// Mirrors `QString timeToS3Time(QDateTime time)` given the timestamp body
/// (everything the C++ `time.toString("yyyy-MM-ddTHH:mm:ss")` produces).
pub fn time_to_s3_time(timestamp_body: &str, offset_from_utc_seconds: i64) -> String {
    let (negative, hours, minutes) = s3_offset_parts(offset_from_utc_seconds);
    format!("{timestamp_body}{}{hours:02}:{minutes:02}", if negative { '-' } else { '+' })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_offset_is_zululess_plus() {
        assert_eq!(time_to_s3_time("2024-01-01T12:00:00", 0), "2024-01-01T12:00:00+00:00");
    }

    #[test]
    fn positive_offset_folds_seconds_into_minutes() {
        // 3665s = 1h 1m 5s; the C++ drops the leftover 5s and adds it to
        // nothing — minutes come from (abs - seconds) % 3600 / 60.
        assert_eq!(time_to_s3_time("2024-01-01T12:00:00", 3665), "2024-01-01T12:00:00+01:01");
        assert_eq!(time_to_s3_time("2024-01-01T12:00:00", 7200), "2024-01-01T12:00:00+02:00");
    }

    #[test]
    fn negative_offset_keeps_sign() {
        assert_eq!(time_to_s3_time("2024-01-01T12:00:00", -10800), "2024-01-01T12:00:00-03:00");
    }

    #[test]
    fn parts_math_matches_c_plus_plus() {
        assert_eq!(s3_offset_parts(3665), (false, 1, 1));
        assert_eq!(s3_offset_parts(-10800), (true, 3, 0));
        assert_eq!(s3_offset_parts(59), (false, 0, 0)); // sub-minute offset is dropped
    }
}
