use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use taskboard_core::models::{Ability, ApiToken, User};
use taskboard_core::support::tokens;

use crate::support::InertiaVisit;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let token = ApiToken::factory().create().await?;

    app.get("/settings/tokens").await.assert_redirect_to("/login");
    app.post("/settings/tokens")
        .inertia(json!({ "name": "CI", "abilities": ["read"] }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/settings/tokens/{}", token.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_index_lists_the_users_tokens_newest_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let older = create!(ApiToken::factory() { user: &user, name: "Old" }).await?;
    let expired =
        create!(ApiToken::factory().expired().abilities(&[Ability::Read]) { user: &user, name: "Expired" }).await?;
    ApiToken::factory().create().await?;

    app.get("/settings/tokens")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tokens/Index")
        .has_count("tokens", 2)
        .equals("tokens.0.id", expired.id)
        .equals("tokens.0.name", "Expired")
        .equals("tokens.0.abilities", json!(["read"]))
        .equals("tokens.1.id", older.id)
        .equals("tokens.1.last_used_at", json!(null))
        .missing("tokens.0.token_hash")
        .missing("tokens.0.user_id");

    Ok(())
}

#[laravel::test]
async fn creating_a_token_flashes_its_plain_text_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.travel_to("2026-12-02T09:00:00Z".parse::<Timestamp>()?);

    let response = app
        .post("/settings/tokens")
        .acting_as(&user)
        .inertia(json!({ "name": "CI", "abilities": ["write", "read"], "expires_in_days": 30 }))
        .await;

    response.assert_redirect_to("/settings/tokens");

    let plain_text = response
        .session("token")
        .and_then(|token| token.as_str())
        .expect("the token is flashed")
        .to_owned();
    let token = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .or_abort(404)?;

    assert!(plain_text.starts_with("tb_"));
    assert_eq!(plain_text.len(), 43);
    assert_eq!(token.token_hash, tokens::hash(&plain_text));
    assert_eq!(token.name, "CI");
    assert_eq!(token.abilities, Json(vec![Ability::Write, Ability::Read]));
    assert_eq!(token.expires_at, Some("2027-01-01T09:00:00Z".parse()?));

    app.get("/settings/tokens")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("flash.token", &plain_text);

    Ok(())
}

#[laravel::test]
async fn tokens_without_an_expiry_never_expire(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/tokens")
        .acting_as(&user)
        .inertia(json!({ "name": "Forever", "abilities": ["read"], "expires_in_days": null }))
        .await
        .assert_redirect();

    let token = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .or_abort(404)?;

    assert_eq!(token.expires_at, None);

    Ok(())
}

#[laravel::test]
async fn tokens_need_a_name_and_known_distinct_abilities(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let invalid = [
        (json!({ "name": "", "abilities": ["read"] }), "name"),
        (json!({ "name": "x".repeat(51), "abilities": ["read"] }), "name"),
        (json!({ "name": "CI" }), "abilities"),
        (json!({ "name": "CI", "abilities": [] }), "abilities"),
        (json!({ "name": "CI", "abilities": ["admin"] }), "abilities.0"),
        (
            json!({ "name": "CI", "abilities": ["read", "write", "read"] }),
            "abilities.2",
        ),
        (
            json!({ "name": "CI", "abilities": ["read"], "expires_in_days": 0 }),
            "expires_in_days",
        ),
        (
            json!({ "name": "CI", "abilities": ["read"], "expires_in_days": 366 }),
            "expires_in_days",
        ),
    ];

    for (body, field) in invalid {
        app.post("/settings/tokens")
            .acting_as(&user)
            .from("/settings/tokens")
            .inertia(body)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    assert_eq!(ApiToken::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn every_copy_of_a_repeated_ability_is_reported(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/tokens")
        .acting_as(&user)
        .from("/settings/tokens")
        .inertia(json!({ "name": "", "abilities": ["read", "write", "read"] }))
        .await
        .assert_redirect_back_with_errors(&["name", "abilities.0", "abilities.2"])
        .assert_valid(&["abilities.1"]);

    Ok(())
}

#[laravel::test]
async fn users_can_revoke_only_their_own_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mine = create!(ApiToken::factory() { user: &user }).await?;
    let theirs = ApiToken::factory().create().await?;

    app.delete(format!("/settings/tokens/{}", theirs.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.delete(format!("/settings/tokens/{}", mine.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/tokens");

    assert!(ApiToken::find(mine.id).await?.is_none());
    assert!(ApiToken::find(theirs.id).await?.is_some());

    Ok(())
}
