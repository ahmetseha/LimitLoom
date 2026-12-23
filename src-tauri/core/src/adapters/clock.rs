use std::time::Instant;

use jiff::{Timestamp, tz::TimeZone};

use crate::application::ports::{Clock, Moment};

pub struct SystemClock {
    started: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Moment {
        Moment {
            utc: Timestamp::now(),
            mono: self.started.elapsed(),
        }
    }

    fn time_zone(&self) -> TimeZone {
        TimeZone::system()
    }
}
