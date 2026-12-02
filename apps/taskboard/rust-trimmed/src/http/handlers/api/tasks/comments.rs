use laravel::http::Created;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::ValidatesRequest;
use serde::Serialize;

use crate::actions;
use crate::http::forms;
use crate::http::resources::Data;
use crate::models::{Project, ProjectPolicy, Task, User, UserRef};

#[laravel::input]
pub struct NewComment {
    #[validate(required, max_length(10000))]
    body: String,
}

impl ValidatesRequest for NewComment {
    /// Anyone who may comment on the web, guests included, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let (user, project) = forms::submitter_and_project(request).await?;

        user.authorize(ProjectPolicy::comment, &project).await?;

        Ok(true)
    }
}

#[derive(Serialize)]
pub struct CommentRow {
    id: i64,
    body: String,
    user: UserRef,
    created_at: Timestamp,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    task: Task,
    Valid(input): Valid<NewComment>,
) -> laravel::Result<Created<Data<CommentRow>>> {
    let project = Project::find_or_fail(task.project_id).await?;
    let comment = actions::comments::post(&task, &project, &user, input.body).await?;

    Ok(Created(Data::new(CommentRow {
        id: comment.id,
        body: comment.body,
        user: UserRef::from(&user),
        created_at: comment.created_at,
    })))
}
