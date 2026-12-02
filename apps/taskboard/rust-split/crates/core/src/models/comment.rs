use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Mention, Task, User};

#[model]
pub struct Comment {
    pub id: i64,
    pub task_id: i64,
    pub user_id: i64,
    pub body: String,
    pub edited_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub task: BelongsTo<Task>,
    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    #[has_many]
    pub mentions: HasMany<Mention>,
}

impl Comment {
    const EXCERPT_LENGTH: usize = 100;

    /// The body's first 100 characters, with `...` when it was cut.
    pub fn excerpt(&self) -> String {
        let mut chars = self.body.chars();
        let excerpt: String = chars.by_ref().take(Self::EXCERPT_LENGTH).collect();

        if chars.next().is_some() {
            format!("{excerpt}...")
        } else {
            excerpt
        }
    }
}

#[factory(Comment)]
pub struct CommentFactory;

impl CommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Comment> {
        create!(Comment {
            task: Task::factory(),
            author: User::factory(),
            body: fake.paragraph(),
        })
    }
}
