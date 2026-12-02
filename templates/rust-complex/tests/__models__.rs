use app::jobs::__models__::Sync__Model__;
use app::models::{__Model__, User};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn __models___are_listed(app: Application) -> laravel::Result<()> {
    __Model__::factory().count(2).create().await?;

    app.get("/__models__")
        .await
        .assert_ok()
        .assert_inertia()
        .component("__Models__/Index")
        .has("__models__");

    Ok(())
}

#[laravel::test]
async fn users_can_create_a___model__(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    app.post("/__models__")
        .acting_as(&user)
        .form([("title", "Hello"), ("body", "First post.")])
        .await
        .assert_redirect();

    app.assert_database_has("__models__", json!({ "user_id": user.id, "title": "Hello" }))
        .await;
    queue.assert_pushed_where::<Sync__Model__>(|job| job.__model__.title == "Hello");

    Ok(())
}

#[laravel::test]
async fn a_title_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/__models__")
        .acting_as(&user)
        .form([("title", ""), ("body", "First post.")])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_count("__models__", 0).await;

    Ok(())
}

#[laravel::test]
async fn owners_can_update_a___model__(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let __model__ = __Model__::factory().for_(__Model__::user, &user).create().await?;

    app.put(format!("/__models__/{}", __model__.id))
        .acting_as(&user)
        .form([("title", "Updated"), ("body", "New body.")])
        .await
        .assert_redirect();

    app.assert_database_has("__models__", json!({ "id": __model__.id, "title": "Updated" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn others_cannot_delete_a___model__(app: Application) -> laravel::Result<()> {
    let stranger = User::factory().create().await?;
    let __model__ = __Model__::factory().create().await?;

    app.delete(format!("/__models__/{}", __model__.id))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    app.assert_model_exists(&__model__).await;

    Ok(())
}
