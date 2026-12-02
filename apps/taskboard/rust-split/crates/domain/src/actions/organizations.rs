use laravel::db;
use laravel::model::create;
use taskboard_core::models::{Membership, Organization, Plan, Role, User};
use taskboard_core::support::slug;

/// Creates an organization with `owner` as its first owner.
pub async fn create(owner: &User, name: &str, plan: Plan) -> laravel::Result<Organization> {
    db::transaction(async |_| {
        let slug = unique_slug(name).await?;
        let organization = create!(Organization { name, slug, plan }).await?;

        create!(Membership {
            organization: &organization,
            user: owner,
            role: Role::Owner,
        })
        .await?;

        Ok(organization)
    })
    .await
}

async fn unique_slug(name: &str) -> laravel::Result<String> {
    let base = slug::slugify(name, "org");

    let taken = Organization::query()
        .filter(Organization::slug.eq(&base) | Organization::slug.starts_with(format!("{base}-")))
        .pluck(Organization::slug)
        .await?;

    Ok(slug::unique(&base, &taken))
}
