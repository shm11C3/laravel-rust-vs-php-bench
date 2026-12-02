use laravel::testing::prelude::*;

#[laravel::test]
async fn reminders_run_daily_and_digests_on_mondays_at_eight_utc(app: Application) {
    app.command("schedule:list --json")
        .await
        .assert_successful()
        .assert_output_contains(
            r#""expression":"0 8 * * *","command":"taskboard_listeners::jobs::send_due_reminders::SendDueReminders""#,
        )
        .assert_output_contains(
            r#""expression":"0 8 * * 1","command":"taskboard_domain::jobs::send_weekly_digests::SendWeeklyDigests""#,
        );
}
