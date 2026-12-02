use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Comment, User};

#[model]
pub struct Mention {
    pub id: i64,
    pub comment_id: i64,
    pub user_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub comment: BelongsTo<Comment>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Mention)]
pub struct MentionFactory;

impl MentionFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Mention> {
        create!(Mention {
            comment: Comment::factory(),
            user: User::factory(),
        })
    }
}
