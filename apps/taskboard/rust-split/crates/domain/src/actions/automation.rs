use laravel::context;
use laravel::model::update;
use taskboard_core::models::{ActionType, AutomationRule, Column, Label, Project, RuleAction, Task, Trigger, User};
use taskboard_core::support::automation::{self, TaskFacts};

use crate::actions;

/// How many rule runs enclose the current one. Events raised by a rule's actions run the matching
/// rules once more, and no further. Listeners that run after a commit run in a task of their own,
/// so the depth travels in the context, which they inherit, rather than in a task-local.
const DEPTH: &str = "automation.depth";
const MAX_DEPTH: u8 = 1;

/// Runs the task's project's enabled rules for `trigger` in ID order, acting as `actor_id`. Each
/// rule sees the task as the rules before it left it, and a matching rule's actions run in order.
pub async fn run(trigger: Trigger, task_id: i64, actor_id: i64) -> laravel::Result<()> {
    let depth: u8 = context::get_hidden(DEPTH).unwrap_or(0);

    if depth > MAX_DEPTH {
        return Ok(());
    }

    let Some(task) = Task::find(task_id).await? else {
        return Ok(());
    };

    let rules = AutomationRule::query()
        .filter(AutomationRule::project_id.eq(task.project_id) & AutomationRule::trigger.eq(trigger))
        .filter(AutomationRule::enabled.eq(true))
        .order_by(AutomationRule::id)
        .get()
        .await?;

    if rules.is_empty() {
        return Ok(());
    }

    let actor = User::find_or_fail(actor_id).await?;

    context::add_hidden(DEPTH, depth + 1);

    let result = Box::pin(apply(rules, task_id, actor)).await;

    if depth == 0 {
        context::forget_hidden(DEPTH);
    } else {
        context::add_hidden(DEPTH, depth);
    }

    result
}

async fn apply(rules: Vec<AutomationRule>, task_id: i64, actor: User) -> laravel::Result<()> {
    for rule in rules {
        let Some(task) = Task::find(task_id).await? else {
            return Ok(());
        };

        if !automation::matches(&rule.conditions, &facts(&task).await?) {
            continue;
        }

        for action in rule.actions.iter() {
            perform(action, task_id, &actor).await?;
        }
    }

    Ok(())
}

/// Carries out one action on the task as it is now. Actions whose target has gone, such as a
/// deleted label or column, or an assignee who can no longer work on the project, do nothing, and
/// so do moves that would complete a task its blockers still hold back.
async fn perform(action: &RuleAction, task_id: i64, actor: &User) -> laravel::Result<()> {
    let Some(mut task) = Task::find(task_id).await? else {
        return Ok(());
    };
    let project = Project::find_or_fail(task.project_id).await?;

    match action.kind {
        ActionType::SetAssignee => {
            let assignee_id = automation::id_of(&action.value);
            let allowed = match assignee_id {
                Some(id) => project.can_be_assigned(id).await?,
                None => action.value.is_null(),
            };

            if allowed {
                actions::tasks::assign(task, assignee_id, actor).await?;
            }
        }
        ActionType::AddLabel => {
            let Some(label_id) = automation::id_of(&action.value) else {
                return Ok(());
            };
            let mut label_ids = task.labels().pluck(Label::id).await?;

            if !label_ids.contains(&label_id) && Label::all_belong_to(project.id, &[label_id]).await? {
                label_ids.push(label_id);
                actions::tasks::relabel(&task, &label_ids, actor).await?;
            }
        }
        ActionType::SetPriority => {
            let Some(priority) = automation::priority_of(&action.value) else {
                return Ok(());
            };
            let before = task.clone();

            if before.priority != priority {
                update!(task { priority }).await?;
                actions::tasks::updated(&before, &task, actor).await?;
            }
        }
        ActionType::MoveToColumn => {
            let Some(column_id) = automation::id_of(&action.value) else {
                return Ok(());
            };
            let column = project.columns().filter(Column::id.eq(column_id)).first().await?;

            if let Some(column) = column
                && column.id != task.column_id
                && !task.is_held_back_from(&column).await?
            {
                actions::tasks::move_to(task, &column, None, actor).await?;
            }
        }
        ActionType::PostComment => {
            if let Some(body) = action.value.as_str().filter(|body| !body.trim().is_empty()) {
                actions::comments::post(&task, &project, actor, body.to_owned()).await?;
            }
        }
    }

    Ok(())
}

async fn facts(task: &Task) -> laravel::Result<TaskFacts> {
    Ok(TaskFacts {
        priority: task.priority,
        label_ids: task.labels().pluck(Label::id).await?,
        column_id: task.column_id,
        assignee_id: task.assignee_id,
    })
}
