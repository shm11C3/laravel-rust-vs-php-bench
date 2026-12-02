use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use taskboard_core::models::{Ability, ApiToken, Role, User};
use taskboard_core::support::tokens;

use crate::support::{BearerToken, organization_with, project_in, token_for};

#[laravel::test]
async fn requests_without_a_token_are_unauthenticated(app: Application) -> laravel::Result<()> {
    app.get("/api/v1/projects")
        .await
        .assert_status(401)
        .assert_exact_json(json!({ "message": "Unauthenticated." }));
    app.get("/api/v1/projects")
        .header("authorization", "Basic dXNlcjpwYXNz")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn unknown_and_expired_tokens_are_unauthenticated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let plain_text = tokens::generate();
    create!(ApiToken::factory().expired().plain_text(&plain_text) { user: &user }).await?;

    app.get("/api/v1/projects")
        .bearer("tb_not-a-real-token")
        .await
        .assert_status(401);
    app.get("/api/v1/projects")
        .bearer(&plain_text)
        .await
        .assert_status(401)
        .assert_json_path("message", "Unauthenticated.");

    Ok(())
}

#[laravel::test]
async fn tokens_need_the_ability_their_route_asks_for(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let reader = token_for(&member, &[Ability::Read]).await?;
    let writer = token_for(&member, &[Ability::Write]).await?;

    app.get("/api/v1/projects").bearer(&reader).await.assert_ok();
    app.get("/api/v1/projects")
        .bearer(&writer)
        .await
        .assert_status(403)
        .assert_json_path("message", "This token does not have the read ability.");
    app.post(format!("/api/v1/projects/{}/tasks", project.id))
        .bearer(&reader)
        .json(json!({ "title": "Nope" }))
        .await
        .assert_status(403)
        .assert_json_path("message", "This token does not have the write ability.");

    Ok(())
}

#[laravel::test]
async fn abilities_are_checked_before_records_are_looked_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let reader = token_for(&user, &[Ability::Read]).await?;

    app.delete("/api/v1/tasks/999999")
        .bearer(&reader)
        .await
        .assert_status(403);
    app.get("/api/v1/tasks/999999")
        .bearer(&reader)
        .await
        .assert_status(404)
        .assert_json_structure(json!(["message"]));

    Ok(())
}

#[laravel::test]
async fn successful_requests_stamp_the_tokens_last_use(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let plain_text = token_for(&user, &[Ability::Read]).await?;
    let token = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .or_abort(404)?;

    app.travel_to("2026-12-02T09:00:00Z".parse::<Timestamp>()?);

    app.get("/api/v1/tasks/999999")
        .bearer(&plain_text)
        .await
        .assert_status(404);

    assert_eq!(ApiToken::find_or_fail(token.id).await?.last_used_at, None);

    app.get("/api/v1/projects").bearer(&plain_text).await.assert_ok();

    assert_eq!(
        ApiToken::find_or_fail(token.id).await?.last_used_at,
        Some("2026-12-02T09:00:00Z".parse()?)
    );

    Ok(())
}

#[laravel::test]
async fn each_token_may_make_sixty_requests_a_minute(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let busy = token_for(&user, &[Ability::Read]).await?;
    let quiet = token_for(&user, &[Ability::Read]).await?;

    for _ in 0..60 {
        app.get("/api/v1/projects").bearer(&busy).await.assert_ok();
    }

    app.get("/api/v1/projects")
        .bearer(&busy)
        .await
        .assert_status(429)
        .assert_header_present("retry-after")
        .assert_json_structure(json!(["message"]));
    app.get("/api/v1/projects").bearer(&quiet).await.assert_ok();

    app.travel(2.minutes());

    app.get("/api/v1/projects").bearer(&busy).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn refused_abilities_still_count_against_the_limit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let writer = token_for(&user, &[Ability::Write]).await?;

    for _ in 0..60 {
        app.get("/api/v1/projects").bearer(&writer).await.assert_status(403);
    }

    app.get("/api/v1/projects").bearer(&writer).await.assert_status(429);

    Ok(())
}

#[laravel::test]
async fn unknown_api_routes_answer_with_json(app: Application) -> laravel::Result<()> {
    app.get("/api/v1/nothing-here")
        .await
        .assert_not_found()
        .assert_json_structure(json!(["message"]));

    Ok(())
}
