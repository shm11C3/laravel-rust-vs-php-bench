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
