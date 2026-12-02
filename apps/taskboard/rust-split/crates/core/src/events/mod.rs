use laravel::event::Event;

use crate::support::changes::Changes;

/// A user joined an organization by accepting an invitation.
#[derive(Clone, Debug, Event)]
pub struct MemberJoined {
    pub organization_id: i64,
    pub user_id: i64,
    pub membership_id: i64,
}

/// A task was created, by hand, as a subtask, or as the next occurrence of a recurring task.
#[derive(Clone, Debug, Event)]
pub struct TaskCreated {
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
}

/// A task's details or labels changed. `changes` holds each changed field's old and new value.
#[derive(Clone, Debug, Event)]
pub struct TaskUpdated {
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
    pub changes: Changes,
}

/// A task moved to another column.
#[derive(Clone, Debug, Event)]
pub struct TaskMoved {
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
    pub from_column_id: i64,
    pub to_column_id: i64,
}

/// A task's assignee changed. `None` means unassigned.
#[derive(Clone, Debug, Event)]
pub struct TaskAssigned {
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
    pub from: Option<i64>,
    pub to: Option<i64>,
}

#[derive(Clone, Debug, Event)]
pub struct TaskCompleted {
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
}

#[derive(Clone, Debug, Event)]
pub struct TaskReopened {
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
}

/// A comment was posted. `mentioned_user_ids` are the members it mentions, without its author.
#[derive(Clone, Debug, Event)]
pub struct CommentPosted {
    pub comment_id: i64,
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
    pub mentioned_user_ids: Vec<i64>,
}

/// A comment was edited. `mentioned_user_ids` are only the members the edit newly mentions.
#[derive(Clone, Debug, Event)]
pub struct CommentEdited {
    pub comment_id: i64,
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
    pub mentioned_user_ids: Vec<i64>,
}

#[derive(Clone, Debug, Event)]
pub struct AttachmentUploaded {
    pub attachment_id: i64,
    pub task_id: i64,
    pub project_id: i64,
    pub user_id: i64,
}
