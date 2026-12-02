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
