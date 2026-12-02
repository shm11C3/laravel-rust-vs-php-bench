use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Organization, Project, Task, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    TaskCreated,
    TaskUpdated,
    TaskMoved,
    TaskAssigned,
    TaskCompleted,
    TaskReopened,
    CommentPosted,
    AttachmentUploaded,
    MemberJoined,
}

#[model]
pub struct Activity {
    pub id: i64,
    pub organization_id: i64,
    pub project_id: Option<i64>,
    pub task_id: Option<i64>,
    pub user_id: i64,
    pub kind: ActivityKind,
    #[default]
    pub properties: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
    #[belongs_to]
    pub task: BelongsTo<Option<Task>>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Activity)]
pub struct ActivityFactory;

impl ActivityFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Activity> {
        create!(Activity {
            organization: Organization::factory(),
            user: User::factory(),
            kind: ActivityKind::MemberJoined,
        })
    }
}
