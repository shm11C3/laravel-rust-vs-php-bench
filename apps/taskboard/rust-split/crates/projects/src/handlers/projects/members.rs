use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use taskboard_core::models::{Membership, Project, ProjectMember, ProjectPolicy, User, UserRef};

#[laravel::input]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct NewProjectMember {
    #[validate(required)]
    user_id: i64,
}

#[derive(Serialize)]
struct MemberRow {
    id: i64,
    user: Member,
}

#[derive(Serialize)]
struct Member {
    id: i64,
    name: String,
    email: String,
}

pub async fn index(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let members: Vec<MemberRow> = project
        .project_members()
        .with(ProjectMember::user)
        .order_by(ProjectMember::id)
        .get()
        .await?
        .into_iter()
        .map(|member| MemberRow {
            id: member.id,
            user: Member {
                id: member.user.id,
                name: member.user.name.clone(),
                email: member.user.email.clone(),
            },
        })
        .collect();

    let joined = ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project.id))
        .select_column(ProjectMember::user_id);

    let organization_members = Membership::query()
        .filter(Membership::organization_id.eq(project.organization_id))
        .select_column(Membership::user_id);

    let candidates = UserRef::all_of(
        User::query()
            .filter(User::id.is_in(organization_members))
            .filter(User::id.is_not_in(joined)),
    )
    .await?;

    Ok(inertia::render(
        "ProjectMembers/Index",
        props! { project, members, candidates },
    ))
}

pub async fn store(project: Project, Valid(input): Valid<NewProjectMember>) -> laravel::Result<Redirect> {
    if !Membership::exists_for(project.organization_id, input.user_id).await? {
        invalid!(user_id => "Only members of the organization can join the project.");
    }

    let already_joined = project
        .project_members()
        .filter(ProjectMember::user_id.eq(input.user_id))
        .exists()
        .await?;

    if already_joined {
        invalid!(user_id => "This person is already a member of the project.");
    }

    create!(ProjectMember {
        project: &project,
        user_id: input.user_id,
    })
    .await?;

    Ok(redirect!(index, &project).with("success", "Member added."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    project_member: ProjectMember,
) -> laravel::Result<Redirect> {
    let project = Project::find_or_fail(project_member.project_id).await?;

    user.authorize(ProjectPolicy::update, &project).await?;

    project_member.delete().await?;

    Ok(redirect!(index, &project).with("success", "Member removed."))
}
