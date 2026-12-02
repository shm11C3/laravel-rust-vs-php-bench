mod inspire;

use laravel::schedule::{self, Schedule, Weekday};

use crate::jobs::{SendDueReminders, SendWeeklyDigests};

/// Times are UTC.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.job(SendDueReminders).daily_at("08:00");
    schedule.job(SendWeeklyDigests).weekly_on(Weekday::Monday, "08:00");
}
