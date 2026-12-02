use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Project, User};

#[model]
pub struct ProjectMember {
    pub id: i64,
    pub project_id: i64,
    pub user_id: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(ProjectMember)]
pub struct ProjectMemberFactory;

impl ProjectMemberFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<ProjectMember> {
        create!(ProjectMember {
            project: Project::factory(),
            user: User::factory(),
        })
    }
}
