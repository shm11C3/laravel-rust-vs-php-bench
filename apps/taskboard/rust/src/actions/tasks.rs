use std::collections::BTreeSet;

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::events::{TaskAssigned, TaskCompleted, TaskCreated, TaskMoved, TaskReopened, TaskUpdated};
use crate::models::{Attachment, Column, Label, Priority, Project, Recurrence, Task, User, Watcher};
use crate::support::changes::Changes;
use crate::support::{positions, recurrence};

/// What a new task starts with, apart from where it goes and who reported it.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    pub title: String,
    pub description: Option<String>,
    pub priority: Priority,
    pub assignee_id: Option<i64>,
    pub due_on: Option<Date>,
    pub estimate_minutes: Option<i32>,
    pub recurrence: Recurrence,
    pub label_ids: Vec<i64>,
    pub parent_id: Option<i64>,
}

/// Numbers a new task, puts it at the end of `column`, and makes its reporter a watcher. A task
/// created straight into a done column starts out completed.
pub async fn create(project: &Project, column: &Column, reporter: &User, draft: Draft) -> laravel::Result<Task> {
    db::transaction(async move |_| {
        let number = take_number(project).await?;
        let position = i32::try_from(ordered_ids(column.id).await?.len())?;
        let completed_at = column.is_done.then(|| laravel::now().timestamp());

        let task = create!(Task {
            project,
            column,
            number,
            title: draft.title,
            description: draft.description,
            priority: draft.priority,
            assignee_id: draft.assignee_id,
            reporter,
            parent_id: draft.parent_id,
            due_on: draft.due_on,
            estimate_minutes: draft.estimate_minutes,
            position,
            completed_at,
            recurrence: draft.recurrence,
        })
        .await?;

        if !draft.label_ids.is_empty() {
            task.labels().attach(&draft.label_ids).await?;
        }

        Watcher::watch(task.id, reporter.id).await?;

        TaskCreated {
            task_id: task.id,
            project_id: task.project_id,
            user_id: reporter.id,
        }
        .dispatch()
        .await?;

        if let Some(assignee_id) = task.assignee_id
            && assignee_id != reporter.id
        {
            TaskAssigned {
                task_id: task.id,
                project_id: task.project_id,
                user_id: reporter.id,
                from: None,
                to: Some(assignee_id),
            }
            .dispatch()
            .await?;
        }

        Ok(task)
    })
    .await
}

/// Announces the fields an edit changed, comparing the task before and after it.
pub async fn updated(before: &Task, after: &Task, editor: &User) -> laravel::Result<()> {
    let mut changes = Changes::default();

    changes.record("title", &before.title, &after.title)?;
    changes.record("description", &before.description, &after.description)?;
    changes.record("priority", &before.priority, &after.priority)?;
    changes.record("due_on", &before.due_on, &after.due_on)?;
    changes.record("estimate_minutes", &before.estimate_minutes, &after.estimate_minutes)?;
    changes.record("recurrence", &before.recurrence, &after.recurrence)?;

    announce_changes(after, editor, changes).await
}

/// Replaces the task's labels with `label_ids`, announcing the change when the set differs.
pub async fn relabel(task: &Task, label_ids: &[i64], editor: &User) -> laravel::Result<()> {
    let mut before = task.labels().pluck(Label::id).await?;
    let after: Vec<i64> = label_ids.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();

    before.sort_unstable();

    if before == after {
        return Ok(());
    }

    task.labels().sync(&after).await?;

    let mut changes = Changes::default();

    changes.record("labels", &before, &after)?;

    announce_changes(task, editor, changes).await
}

pub async fn assign(mut task: Task, assignee_id: Option<i64>, actor: &User) -> laravel::Result<Task> {
    let from = task.assignee_id;

    if from == assignee_id {
        return Ok(task);
    }

    update!(task { assignee_id }).await?;

    TaskAssigned {
        task_id: task.id,
        project_id: task.project_id,
        user_id: actor.id,
        from,
        to: assignee_id,
    }
    .dispatch()
    .await?;

    Ok(task)
}

/// Moves the task to `position` in `column`, or to its end, and renumbers the columns it left
/// and joined. Entering a done column completes the task; leaving one for an open column reopens it.
pub async fn move_to(mut task: Task, column: &Column, position: Option<usize>, actor: &User) -> laravel::Result<Task> {
    let source = Column::find_or_fail(task.column_id).await?;

    Box::pin(db::transaction(async move |_| {
        place(&mut task, column, position).await?;

        if source.id != column.id {
            TaskMoved {
                task_id: task.id,
                project_id: task.project_id,
                user_id: actor.id,
                from_column_id: source.id,
                to_column_id: column.id,
            }
            .dispatch()
            .await?;
        }

        if column.is_done && task.is_open() {
            finish(&mut task, actor).await?;
        } else if source.is_done && !column.is_done && !task.is_open() {
            unfinish(&mut task, actor).await?;
        }

        Ok(task)
    }))
    .await
}

/// Completes the task, moving it to the end of the first done column when it sits elsewhere.
pub async fn complete(mut task: Task, actor: &User) -> laravel::Result<Task> {
    if !task.is_open() {
        return Ok(task);
    }

    Box::pin(db::transaction(async move |_| {
        let column = Column::find_or_fail(task.column_id).await?;

        if !column.is_done
            && let Some(done) = Column::first_of(task.project_id, true).await?
        {
            place(&mut task, &done, None).await?;
        }

        finish(&mut task, actor).await?;

        Ok(task)
    }))
    .await
}

/// Reopens the task, moving it out of a done column to the end of the first open one.
pub async fn reopen(mut task: Task, actor: &User) -> laravel::Result<Task> {
    if task.is_open() {
        return Ok(task);
    }

    Box::pin(db::transaction(async move |_| {
        let column = Column::find_or_fail(task.column_id).await?;

        if column.is_done
            && let Some(open) = Column::first_of(task.project_id, false).await?
        {
            place(&mut task, &open, None).await?;
        }

        unfinish(&mut task, actor).await?;

        Ok(task)
    }))
    .await
}

/// Deletes the task with its subtasks, closes the gaps they leave, and removes their files.
pub async fn delete(task: Task) -> laravel::Result<()> {
    let subtasks = task.subtasks().get().await?;
    let task_ids: Vec<i64> = std::iter::once(task.id)
        .chain(subtasks.iter().map(|subtask| subtask.id))
        .collect();
    let column_ids: BTreeSet<i64> = std::iter::once(task.column_id)
        .chain(subtasks.iter().map(|subtask| subtask.column_id))
        .collect();
    let paths = Attachment::query()
        .filter(Attachment::task_id.is_in(&task_ids))
        .pluck(Attachment::path)
        .await?;

    Box::pin(db::transaction(async move |_| {
        task.delete().await?;

        for column_id in column_ids {
            renumber(&ordered_ids(column_id).await?).await?;
        }

        Ok(())
    }))
    .await?;

    let disk = storage::disk("local")?;

    for path in paths {
        disk.delete(&path).await?;
    }

    Ok(())
}

async fn announce_changes(task: &Task, editor: &User, changes: Changes) -> laravel::Result<()> {
    if changes.is_empty() {
        return Ok(());
    }

    TaskUpdated {
        task_id: task.id,
        project_id: task.project_id,
        user_id: editor.id,
        changes,
    }
    .dispatch()
    .await
}

async fn finish(task: &mut Task, actor: &User) -> laravel::Result<()> {
    update!(task {
        completed_at: laravel::now()
    })
    .await?;

    TaskCompleted {
        task_id: task.id,
        project_id: task.project_id,
        user_id: actor.id,
    }
    .dispatch()
    .await?;

    if task.recurrence != Recurrence::None {
        create_next(task, actor).await?;
    }

    Ok(())
}

async fn unfinish(task: &mut Task, actor: &User) -> laravel::Result<()> {
    update!(task {
        completed_at: None::<Timestamp>
    })
    .await?;

    TaskReopened {
        task_id: task.id,
        project_id: task.project_id,
        user_id: actor.id,
    }
    .dispatch()
    .await
}

/// Creates a recurring task's next occurrence in the first open column. Without a due date, the
/// next one counts from today where the person completing it lives.
async fn create_next(task: &Task, actor: &User) -> laravel::Result<Task> {
    let project = Project::find_or_fail(task.project_id).await?;
    let column = match Column::first_of(project.id, false).await? {
        Some(column) => column,
        None => Column::find_or_fail(task.column_id).await?,
    };
    let from = task.due_on.unwrap_or_else(|| actor.today());

    let draft = Draft {
        title: task.title.clone(),
        description: task.description.clone(),
        priority: task.priority,
        assignee_id: task.assignee_id,
        due_on: recurrence::next_due_on(task.recurrence, from),
        estimate_minutes: task.estimate_minutes,
        recurrence: task.recurrence,
        label_ids: task.labels().pluck(Label::id).await?,
        parent_id: None,
    };

    create(&project, &column, actor, draft).await
}

/// Reads and advances the project's task counter under a row lock, so concurrent creates never
/// share a number.
async fn take_number(project: &Project) -> laravel::Result<i32> {
    let projects = Project::query().filter(Project::id.eq(project.id));

    let number: i32 = projects
        .clone()
        .lock_for_update()
        .value(Project::next_task_number)
        .await?
        .or_abort(404)?;

    update!(projects {
        next_task_number: number + 1
    })
    .await?;

    Ok(number)
}

async fn place(task: &mut Task, column: &Column, position: Option<usize>) -> laravel::Result<()> {
    let source_id = task.column_id;
    let ordered = positions::move_to(&ordered_ids(column.id).await?, task.id, position.unwrap_or(usize::MAX));
    let index = ordered.iter().position(|&id| id == task.id).unwrap_or_default();

    update!(task {
        column,
        position: i32::try_from(index)?,
    })
    .await?;

    if source_id != column.id {
        renumber(&positions::remove(&ordered_ids(source_id).await?, task.id)).await?;
    }

    renumber(&ordered).await
}

async fn ordered_ids(column_id: i64) -> laravel::Result<Vec<i64>> {
    Task::query()
        .filter(Task::column_id.eq(column_id))
        .order_by(Task::position)
        .order_by(Task::id)
        .pluck(Task::id)
        .await
}

async fn renumber(ids: &[i64]) -> laravel::Result<()> {
    for (position, id) in (0..).zip(ids) {
        update!(Task::query().filter(Task::id.eq(*id) & Task::position.ne(position)) { position }).await?;
    }

    Ok(())
}
