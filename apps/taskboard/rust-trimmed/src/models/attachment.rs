use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Task, User};

#[model]
pub struct Attachment {
    pub id: i64,
    pub task_id: i64,
    pub user_id: i64,
    pub filename: String,
    pub path: String,
    pub mime: String,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub task: BelongsTo<Task>,
    #[belongs_to(foreign_key = "user_id")]
    pub uploader: BelongsTo<User>,
}

#[factory(Attachment)]
pub struct AttachmentFactory;

impl AttachmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Attachment> {
        let filename = format!("{}.txt", fake.slug());

        create!(Attachment {
            task: Task::factory(),
            uploader: User::factory(),
            path: format!("attachments/{}-{filename}", fake.alphanumeric(16)),
            filename,
            mime: "text/plain",
            size: fake.number(1..=10_485_760_i64),
        })
    }
}
