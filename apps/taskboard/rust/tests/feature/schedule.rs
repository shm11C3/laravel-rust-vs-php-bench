use laravel::testing::prelude::*;

#[laravel::test]
async fn reminders_run_daily_and_digests_on_mondays_at_eight_utc(app: Application) {
    app.command("schedule:list --json")
        .await
        .assert_successful()
        .assert_output_contains(
            r#""expression":"0 8 * * *","command":"app::jobs::send_due_reminders::SendDueReminders""#,
        )
        .assert_output_contains(
            r#""expression":"0 8 * * 1","command":"app::jobs::send_weekly_digests::SendWeeklyDigests""#,
        );
}

#[laravel::test]
async fn expired_tokens_and_abandoned_imports_are_pruned_nightly(app: Application) {
    app.command("schedule:list --json")
        .await
        .assert_successful()
        .assert_output_contains(r#""expression":"0 3 * * *","command":"app tokens:prune""#)
        .assert_output_contains(r#""expression":"30 3 * * *","command":"app imports:prune""#);
}
