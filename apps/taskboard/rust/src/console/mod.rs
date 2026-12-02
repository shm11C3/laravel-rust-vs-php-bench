mod import_tasks;
mod inspire;
mod list_tokens;
mod prune_imports;
mod prune_tokens;
mod report_plans;
mod revoke_tokens;

use laravel::schedule::{self, Schedule, Weekday};

use crate::jobs::{SendDueReminders, SendWeeklyDigests};

/// Times are UTC.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.job(SendDueReminders).daily_at("08:00");
    schedule.job(SendWeeklyDigests).weekly_on(Weekday::Monday, "08:00");
    schedule.command("tokens:prune").daily_at("03:00");
    schedule.command("imports:prune").daily_at("03:30");
}
