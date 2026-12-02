use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::events::__models__::__Model__Created;
use crate::jobs::__models__::Sync__Model__;
use crate::models::{__Model__, __Model__Policy, User};

#[laravel::input(fills = __Model__)]
#[validate(authenticated)]
pub struct __Model__Form {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

pub async fn index() -> laravel::Result<Page> {
    let __models__ = __Model__::query().latest(__Model__::created_at).get().await?;

    Ok(inertia::render("__Models__/Index", props! { __models__ }))
}

pub async fn create() -> Page {
    inertia::render("__Models__/Create", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<__Model__Form>,
) -> laravel::Result<Redirect> {
    let __model__ = create!(__Model__ { user: &user, ..input }).await?;

    __Model__Created {
        __model___id: __model__.id,
        email: user.email.clone(),
    }
    .dispatch()
    .await?;
    Sync__Model__ {
        __model__: __model__.clone(),
    }
    .dispatch()
    .await?;

    Ok(redirect!(show, &__model__))
}

pub async fn show(__model__: __Model__) -> Page {
    inertia::render("__Models__/Show", props! { __model__ })
}

pub async fn edit(__model__: __Model__) -> Page {
    inertia::render("__Models__/Edit", props! { __model__ })
}

pub async fn update(
    mut __model__: __Model__,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<__Model__Form>,
) -> laravel::Result<Redirect> {
    user.authorize(__Model__Policy::update, &__model__).await?;

    update!(__model__ { ..input }).await?;

    Ok(redirect!(show, &__model__))
}

pub async fn destroy(
    __model__: __Model__,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    user.authorize(__Model__Policy::delete, &__model__).await?;

    __model__.delete().await?;

    Ok(redirect!(index))
}
