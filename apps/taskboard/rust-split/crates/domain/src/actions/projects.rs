use laravel::model::create;
use taskboard_core::models::{Column, Project, ProjectMember, User, Visibility};

const DEFAULT_COLUMNS: [(&str, bool); 3] = [("To Do", false), ("In Progress", false), ("Done", true)];

/// Gives a new project its starting board, and lets its creator into it when it's private.
pub async fn set_up(project: &Project, creator: &User) -> laravel::Result<()> {
    for (position, (name, is_done)) in (0..).zip(DEFAULT_COLUMNS) {
        create!(Column {
            project,
            name,
            position,
            is_done,
        })
        .await?;
    }

    if project.visibility == Visibility::Private {
        create!(ProjectMember { project, user: creator }).await?;
    }

    Ok(())
}
