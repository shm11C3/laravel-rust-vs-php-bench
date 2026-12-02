use laravel::event;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use taskboard_core::events::{TaskAssigned, TaskCreated, TaskUpdated};
use taskboard_core::models::{
    Attachment, Label, Priority, Project, ProjectMember, Recurrence, Role, SavedFilter, Task, User, Watcher,
};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_with_board, task_in};

fn new_task(title: &str) -> serde_json::Value {
    json!({
        "title": title,
        "description": null,
        "column_id": null,
        "priority": "none",
        "assignee_id": null,
        "due_on": null,
        "estimate_minutes": null,
        "recurrence": "none",
        "label_ids": [],
    })
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.get(format!("/projects/{}/tasks", task.project_id))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/projects/{}/tasks/create", task.project_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/projects/{}/tasks", task.project_id))
        .inertia(new_task("Write docs"))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/tasks/{}", task.id))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/tasks/{}/edit", task.id))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/tasks/{}", task.id))
        .inertia(json!({ "title": "Renamed" }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/tasks/{}", task.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_index_lists_open_tasks_newest_first(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let first = create!(Task::factory() { project: &project, column: &columns[0], number: 1, position: 0 }).await?;
    create!(Task::factory() { project: &project, column: &columns[0], number: 2, position: 1 }).await?;
    create!(Task::factory().completed() { project: &project, column: &columns[2], number: 3, position: 0 }).await?;
    create!(SavedFilter::factory() { user: &guest, project: &project, name: "Mine" }).await?;
    SavedFilter::factory().recycle(&project).create().await?;

    app.get(format!("/projects/{}/tasks", project.id))
        .acting_as(&guest)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .equals("project.id", project.id)
        .equals("tasks.total", 2)
        .equals("tasks.per_page", 25)
        .equals("tasks.data.0.number", 2)
        .equals("tasks.data.1.key", first.key(&project))
        .equals("filters", json!({}))
        .has_count("saved_filters", 1)
        .equals("saved_filters.0.name", "Mine");

    Ok(())
}

#[laravel::test]
async fn the_index_paginates_by_twenty_five(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;

    for number in 1..=26 {
        create!(Task::factory() { project: &project, column: &columns[0], number, position: number }).await?;
    }

    app.get(format!("/projects/{}/tasks?page=2", project.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("tasks.current_page", 2)
        .equals("tasks.last_page", 2)
        .has_count("tasks.data", 1)
        .equals("tasks.data.0.number", 1);

    Ok(())
}

#[laravel::test]
async fn the_index_applies_filters(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let other = member_of(&organization, Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let label = create!(Label::factory() { project: &project }).await?;
    let today = member.today();

    let mine = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        title: "Fix the LOGIN page",
        assignee: &member,
        priority: Priority::High,
        due_on: today,
        position: 0,
    })
    .await?;
    mine.labels().attach(&label).await?;
    let theirs = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        title: "Plan the offsite",
        description: "Book a venue with 100% availability",
        assignee: &other,
        due_on: today.yesterday()?,
        position: 1,
    })
    .await?;
    let unassigned = task_in(&project, &columns[0]).await?;
    let done = create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;

    let ids = async |query: &str| -> laravel::Result<Vec<i64>> {
        let response = app
            .get(format!("/projects/{}/tasks?{query}", project.id))
            .acting_as(&member)
            .header("x-inertia", "true")
            .await;
        let page = response.assert_ok().json();
        let mut ids: Vec<i64> = page["props"]["tasks"]["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|task| task["id"].as_i64())
            .collect();

        ids.sort_unstable();

        Ok(ids)
    };

    assert_eq!(ids("assignee=me").await?, [mine.id]);
    assert_eq!(ids(&format!("assignee={}", other.id)).await?, [theirs.id]);
    assert_eq!(ids("assignee=none").await?, [unassigned.id]);
    assert_eq!(ids(&format!("label={}", label.id)).await?, [mine.id]);
    assert_eq!(ids("priority=high").await?, [mine.id]);
    assert_eq!(ids("due=overdue").await?, [theirs.id]);
    assert_eq!(ids("due=today").await?, [mine.id]);
    assert_eq!(ids("due=week").await?, [mine.id]);
    assert_eq!(ids("q=login").await?, [mine.id]);
    assert_eq!(ids("q=100%25").await?, [theirs.id]);
    assert_eq!(ids("status=done").await?, [done.id]);
    assert_eq!(ids("status=all").await?.len(), 4);
    assert_eq!(ids("priority=bogus&assignee=someone").await?.len(), 3);

    Ok(())
}

#[laravel::test]
async fn the_index_echoes_the_filters_that_took_effect(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;

    app.get(format!(
        "/projects/{}/tasks?assignee=me&label=3&priority=bogus&due=none&q=+bug+&status=all",
        project.id
    ))
    .acting_as(&member)
    .await
    .assert_inertia()
    .equals(
        "filters",
        json!({ "assignee": "me", "label": "3", "due": "none", "q": "bug", "status": "all" }),
    );

    Ok(())
}

#[laravel::test]
async fn hidden_projects_hide_their_tasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = Project::factory()
        .private()
        .for_(Project::organization, &organization)
        .create()
        .await?;
    let task = Task::factory().recycle(&project).create().await?;

    app.get(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.get(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.get(format!("/tasks/{}", task.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_create_form_lists_columns_assignees_and_labels(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    member_of(&organization, Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    create!(Label::factory() { project: &project, name: "Bug" }).await?;

    app.get(format!("/projects/{}/tasks/create", project.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Create")
        .has_count("columns", 3)
        .equals("columns.0.id", columns[0].id)
        .has_count("members", 1)
        .equals("members.0.id", member.id)
        .equals("labels.0.name", "Bug");

    Ok(())
}

#[laravel::test]
async fn guests_and_archived_projects_cannot_take_new_tasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let admin = member_of(&organization, Role::Admin).await?;
    let (project, _) = project_with_board(&organization).await?;
    let (mut archived, _) = project_with_board(&organization).await?;
    update!(archived {
        archived_at: laravel::now()
    })
    .await?;

    app.get(format!("/projects/{}/tasks/create", project.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&guest)
        .inertia(new_task("Nope"))
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/tasks", archived.id))
        .acting_as(&admin)
        .inertia(new_task("Nope"))
        .await
        .assert_forbidden();
    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&outsider().await?)
        .inertia(new_task("Nope"))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn members_can_create_tasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let assignee = member_of(&organization, Role::Member).await?;
    let (mut project, columns) = project_with_board(&organization).await?;
    update!(project { next_task_number: 7 }).await?;
    let label = create!(Label::factory() { project: &project }).await?;
    task_in(&project, &columns[1]).await?;
    let events = event::fake();

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .inertia(json!({
            "title": "Ship it",
            "description": "Soon",
            "column_id": columns[1].id,
            "priority": "high",
            "assignee_id": assignee.id,
            "due_on": "2026-12-24",
            "estimate_minutes": 90,
            "recurrence": "weekly",
            "label_ids": [label.id],
        }))
        .await
        .assert_redirect();

    let task = Task::query()
        .filter(Task::title.eq("Ship it"))
        .with(Task::labels)
        .first_or_fail()
        .await?;

    assert_eq!(task.number, 7);
    assert_eq!(task.key(&project), format!("{}-7", project.key));
    assert_eq!(task.column_id, columns[1].id);
    assert_eq!(task.position, 1);
    assert_eq!(task.reporter_id, Some(member.id));
    assert_eq!(task.assignee_id, Some(assignee.id));
    assert_eq!(task.priority, Priority::High);
    assert_eq!(task.recurrence, Recurrence::Weekly);
    assert_eq!(task.due_on, Some(date(2026, 12, 24)));
    assert_eq!(task.estimate_minutes, Some(90));
    assert_eq!(task.labels[0].id, label.id);
    assert!(task.is_open());
    assert_eq!(Project::find_or_fail(project.id).await?.next_task_number, 8);

    app.assert_database_has("watchers", json!({ "task_id": task.id, "user_id": member.id }))
        .await;
    events.assert_dispatched_where::<TaskCreated>(|event| event.task_id == task.id && event.user_id == member.id);
    events.assert_dispatched_where::<TaskAssigned>(|event| {
        event.task_id == task.id && event.from.is_none() && event.to == Some(assignee.id)
    });

    Ok(())
}

#[laravel::test]
async fn new_tasks_default_to_the_first_column(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let events = event::fake();

    let response = app
        .post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .inertia(json!({ "title": "Minimal", "assignee_id": member.id }))
        .await;

    let task = Task::query().filter(Task::title.eq("Minimal")).first_or_fail().await?;

    response.assert_redirect_to(format!("/tasks/{}", task.id));
    assert_eq!(task.column_id, columns[0].id);
    assert_eq!(task.number, 1);
    assert_eq!(task.priority, Priority::None);
    assert_eq!(task.recurrence, Recurrence::None);
    events.assert_not_dispatched::<TaskAssigned>();

    Ok(())
}

#[laravel::test]
async fn tasks_created_in_a_done_column_start_completed(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .inertia(json!({ "title": "Already done", "column_id": columns[2].id }))
        .await
        .assert_redirect();

    let task = Task::query()
        .filter(Task::title.eq("Already done"))
        .first_or_fail()
        .await?;

    assert!(task.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn task_input_is_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .from(&format!("/projects/{}/tasks/create", project.id))
        .inertia(json!({
            "title": "x".repeat(201),
            "priority": "critical",
            "due_on": "2026-02-30",
            "estimate_minutes": 0,
            "recurrence": "yearly",
        }))
        .await
        .assert_redirect_back_with_errors(&["title", "priority", "due_on", "estimate_minutes", "recurrence"]);

    Ok(())
}

#[laravel::test]
async fn references_must_belong_to_the_project(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let guest = member_of(&organization, Role::Guest).await?;
    let (project, _) = project_with_board(&organization).await?;
    let (other, other_columns) = project_with_board(&organization).await?;
    let foreign_label = create!(Label::factory() { project: &other }).await?;
    let stranger = outsider().await?;
    let from = format!("/projects/{}/tasks/create", project.id);

    let attempts = [
        ("column_id", json!({ "title": "x", "column_id": other_columns[0].id })),
        ("label_ids", json!({ "title": "x", "label_ids": [foreign_label.id] })),
        ("assignee_id", json!({ "title": "x", "assignee_id": guest.id })),
        ("assignee_id", json!({ "title": "x", "assignee_id": stranger.id })),
    ];

    for (field, body) in attempts {
        app.post(format!("/projects/{}/tasks", project.id))
            .acting_as(&member)
            .from(&from)
            .inertia(body)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    assert_eq!(Task::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn private_projects_only_take_assignees_who_can_see_them(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let outside_member = member_of(&organization, Role::Member).await?;
    let joined = member_of(&organization, Role::Member).await?;
    let (mut project, _) = project_with_board(&organization).await?;
    update!(project {
        visibility: taskboard_core::models::Visibility::Private
    })
    .await?;
    create!(ProjectMember {
        project: &project,
        user: &joined
    })
    .await?;
    let from = format!("/projects/{}/tasks/create", project.id);

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&admin)
        .from(&from)
        .inertia(json!({ "title": "x", "assignee_id": outside_member.id }))
        .await
        .assert_redirect_back_with_errors(&["assignee_id"]);
    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&admin)
        .inertia(json!({ "title": "x", "assignee_id": joined.id }))
        .await
        .assert_redirect()
        .assert_valid(&["assignee_id"]);

    Ok(())
}

#[laravel::test]
async fn full_columns_refuse_new_tasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, mut columns) = project_with_board(&organization).await?;
    update!(columns[0] { wip_limit: 1 }).await?;
    task_in(&project, &columns[0]).await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .from(&format!("/projects/{}/tasks/create", project.id))
        .inertia(json!({ "title": "One too many" }))
        .await
        .assert_redirect_back_with_errors(&["column_id"]);

    Ok(())
}

#[laravel::test]
async fn completed_tasks_dont_count_toward_the_wip_limit(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, mut columns) = project_with_board(&organization).await?;
    update!(columns[0] { wip_limit: 1 }).await?;
    create!(Task::factory().completed() { project: &project, column: &columns[0], position: 0 }).await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .inertia(json!({ "title": "Fits" }))
        .await
        .assert_redirect()
        .assert_valid(&["column_id"]);

    Ok(())
}

#[laravel::test]
async fn the_task_page_shows_everything_about_the_task(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let parent = task_in(&project, &columns[0]).await?;
    let task = create!(Task::factory() {
        project: &project,
        column: &columns[1],
        parent: &parent,
        reporter: &member,
        description: "Details",
        estimate_minutes: 120,
        recurrence: Recurrence::Monthly,
        position: 0,
    })
    .await?;
    Watcher::watch(task.id, member.id).await?;
    create!(taskboard_core::models::TimeEntry::factory() { task: &task, user: &member, minutes: 30 }).await?;
    create!(taskboard_core::models::TimeEntry::factory() { task: &task, minutes: 45 }).await?;
    create!(taskboard_core::models::ChecklistItem::factory() { task: &task, body: "Second", position: 1 }).await?;
    create!(taskboard_core::models::ChecklistItem::factory() { task: &task, body: "First", position: 0 }).await?;
    create!(taskboard_core::models::Comment::factory() { task: &task, author: &member, body: "Mine" }).await?;
    create!(Attachment::factory() { task: &task, uploader: &member }).await?;

    app.get(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Show")
        .equals("task.id", task.id)
        .equals("task.key", task.key(&project))
        .equals("task.description", "Details")
        .equals("task.estimate_minutes", 120)
        .equals("task.recurrence", "monthly")
        .equals("task.reporter", json!({ "id": member.id, "name": member.name }))
        .equals(
            "task.parent",
            json!({ "id": parent.id, "key": parent.key(&project), "title": parent.title }),
        )
        .equals("task.column", json!({ "id": columns[1].id, "name": "In Progress" }))
        .equals("project.id", project.id)
        .has_count("subtasks", 0)
        .equals("checklist_items.0.body", "First")
        .equals("comments.0.body", "Mine")
        .equals("comments.0.can_edit", true)
        .equals("attachments.0.can_delete", true)
        .equals("time_total_minutes", 75)
        .equals("watchers", json!([{ "id": member.id, "name": member.name }]))
        .equals("is_watching", true)
        .has_count("columns", 3)
        .has_count("activities", 0)
        .equals("can", json!({ "update": true, "comment": true }));

    Ok(())
}

#[laravel::test]
async fn guests_can_comment_but_not_change_tasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    create!(taskboard_core::models::Comment::factory() { task: &task, body: "Someone else's" }).await?;

    app.get(format!("/tasks/{}", task.id))
        .acting_as(&guest)
        .await
        .assert_inertia()
        .equals("comments.0.can_edit", false)
        .equals("is_watching", false)
        .equals("can", json!({ "update": false, "comment": true }));
    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.put(format!("/tasks/{}", task.id))
        .acting_as(&guest)
        .inertia(json!({ "title": "Renamed" }))
        .await
        .assert_forbidden();
    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_edit_form_shows_the_task(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Edit")
        .equals("task.id", task.id)
        .equals("task.column.id", columns[0].id)
        .equals("project.id", project.id)
        .has("members")
        .has("labels");

    Ok(())
}

#[laravel::test]
async fn members_can_update_tasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        title: "Old",
        assignee: &member,
        position: 0,
    })
    .await?;
    let events = event::fake();

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .inertia(json!({
            "title": "New",
            "description": null,
            "priority": "urgent",
            "due_on": "2027-01-15",
            "estimate_minutes": null,
            "recurrence": "none",
        }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let updated = Task::find_or_fail(task.id).await?;

    assert_eq!(updated.title, "New");
    assert_eq!(updated.priority, Priority::Urgent);
    assert_eq!(updated.due_on, Some(date(2027, 1, 15)));
    assert_eq!(updated.column_id, columns[0].id);
    assert_eq!(updated.assignee_id, Some(member.id));
    events.assert_dispatched_where::<TaskUpdated>(|event| {
        serde_json::to_value(&event.changes).ok()
            == Some(json!({
                "title": ["Old", "New"],
                "priority": ["none", "urgent"],
                "due_on": [null, "2027-01-15"],
            }))
    });

    Ok(())
}

#[laravel::test]
async fn saving_without_changes_announces_nothing(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let events = event::fake();

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .inertia(json!({ "title": task.title, "description": null, "priority": "none", "recurrence": "none" }))
        .await
        .assert_redirect();

    events.assert_not_dispatched::<TaskUpdated>();

    Ok(())
}

#[laravel::test]
async fn task_updates_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .from(&format!("/tasks/{}/edit", task.id))
        .inertia(json!({ "title": "", "estimate_minutes": 100_001 }))
        .await
        .assert_redirect_back_with_errors(&["title", "estimate_minutes"]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_task_removes_its_subtasks_and_closes_the_gaps(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let disk = storage::fake("local")?;
    let first = task_in(&project, &columns[0]).await?;
    let task = task_in(&project, &columns[0]).await?;
    let last = task_in(&project, &columns[0]).await?;
    let subtask =
        create!(Task::factory() { project: &project, column: &columns[1], parent: &task, position: 0 }).await?;
    let sibling = task_in(&project, &columns[1]).await?;
    storage::disk("local")?.put("attachments/report.txt", "hello").await?;
    create!(Attachment::factory() { task: &subtask, path: "attachments/report.txt" }).await?;

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));

    app.assert_model_missing(&task).await;
    app.assert_model_missing(&subtask).await;
    assert_eq!(Task::find_or_fail(first.id).await?.position, 0);
    assert_eq!(Task::find_or_fail(last.id).await?.position, 1);
    assert_eq!(Task::find_or_fail(sibling.id).await?.position, 0);
    disk.assert_missing("attachments/report.txt").await;

    Ok(())
}

#[laravel::test]
async fn tasks_of_other_organizations_cannot_be_changed(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let stranger: User = outsider().await?;

    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.put(format!("/tasks/{}", task.id))
        .acting_as(&stranger)
        .inertia(json!({ "title": "Mine now" }))
        .await
        .assert_not_found();
    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}
