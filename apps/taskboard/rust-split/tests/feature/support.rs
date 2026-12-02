use laravel::model::{create, update};
use laravel::testing::TestRequest;
use serde_json::Value;
use taskboard_core::models::{Ability, ApiToken, Column, Membership, Organization, Project, Role, Task, User};
use taskboard_core::support::tokens;

/// Sends a body the way the shared Inertia pages do: typed JSON on an Inertia visit.
pub trait InertiaVisit {
    fn inertia(self, body: Value) -> Self;
}

impl InertiaVisit for TestRequest {
    fn inertia(self, body: Value) -> Self {
        self.json(body)
            .header("accept", "text/html, application/xhtml+xml")
            .header("x-inertia", "true")
    }
}

/// Sends a request the way API clients do, with a bearer token.
pub trait BearerToken {
    fn bearer(self, token: &str) -> Self;
}

impl BearerToken for TestRequest {
    fn bearer(self, token: &str) -> Self {
        self.header("authorization", format!("Bearer {token}"))
    }
}

/// A personal access token for `user` with `abilities`, returned as its plain text.
pub async fn token_for(user: &User, abilities: &[Ability]) -> laravel::Result<String> {
    let plain_text = tokens::generate();

    create!(ApiToken::factory().plain_text(&plain_text).abilities(abilities) { user }).await?;

    Ok(plain_text)
}

pub async fn member_of(organization: &Organization, role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;

    create!(Membership {
        organization,
        user: &user,
        role,
    })
    .await?;

    Ok(user)
}

/// A member with a known name, so mentions and messages can refer to them.
pub async fn member_named(organization: &Organization, name: &str, role: Role) -> laravel::Result<User> {
    let mut user = member_of(organization, role).await?;

    update!(user { name }).await?;

    Ok(user)
}

/// An organization and a user who holds `role` in it.
pub async fn organization_with(role: Role) -> laravel::Result<(Organization, User)> {
    let organization = Organization::factory().create().await?;
    let user = member_of(&organization, role).await?;

    Ok((organization, user))
}

pub async fn project_in(organization: &Organization) -> laravel::Result<Project> {
    Project::factory()
        .for_(Project::organization, organization)
        .create()
        .await
}

/// A project with the default To Do, In Progress, and Done columns.
pub async fn project_with_board(organization: &Organization) -> laravel::Result<(Project, Vec<Column>)> {
    let project = project_in(organization).await?;
    let mut columns = Vec::new();

    for (position, (name, is_done)) in [("To Do", false), ("In Progress", false), ("Done", true)]
        .into_iter()
        .enumerate()
    {
        let column = create!(Column::factory() {
            project: &project,
            name,
            position: i32::try_from(position)?,
            is_done,
        })
        .await?;

        columns.push(column);
    }

    Ok((project, columns))
}

/// A task at the end of `column`.
pub async fn task_in(project: &Project, column: &Column) -> laravel::Result<Task> {
    let position = i32::try_from(column.tasks().count().await?)?;

    create!(Task::factory() { project, column, position }).await
}

/// A user from a different organization, who must not learn the record exists.
pub async fn outsider() -> laravel::Result<User> {
    let (_, user) = organization_with(Role::Owner).await?;

    Ok(user)
}
