use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct __Model__ {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: String,
    pub total: Option<Decimal>,
    pub external_ref: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct __Model__Policy;

#[policy]
impl __Model__Policy {
    pub fn update(user: &User, __model__: &__Model__) -> bool {
        user.id == __model__.user_id
    }

    pub fn delete(user: &User, __model__: &__Model__) -> bool {
        user.id == __model__.user_id
    }
}

#[factory(__Model__)]
pub struct __Model__Factory;

impl __Model__Factory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<__Model__> {
        create!(__Model__ {
            user: User::factory(),
            title: fake.sentence(),
            body: fake.paragraph(),
        })
    }
}
