use app::models::{__Model__, User};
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

    app.post("/__models__")
        .acting_as(&user)
        .form([("title", "Hello"), ("body", "First __model__.")])
        .await
        .assert_redirect();

    app.assert_database_has("__models__", json!({ "user_id": user.id, "title": "Hello" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_title_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/__models__")
        .acting_as(&user)
        .form([("title", ""), ("body", "First __model__.")])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_count("__models__", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_update_a___model__(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let __model__ = __Model__::factory().for_(__Model__::user, &user).create().await?;

    app.put(&format!("/__models__/{}", __model__.id))
        .acting_as(&user)
        .form([("title", "Updated"), ("body", "New body.")])
        .await
        .assert_redirect();

    app.assert_database_has("__models__", json!({ "id": __model__.id, "title": "Updated" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn __models___can_be_deleted(app: Application) -> laravel::Result<()> {
    let __model__ = __Model__::factory().create().await?;

    app.delete(&format!("/__models__/{}", __model__.id)).await.assert_redirect();

    app.assert_model_missing(&__model__).await;

    Ok(())
}
