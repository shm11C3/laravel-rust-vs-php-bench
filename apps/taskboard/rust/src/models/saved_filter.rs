use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::{Project, User};

#[model]
pub struct SavedFilter {
    pub id: i64,
    pub user_id: i64,
    pub project_id: i64,
    pub name: String,
    pub filters: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub project: BelongsTo<Project>,
}

/// Saved filters are private: someone else's answer `404`.
pub struct SavedFilterPolicy;

#[policy]
impl SavedFilterPolicy {
    pub fn delete(user: &User, filter: &SavedFilter) -> Access {
        if filter.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(SavedFilter)]
pub struct SavedFilterFactory;

impl SavedFilterFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SavedFilter> {
        create!(SavedFilter {
            user: User::factory(),
            project: Project::factory(),
            name: fake.unique().word(),
            filters: json!({ "status": "open" }),
        })
    }
}
