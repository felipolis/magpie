use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::ToSql;
use rusqlite::types::{FromSql, FromSqlResult, ToSqlOutput, ValueRef};
use serde::Serialize;

const MILLIS_PER_MINUTE: i64 = 60 * 1000;
const MILLIS_PER_DAY: i64 = 24 * 60 * MILLIS_PER_MINUTE;

/// A point in time, in milliseconds since the Unix epoch.
///
/// The history never reads the clock itself: callers pass the current time in,
/// which keeps every rule about time deterministic and testable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Timestamp(i64);

impl Timestamp {
    #[must_use]
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    #[must_use]
    pub const fn as_millis(self) -> i64 {
        self.0
    }

    /// The current wall-clock time.
    #[must_use]
    pub fn now() -> Self {
        let since_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO);
        Self(i64::try_from(since_epoch.as_millis()).unwrap_or(i64::MAX))
    }

    /// This instant moved back by a whole number of minutes.
    #[must_use]
    pub fn minutes_before(self, minutes: u32) -> Self {
        Self(
            self.0
                .saturating_sub(i64::from(minutes) * MILLIS_PER_MINUTE),
        )
    }

    /// This instant moved back by a whole number of days.
    #[must_use]
    pub fn days_before(self, days: u32) -> Self {
        Self(self.0.saturating_sub(i64::from(days) * MILLIS_PER_DAY))
    }
}

impl ToSql for Timestamp {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl FromSql for Timestamp {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        i64::column_result(value).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_before_moves_back_whole_days() {
        let moment = Timestamp::from_millis(10 * MILLIS_PER_DAY);
        assert_eq!(
            moment.days_before(3),
            Timestamp::from_millis(7 * MILLIS_PER_DAY)
        );
    }

    #[test]
    fn days_before_saturates_instead_of_overflowing() {
        let moment = Timestamp::from_millis(i64::MIN + 1);
        assert_eq!(moment.days_before(1), Timestamp::from_millis(i64::MIN));
    }
}
