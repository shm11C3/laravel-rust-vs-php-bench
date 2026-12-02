use laravel::console::{Console, command};
use serde_json::Value;

use crate::models::Organization;
use crate::support::plans;

/// List organizations that use more than their plan allows, such as after moving to a smaller plan.
/// They keep working, but can't add projects or members until they're back within the limits.
#[command("plans:report")]
pub async fn report_plans(console: &mut Console) -> laravel::Result<()> {
    let organizations = Organization::query().order_by(Organization::name).get().await?;
    let mut rows = Vec::new();

    for organization in organizations {
        let usage = organization.usage().await?;

        if usage.is_over_limit() {
            rows.push([
                organization.name.clone(),
                plan_name(&organization),
                plans::describe(usage.projects_limit, usage.projects),
                plans::describe(usage.members_limit, usage.members),
            ]);
        }
    }

    if rows.is_empty() {
        console.success("Every organization is within its plan.");

        return Ok(());
    }

    console.table(["Organization", "Plan", "Projects", "Members"], rows);

    Ok(())
}

fn plan_name(organization: &Organization) -> String {
    match serde_json::to_value(organization.plan) {
        Ok(Value::String(name)) => name,
        _ => String::new(),
    }
}
