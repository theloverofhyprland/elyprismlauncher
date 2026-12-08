/*
 * Copyright 2015 Petr Mrazek <peterix@gmail.com>
 * Copyright 2021 Jamie Mansfield <jmansfield@cadixdev.org>
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! Rust port of `launcher/MMCTime.cpp` / `launcher/MMCTime.h` (namespace `Time`).

/// Returns a short human-readable string for a duration in seconds,
/// e.g. `3d 2h 4min`. Mirrors `Time::prettifyDuration`.
pub fn prettify_duration(duration: i64, no_days: bool) -> String {
    let mut duration = duration;
    let seconds = duration % 60;
    duration /= 60;
    let minutes = duration % 60;
    duration /= 60;
    let hours = if no_days { duration } else { duration % 24 };
    let days = if no_days { 0 } else { duration / 24 };

    if hours == 0 && days == 0 {
        format!("{minutes}min {seconds}s")
    } else if days == 0 {
        format!("{hours}h {minutes}min")
    } else {
        format!("{days}d {hours}h {minutes}min")
    }
}

/// Returns a string with short form time duration, e.g. `2days  1h  3m  4s 56.0ms`.
/// Milliseconds are only included if `precision` is greater than 0.
/// Mirrors `Time::humanReadableDuration`.
pub fn human_readable_duration(duration: f64, precision: i32) -> String {
    let mut out = String::new();

    let neg = duration < 0.0;
    let duration = if neg { -duration } else { duration };

    // `std::chrono::duration_cast<milliseconds>` truncates; it does not round.
    let millis_total = (duration * 1000.0) as i64;
    let days = millis_total / 86_400_000;
    let hours = (millis_total % 86_400_000) / 3_600_000;
    let minutes = (millis_total % 3_600_000) / 60_000;
    let seconds = (millis_total % 60_000) / 1000;
    let millis = millis_total % 1000;

    let any = days != 0 || hours != 0 || minutes != 0 || seconds != 0;
    // spacing rules follow the C++ implementation, which only looks at the
    // previously printed components (the minus sign does not count as content)
    let space_before_hours = days != 0;
    let space_before_minutes = days != 0 || hours != 0;
    let space_before_seconds = days != 0 || hours != 0 || minutes != 0;
    let space_before_millis = any;

    if neg {
        out.push('-');
    }
    if days != 0 {
        out.push_str(&format!("{days}days"));
    }
    if hours != 0 {
        if space_before_hours {
            out.push(' ');
        }
        out.push_str(&format!("{hours:2}h"));
    }
    if minutes != 0 {
        if space_before_minutes {
            out.push(' ');
        }
        out.push_str(&format!("{minutes:2}m"));
    }
    if any {
        if space_before_seconds {
            out.push(' ');
        }
        out.push_str(&format!("{seconds:2}s"));
    }
    if (millis != 0 && precision > 0) || !any {
        if space_before_millis {
            out.push(' ');
        }
        // The C++ code streams `msc` as an integer; QTextStream precision does not
        // add decimal places to integer output.
        out.push_str(&format!("{millis}ms"));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prettify_basic() {
        assert_eq!(prettify_duration(0, false), "0min 0s");
        assert_eq!(prettify_duration(61, false), "1min 1s");
        assert_eq!(prettify_duration(3600, false), "1h 0min");
        assert_eq!(prettify_duration(86_400 + 3700, false), "1d 1h 1min");
    }

    #[test]
    fn prettify_no_days() {
        // 25 hours = 1500 minutes
        assert_eq!(prettify_duration(25 * 3600, true), "25h 0min");
    }

    #[test]
    fn human_readable_basic() {
        assert_eq!(human_readable_duration(0.0, 0), "0ms");
        assert_eq!(human_readable_duration(4.0, 0), " 4s");
        assert_eq!(human_readable_duration(3664.0, 0), " 1h  1m  4s");
        // matches the C++ implementation: seconds are printed whenever any
        // larger component is present, even if they are zero
        assert_eq!(
            human_readable_duration(2.0 * 86_400.0 + 3600.0, 0),
            "2days  1h  0s"
        );
    }

    #[test]
    fn human_readable_precision_and_negative() {
        assert_eq!(human_readable_duration(1.056, 1), " 1s 56ms");
        // C++ duration_cast truncates fractional milliseconds rather than rounding.
        assert_eq!(human_readable_duration(1.9999, 3), " 1s 999ms");
        assert_eq!(human_readable_duration(0.0006, 3), "0ms");
        // the minutes field is padded to width 2, hence the space after '-'
        assert_eq!(human_readable_duration(-61.0, 0), "- 1m  1s");
    }
}
