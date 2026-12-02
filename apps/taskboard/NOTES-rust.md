# Rust implementation notes

Where the Rust app differs from CONTRACT.md, or settles something the contract leaves open.

## Phase 1

- **flash:** Success messages are flashed to the session with `Redirect::with("success", ..)`. `HandleInertiaRequests` shares them as `props.flash.success`, not as Inertia's page-level `flash`. The page contract accepts either.
- **Registration email:** `POST /register` lowercases the email with `#[transform(lowercase)]` before the `unique` check and storage, and login lowercases too. PostgreSQL compares text case-sensitively, so without this `Ada@x.com` and `ada@x.com` could register as two accounts. Invitation emails are stored as entered and matched case-insensitively (agreed with the PHP agent).
- **Login throttling:** `POST /login` allows 5 failed attempts per email+IP per minute, following the framework's auth guide and the Laravel starter kits. This isn't in the contract.
- **`GET /invitations/{token}`:** The route binds the invitation by its `token` column (`{invitation:token}`), so only an unknown token returns 404. Expired or accepted invitations still render. `POST /invitation-acceptances` then refuses them with a `token` error.
- **Order of checks:** Most endpoints authorize before validating: through `#[validate(authorize(..))]` on the input, or because the handler checks the policy before any input-dependent work. Some routes are bound by a child model (`/labels/{label}`, `/columns/{column}`, `/memberships/{membership}`, ...) and need the parent project or organization before they can authorize. On those, the handler authorizes after the body is validated, so a forbidden user who also sends invalid input sees validation errors instead of a 403. Valid input from a forbidden user still gets the 403 or 404.
- **`activities.project_id`** is nullable so organization-level `member_joined` entries can be stored (agreed with the PHP agent).
- **`task_labels`** is a plain join table (`task_id`, `label_id`, unique pair) without an id or timestamps.
- **Dashboard:** The phase-1 placeholder renders `Dashboard` with empty arrays for all five props. Phase 3 fills them in.

## フェーズ2

- **Rules agreed with the PHP agent where the contract is open:**
  - Positions, end-of-column placement and the WIP count cover every task in a column, subtasks included. WIP counts only open tasks. Subtasks go to the end of their parent's column without a WIP check.
  - A task created in a done column starts out completed, with no TaskCompleted and no next occurrence.
  - Completing a task moves it to the end of the first done column; reopening moves it to the end of the first open column. If no such column exists, the task stays where it is. `/move` into a done column completes the task, and moving out of one into an open column reopens it. Both dispatch TaskMoved, and so does any move between columns. The completion endpoints dispatch only TaskCompleted or TaskReopened.
  - The next recurring task goes through the normal create path. Its reporter is whoever completed the original, and it copies the labels. It lands in the first open column (the current column if every column is done) and ignores WIP. It dispatches TaskCreated, plus TaskAssigned when the copied assignee isn't the completer. Without a due date, its due date counts from today in the completer's timezone.
  - Tasks/Index includes subtasks. `due=week` means today through this Sunday, and `overdue` means before today, both in the user's timezone. `q` matches literally, case-insensitively, against the title and description. Filters that don't parse are ignored. `filters` echoes only the keys that took effect, as strings (`{}` when none did).
  - `members` on Tasks/Create, Show, Edit and Index lists the assignable users: project viewers who aren't guests.
  - PUT /tasks dispatches TaskUpdated with only the fields that changed. PUT /tasks/{t}/labels dispatches it as `{labels: [old_ids, new_ids]}` (sorted IDs), and only when the set changes. Unassigning dispatches TaskAssigned with `to: None`. Assigning the same person again does nothing.
  - Mentions apply the contract's regex literally, so `@bob.` doesn't match Bob.
- **CommentEdited:** This event isn't in the SPEC's list. PUT /comments syncs the Mention rows and dispatches CommentEdited with only the newly mentioned user IDs, so phase 3 can notify them. CommentPosted fires only when a comment is posted.
- **TaskReopened:** Added for reopening, matching the `task_reopened` activity kind.
- **Attachment mime:** Detected from the file's bytes; otherwise the type the browser sent; otherwise `application/octet-stream`. Downloads send the stored mime and the original filename. The original filename is kept to 200 characters so the stored path fits its column. The page decides whether to show the delete button by comparing the uploader with the current user. It doesn't read `can_delete`, which the props still include.
- **Files are deleted after the commit:** DELETE /tasks and DELETE /attachments remove the files from the `local` disk once the database delete has committed, including the files of deleted subtasks.
- **Order of checks:** Every task-bound route (`/tasks/{task}/...`, `/comments/{comment}`, `/checklist-items/{checklist_item}`, ...) validates the body before authorizing, as described for child-bound routes in phase 1. POST /projects/{project}/tasks authorizes first through `#[validate(authorize(..))]`.
- **`can_edit`, `can_delete` and `can.update`** come from the same `ProjectPolicy` checks as the endpoints, so they're false on archived projects.
- **Checklist items:** Deleting one renumbers the rest from zero.

## フェーズ3

- **How the listeners run:** Every listener in `src/listeners/` runs in-process once the dispatching transaction commits. They cover the activity log, notifications, automation rules, and queueing webhooks. Notification and mention emails are queued with `mail::to(..).queue(..)`, and webhooks go out through the queued `DeliverWebhook` job. The jobs (`ExportTasks`, `SendDueReminders`, `SendWeeklyDigests`) send their mail with `send`. The framework runs one event's listeners in order of their module paths, so `activity_log` records an event before `automation` runs the rules it triggers.
- **Chaining depth:** The framework runs after-commit listeners in a task of their own and restores the context they were registered in. A tokio task-local therefore doesn't reach the listeners that a rule's actions trigger. The depth is kept as a hidden context value (`context::add_hidden`), set while rules run and restored afterward. Every event that a rule action raises counts one level, including the `task_created` of a recurring task that a rule completed.
- **HMAC:** `laravel::crypt` doesn't expose its HMAC helper. Signing uses the `hmac`, `sha2`, and `hex` crates, which were already in the dependency tree. `getrandom` makes the 32-byte webhook secret, because `laravel::str` only generates alphanumeric strings.
- **`NotificationData.actor_name` is now `Option<String>`:** due_soon notifications have no actor and store `null`, as in the PHP app.
- **Order of checks:** POST /saved-filters, POST /exports, and POST /organizations/{o}/webhooks authorize before validating, through `#[validate(authorize(..))]`. The automation rule form is shared by store and update. Update binds the rule rather than the organization, so the form only requires a login (like `LabelForm`). Both handlers authorize before they check the rule's values against the organization. A forbidden user who sends a structurally invalid rule therefore sees validation errors instead of a 403. PUT /webhooks/{webhook} works the same way.
- **`/notification-reads/{user_notification}`:** The route parameter is named after the model so route model binding finds `UserNotification`. The URL is unchanged.
- **`TaskStatus`:** The task list's `open/done/all` filter moved to `models::TaskStatus`, so the export job and the list share it.
- **Timestamps in webhook payloads:** `occurred_at` and the record's timestamps use the app's usual Timestamp serialization, not PHP's six-digit microseconds.
- **Shared resources:** `ActivityEntry` and `NotificationEntry` in `http/resources.rs` give the activity feed, the task page, the notification list, and the dashboard one shape each.

### Decisions matching the PHP app

Where the contract leaves room, these follow the PHP app's choices; see NOTES-php "フェーズ3".

- **Activity log:**
  - `properties` is always an object (`{}` when a kind has none). task_moved stores column IDs.
  - member_joined is logged on the organization alone.
  - TaskReopened is logged but has no webhook event. CommentEdited is neither logged nor delivered.
- **Notifications:**
  - task_assigned goes to the new assignee unless they assigned themselves.
  - mentioned (with `MentionedMail`) covers the mentions of new comments and the new mentions of edits. Its actor is the comment's author.
  - commented goes to watchers other than the author and the mentioned members, and sends no email.
  - The excerpt is the first 100 characters, followed by `...` when the body was cut.
  - The list puts unread notifications first, then sorts by created_at desc and id desc. Marking a read notification read again keeps its read_at. An unknown or someone else's ID returns 404.
- **Saved filters:**
  - `{}` is allowed. Unknown keys give a `filters` error.
  - Values must be strings of at most 200 characters (`filters.<key>`). Null values aren't stored.
  - Saving needs "view project", so it works on archived projects too.
- **Time report:**
  - Both ends of the period count: 366 days is allowed, 367 gives a `to` error.
  - The `null` label row only appears when there is unlabelled time. Ties are broken by ID, and the `null` label sorts last.
  - Every week that overlaps the period is listed.
- **Export:**
  - The status defaults to all.
  - Rows include subtasks, by number. Fields are quoted only when needed, and lines end with `\n`.
  - completed_at is written as `YYYY-MM-DDTHH:MM:SSZ`. Labels are sorted by name and joined with `;`.
  - There's no download endpoint, so `ExportReadyMail` attaches the file from the `local` disk.
- **Automation rules:**
  - The page lists every project in the organization, private and archived ones included, and every member, guests included.
  - `enabled` defaults to true on create and keeps its value on update.
  - Values are checked only for is/is_not conditions. is_set/is_not_set store `null`.
  - With an invalid project, only the `project_id` error is reported; label and column values aren't checked.
  - IDs are stored as numbers, and priorities and comments as strings. Comments are trimmed and must be 1–1000 characters.
  - At run time, each rule sees the task as the earlier rules left it.
  - set_assignee only applies to someone who can be assigned, or to `null`. add_label and move_to_column do nothing when the label is already on the task or the task is already in the column, and skip records that are gone.
  - move_to_column ignores the WIP limit, and moving into a done column completes the task.
  - post_comment posts as the triggering user, through the normal comment action.
- **Webhooks:**
  - Task payloads carry every column plus `key`. Comments and attachments carry every column. member.joined carries the membership plus `user {id, name, email}`.
  - The body is signed exactly as sent.
  - Retries wait 10 s, then 60 s. Each attempt records a delivery, with `status_code: null` when the receiver couldn't be reached.
  - Webhooks that were disabled by the time the job runs are skipped without a record, and deleted ones drop the job.
  - The page lists webhooks by id, each with its 5 latest deliveries by attempted_at desc, then id desc.
- **Dashboard:** Only tasks in projects the user can see are listed. Tasks are sorted by due_on with `null` last, then by id. Only `assigned` is limited (to 20). Organizations are sorted by name, ignoring case.
- **Due reminders and digest:**
  - "Tomorrow" is in the assignee's timezone. Archived projects are skipped, and due_soon rules run as the assignee.
  - The digest covers last Monday–Sunday in UTC, with projects sorted by minutes desc, then name.

### Known differences from the PHP app

- **Time report dates:** The Rust query extractor is lenient. A malformed `from` or `to` falls back to its default instead of giving a validation error, as in PHP. The range checks (`to` before `from`, more than 366 days) give the same `to` error.
- **Duplicate webhook events:** These give an `events` error (the `distinct` rule) rather than PHP's `events.N`. Unknown event names give `events.N` in both apps.

## フェーズ4

- **Migrations:** Existing migrations are unchanged. `2026_12_02_000007`–`000011` add milestones, `tasks.milestone_id` (`null_on_delete`), task_dependencies (both sides `cascade_on_delete`, unique pair), api_tokens (`token_hash` unique), and task_templates. Milestones and templates are unique per (project_id, name).
- **API authentication:** There's no Sanctum equivalent, so `http/middleware/api_tokens.rs` has three middleware. `authenticate_token` finds the bearer token by its SHA-256, puts it in the request extensions, and hands over to `Authenticate::via::<ApiTokens>()`. That request guard loads the token's owner, so `Authenticated<User>` and policies work as on the web. After the response, it stamps `last_used_at` on any 2xx. `throttle_token` allows 60 requests a minute keyed by `api-token:{id}`. `require_ability(Ability::Read | Write)` answers 403. They run in PHP's order: 401 (not counted), then 429, then 403 for the ability, then route model binding (404), then the policy (403/404), then the input (422). The API routes live in `routes/api.rs` under `/api/v1`, with no session, so a web login doesn't reach them. Unknown `/api/...` URLs get a JSON 404 through the API fallback.
- **Order of checks on the new forms:** As in PHP's form requests, the milestone, template, dependency, import, and API (PATCH task, comments, time entries) forms check the policy before their input. They do this through `ValidatesRequest::authorize`, using `http::forms::submitter_and_project`, which finds the project from `{project}`, `{milestone}`, `{task_template}`, or `{task}`. This differs from the phase 1–3 child-bound routes, which still validate first. Project creation and invitations still authorize first, now in their own `authorize` so they can add the plan rules.
- **Errors reported together, as in PHP:** Request-dependent checks run as validation rules (`ValidatesRequest::rules` and the custom rules in `http/rules.rs`). This covers a milestone's unique name and its due ≥ start date, a template's unique name and `label_ids` (`ProjectLabels`), a task's `milestone_id` (exists in the project; also on the web create/update and API PATCH), the `plan` errors on project creation (`RoomForProject`) and invitations (`RoomForMember`), the invitation's already-member `email` check (`NotAMember`), and duplicate token abilities (`DistinctItem`, which flags every copy as `abilities.N`, as Laravel's `distinct` does). The framework only calls `rules` once the body has decoded into the struct. So when a required text field is missing or `null`, only the decode errors come back, and the extra rules don't run. PHP would report both. A `plan` error is reported on a field the request never sends; the rule is `implicit`, so it runs anyway.
- **Dependencies:** The blocker must exist in the same project (the `exists` rule, "The selected blocked by id is invalid."). The self, duplicate, and cycle checks follow in the handler, and only the first failure is reported, as with PHP's `bail`. The blocked message is shared by the completion endpoint (`task`), `/move` (`column_id`, checked before WIP), and automation (which skips the move).
- **Personal access tokens:** `tb_` + `laravel::str::random(40)`, stored as lowercase hex SHA-256. Expiry is the creation time + 24 h × days. The plaintext is flashed in the session as `token` and shared as `props.flash.token`.
- **CSV import:**
  - Rust has its own RFC 4180 reader in `support/import.rs` rather than the `csv` crate. That crate skips blank lines, and PHP's `fgetcsv` numbers them as records; the contract's line numbers depend on that.
  - Files are read as UTF-8 and split on commas only, as PHP's `fgetcsv` does. A leading UTF-8 BOM is dropped.
  - Each row runs in its own transaction through `actions::tasks::add`, the same path as the task form. A row refused there (WIP limit, assignee) rolls back the labels created for it, and the `InvalidInput` message becomes the row's error.
  - Like PHP's, the job has no timeout of its own and no failure hook: a job that fails leaves the upload in place and sends no mail.
- **Search:** `q` is `Sometimes<Option<String>>`, so `?q=` gives `""` (as PHP's `$request->has('q')` does) and a missing `q` gives `null`. LIKE matching uses the same `contains` as the task list (literal `%`/`_`, case-insensitive).
- **Plan limits:** `support::plans::allows` is the pure check. Seats are memberships plus pending, unexpired invitations, leaving out invitations to the address being invited or accepted (compared case-insensitively). Restoring a project checks the limit only when the project is archived.
- **Templates:** `label_ids` are stored de-duplicated in the order sent. Creating a task from a template runs `actions::templates::create_task`: in one transaction, it takes the labels that still exist, adds the task through `actions::tasks::add` (first column, WIP enforced, a `column_id` error), and adds the checklist from position 0.

### Known differences from the PHP app

- The extra rules on the new forms don't run when the body fails to decode, as described above.
- Bytes in an import file that aren't valid UTF-8 are read as U+FFFD. PHP passes them through, and PostgreSQL then refuses the row.
- The API's 404 message is the framework's (`ModelNotFound` names the model and key), not Laravel's "No query results for model …". Both are `{message}`.

## フェーズ5

- **Migrations:** Existing migrations are unchanged. `2026_12_02_000012` makes `tasks.reporter_id` nullable with `null_on_delete`, as PHP's `000027` does; `000013` adds custom_fields (unique per (project_id, name), `options` nullable jsonb) and custom_field_values (unique per (task_id, custom_field_id), both sides `cascade_on_delete`); `000014` adds audit_logs (`created_at` only, `user_id` `null_on_delete`).
- **Framework built-ins:** `User` derives `MustVerifyEmail`. Links come from `EmailVerification::url` (a temporary signed route, 60 minutes, `{id}` and the SHA-1 of the email) and `Passwords::send_reset_link_with`; the app queues its own `VerifyEmailMail` and `PasswordResetMail` with them. `EmailVerification::verify` checks the link (`403` for a bad signature, an expired link, or someone else's), and `Passwords::reset` checks the token (`email` error "This password reset token is invalid."). Registration, an email change on `PUT /profile`, and `POST /email/verification-notification` send the verification mail. `current_password` is the framework rule, and changing the password goes through `Auth::update_password`.
- **Verified-only actions:** `OrganizationPolicy::create` and `InvitationPolicy::accept` allow verified users only (`User::verified_only`). Organization creation checks it on `GET /organizations/create` and before validating `POST /organizations`; invitation acceptance checks it before validating.
- **Account deletion:** The password is checked first (the `current_password` rule), then `User::is_sole_owner` (`account` error). `actions::accounts::delete` then removes each membership through `actions::memberships::remove` (private project memberships too, no audit entry), unassigns the user's tasks without events, and deletes the user, in one transaction after logging out. Reported tasks keep going with `reporter: null`.
- **Custom fields:** The forms authorize with "manage project" before validating, so archived projects answer `403` and the index stays readable. Select options are validated per item (`options.N`: required, text, at most 50 characters, distinct) by rules added in `ValidatesRequest::rules`; other kinds ignore `options` and store `null`. The value check is the pure `support::custom_fields::value`. Values are saved by `actions::tasks::set_custom_fields`, which announces only changed fields as `{custom_fields: {name: [before, after]}}`. `Tasks/Show` and the task JSON (`TaskDetail`, so the edit page and the API too) carry `custom_fields`; `Tasks/Index` carries `custom_fields` and echoes `cf[ID]` as `"cf.ID"`. Saved filters accept the six keys and `cf.{digits}` (`filters` error otherwise).
- **Audit log:** `AuditLog::record(request, subject, event, changes)` writes `{subject type}.{event}` with the request's user and IP. The subjects implement `Audited`. Every audited handler records inside the same `db::transaction` as its change, and skips updates that change nothing. `support::changes::Changes` now holds any JSON value per key: `record` keeps `[before, after]` for changed fields, and `note` adds context such as a webhook's current `url` or a rule's `name` without replacing a recorded change. Rotating a webhook secret is a separate `webhook.secret_rotated` entry after `webhook.updated`.
- **Reports:** Workload and cycle time use `OrganizationPolicy::manage` (admin or owner, as PHP's `viewReports`). `support::workload` and `support::cycle_time` are pure and unit-tested; the cycle-time period shares `time_reports::period_between` with the time report (84 days by default).

### Known differences from the PHP app

- **Password reset tokens** live in the framework's cache store, keyed by user, as an HMAC of the token and email, not in a `password_reset_tokens` table. The plain token is 43 URL-safe Base64 characters. The framework skips sending a second link within 60 seconds (PHP set the broker's throttle to 0); the response is the same either way.
- **Sessions:** A password reset or change logs the user out of their other sessions, as the framework always does.
- **Mail** for verification and resets is queued, like the app's other notification mail; PHP sends it straight away.
- **Email letter case:** `PUT /profile` lowercases the email, as registration does, so login keeps working. A change in letter case alone is therefore no change and keeps the address verified.
- **Timezones:** The list is Jiff's bundled tz database, sorted, which includes the backward-compatible aliases (such as `US/Eastern`) that PHP's `DateTimeZone::listIdentifiers()` leaves out. Validation uses the framework's `timezone` rule against the same database.
- **Decode errors come alone:** As in phase 4, when a body fails to decode (such as an unknown `kind` or a `null` `required`), the rules added in `ValidatesRequest::rules` (unique name, options) don't run. `values: []` is a `values` error rather than an empty update.
- **Cycle-time filters:** As with the time report, a malformed `from`, `to`, or `project_id` falls back to its default instead of erroring, and only the first of a period error and a `project_id` error is reported.
- **Numbers sent as JSON floats** are stored in Rust's shortest form, which writes very large or small values in full (`1e20` as `100000000000000000000`) where PHP uses exponents.
