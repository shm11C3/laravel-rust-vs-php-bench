use std::collections::HashMap;

use laravel::db::{Json, seeder};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions;
use crate::actions::tasks::Draft;
use crate::models::{
    ActionType, AutomationRule, ChecklistItem, Column, ConditionField, ConditionOperator, Invitation, Label,
    Membership, Milestone, Organization, Plan, Priority, Project, ProjectMember, Role, RuleAction, RuleCondition,
    SavedFilter, Task, TaskDependency, TaskTemplate, TimeEntry, Trigger, User, Visibility, Webhook, WebhookEvent,
};

/// The demo organization's people besides the test user, who owns it.
const PEOPLE: [(&str, &str, Role); 4] = [
    ("Ada Lovelace", "ada@example.com", Role::Admin),
    ("Grace Hopper", "grace@example.com", Role::Member),
    ("Linus Torvalds", "linus@example.com", Role::Member),
    ("Margaret Hamilton", "margaret@example.com", Role::Guest),
];

const LABELS: [(&str, &str); 4] = [
    ("bug", "#EF4444"),
    ("feature", "#3B82F6"),
    ("design", "#A855F7"),
    ("docs", "#64748B"),
];

/// One demo task: where it sits, who has it, and when it's due, counted in days from today.
struct DemoTask {
    title: &'static str,
    column: usize,
    priority: Priority,
    assignee: Option<&'static str>,
    labels: &'static [&'static str],
    milestone: Option<&'static str>,
    due_in_days: Option<i64>,
    estimate_minutes: Option<i32>,
}

const WEBSITE_TASKS: [DemoTask; 8] = [
    DemoTask {
        title: "Set up the staging server",
        column: 2,
        priority: Priority::High,
        assignee: Some("linus@example.com"),
        labels: &[],
        milestone: Some("Beta"),
        due_in_days: Some(-5),
        estimate_minutes: Some(120),
    },
    DemoTask {
        title: "Design the hero section",
        column: 2,
        priority: Priority::Medium,
        assignee: Some("grace@example.com"),
        labels: &["design"],
        milestone: Some("Beta"),
        due_in_days: Some(-2),
        estimate_minutes: Some(240),
    },
    DemoTask {
        title: "Build the landing page",
        column: 1,
        priority: Priority::High,
        assignee: Some("grace@example.com"),
        labels: &["feature"],
        milestone: Some("Beta"),
        due_in_days: Some(3),
        estimate_minutes: Some(480),
    },
    DemoTask {
        title: "Fix the login redirect loop",
        column: 1,
        priority: Priority::Urgent,
        assignee: Some("ada@example.com"),
        labels: &["bug"],
        milestone: Some("Beta"),
        due_in_days: Some(1),
        estimate_minutes: Some(60),
    },
    DemoTask {
        title: "Write the getting started guide",
        column: 0,
        priority: Priority::Low,
        assignee: Some("test@example.com"),
        labels: &["docs"],
        milestone: Some("Launch"),
        due_in_days: Some(20),
        estimate_minutes: None,
    },
    DemoTask {
        title: "Add a pricing page",
        column: 0,
        priority: Priority::Medium,
        assignee: Some("linus@example.com"),
        labels: &["feature", "design"],
        milestone: Some("Launch"),
        due_in_days: Some(30),
        estimate_minutes: Some(360),
    },
    DemoTask {
        title: "Announce the launch",
        column: 0,
        priority: Priority::None,
        assignee: None,
        labels: &[],
        milestone: Some("Launch"),
        due_in_days: Some(45),
        estimate_minutes: None,
    },
    DemoTask {
        title: "Tidy up the footer links",
        column: 0,
        priority: Priority::Low,
        assignee: None,
        labels: &["bug"],
        milestone: None,
        due_in_days: None,
        estimate_minutes: Some(15),
    },
];

/// `(task, the task it waits for)`, by title.
const DEPENDENCIES: [(&str, &str); 3] = [
    ("Build the landing page", "Design the hero section"),
    ("Announce the launch", "Build the landing page"),
    ("Announce the launch", "Write the getting started guide"),
];

/// A demo workspace that shows every part of Taskboard: an organization with someone in each
/// role, a public project with milestones, dependencies, templates, logged time, and an
/// automation rule, and a private project for a smaller team.
#[seeder]
pub async fn demo() -> laravel::Result<()> {
    let owner = User::first_where(User::email.eq("test@example.com"))
        .await?
        .or_abort(404)?;
    let mut people = people().await?;

    people.insert("test@example.com", owner.clone());

    let organization = actions::organizations::create(&owner, "Acme", Plan::Team).await?;

    for (_, email, role) in PEOPLE {
        create!(Membership {
            organization: &organization,
            user: &people[email],
            role,
        })
        .await?;
    }

    create!(Invitation {
        organization: &organization,
        email: "new.hire@example.com",
        role: Role::Member,
        token: Invitation::new_token(),
        inviter: &owner,
        expires_at: laravel::now().plus(Invitation::VALID_FOR_DAYS.days()),
    })
    .await?;

    website(&organization, &owner, &people).await?;
    payments(&organization, &owner, &people).await?;
    webhook(&organization).await?;
    side_project(&owner, &people).await?;

    Ok(())
}

/// A free organization that has used up its plan: three active projects and five seats, one of
/// them a pending invitation, so the usage meters and the limit errors have something to show.
async fn side_project(owner: &User, people: &HashMap<&str, User>) -> laravel::Result<()> {
    let organization = actions::organizations::create(owner, "Weekend Hacks", Plan::Free).await?;

    for email in ["grace@example.com", "linus@example.com", "margaret@example.com"] {
        create!(Membership {
            organization: &organization,
            user: &people[email],
            role: Role::Member,
        })
        .await?;
    }

    create!(Invitation {
        organization: &organization,
        email: "friend@example.com",
        role: Role::Member,
        token: Invitation::new_token(),
        inviter: owner,
        expires_at: laravel::now().plus(Invitation::VALID_FOR_DAYS.days()),
    })
    .await?;

    for (key, name) in [("BOT", "Chat bot"), ("GAME", "Puzzle game"), ("BLOG", "Blog")] {
        project(&organization, owner, key, name, Visibility::Organization, owner).await?;
    }

    let mut archived = project(
        &organization,
        owner,
        "OLD",
        "Old experiments",
        Visibility::Organization,
        owner,
    )
    .await?;

    update!(archived {
        archived_at: laravel::now()
    })
    .await?;

    Ok(())
}

async fn people() -> laravel::Result<HashMap<&'static str, User>> {
    let mut people = HashMap::new();

    for (name, email, _) in PEOPLE {
        let user = create!(User::factory() { name, email }).await?;

        people.insert(email, user);
    }

    Ok(people)
}

async fn website(organization: &Organization, owner: &User, people: &HashMap<&str, User>) -> laravel::Result<()> {
    let lead = &people["ada@example.com"];
    let project = project(organization, owner, "WEB", "Website", Visibility::Organization, lead).await?;
    let columns = columns_of(&project).await?;
    let labels = labels_for(&project).await?;
    let milestones = milestones_for(&project).await?;
    let today = owner.today();
    let mut tasks: HashMap<&str, Task> = HashMap::new();

    for demo in &WEBSITE_TASKS {
        let draft = Draft {
            title: demo.title.to_owned(),
            priority: demo.priority,
            assignee_id: demo.assignee.map(|email| people[email].id),
            due_on: demo.due_in_days.and_then(|days| days_from(today, days)),
            estimate_minutes: demo.estimate_minutes,
            label_ids: demo.labels.iter().map(|name| labels[name]).collect(),
            milestone_id: demo.milestone.map(|name| milestones[name]),
            ..Draft::default()
        };

        let task = actions::tasks::create(&project, &columns[demo.column], owner, draft).await?;

        tasks.insert(demo.title, task);
    }

    for (task, blocker) in DEPENDENCIES {
        create!(TaskDependency {
            task: &tasks[task],
            blocked_by_id: tasks[blocker].id,
        })
        .await?;
    }

    let landing_page = &tasks["Build the landing page"];

    for (position, (body, is_done)) in (0..).zip([("Hero", true), ("Feature grid", false), ("Sign-up form", false)]) {
        create!(ChecklistItem {
            task: landing_page,
            body,
            is_done,
            position,
        })
        .await?;
    }

    actions::comments::post(
        landing_page,
        &project,
        lead,
        "@Grace the hero copy is final, so this is good to go once the design lands.".to_owned(),
    )
    .await?;

    let subtask = Draft {
        title: "Make the sign-up form accessible".to_owned(),
        assignee_id: Some(people["grace@example.com"].id),
        parent_id: Some(landing_page.id),
        ..Draft::default()
    };

    let parent_column = Column::find_or_fail(landing_page.column_id).await?;

    actions::tasks::create(&project, &parent_column, owner, subtask).await?;

    log_time(&tasks, people, today).await?;
    templates_for(&project, &labels, owner).await?;
    triage_rule(organization, &project, lead).await?;
    saved_filters_for(&project, owner).await?;

    Ok(())
}

async fn saved_filters_for(project: &Project, user: &User) -> laravel::Result<()> {
    for (name, filters) in [
        (
            "My open tasks",
            serde_json::json!({ "assignee": "me", "status": "open" }),
        ),
        ("Urgent", serde_json::json!({ "priority": "urgent" })),
        ("Due this week", serde_json::json!({ "due": "week" })),
    ] {
        create!(SavedFilter {
            user,
            project,
            name,
            filters,
        })
        .await?;
    }

    Ok(())
}

/// A disabled webhook, so the page has something to show without sending anything anywhere.
async fn webhook(organization: &Organization) -> laravel::Result<()> {
    create!(Webhook {
        organization,
        url: "https://hooks.example.com/taskboard",
        secret: Webhook::new_secret()?,
        events: Json(vec![WebhookEvent::TaskCreated, WebhookEvent::TaskCompleted]),
        enabled: false,
    })
    .await?;

    Ok(())
}

async fn payments(organization: &Organization, owner: &User, people: &HashMap<&str, User>) -> laravel::Result<()> {
    let lead = &people["linus@example.com"];
    let project = project(organization, owner, "PAY", "Payments", Visibility::Private, lead).await?;
    let columns = columns_of(&project).await?;

    create!(ProjectMember {
        project: &project,
        user: lead
    })
    .await?;

    for title in ["Pick a payment provider", "Store cards securely"] {
        let draft = Draft {
            title: title.to_owned(),
            assignee_id: Some(lead.id),
            ..Draft::default()
        };

        actions::tasks::create(&project, &columns[0], owner, draft).await?;
    }

    Ok(())
}

async fn project(
    organization: &Organization,
    creator: &User,
    key: &str,
    name: &str,
    visibility: Visibility,
    lead: &User,
) -> laravel::Result<Project> {
    let project = create!(Project {
        organization,
        key,
        name,
        visibility,
        lead_id: lead.id,
    })
    .await?;

    actions::projects::set_up(&project, creator).await?;

    Ok(project)
}

async fn columns_of(project: &Project) -> laravel::Result<Vec<Column>> {
    project
        .columns()
        .order_by(Column::position)
        .order_by(Column::id)
        .get()
        .await
}

async fn labels_for(project: &Project) -> laravel::Result<HashMap<&'static str, i64>> {
    let mut labels = HashMap::new();

    for (name, color) in LABELS {
        let label = create!(Label { project, name, color }).await?;

        labels.insert(name, label.id);
    }

    Ok(labels)
}

/// An Alpha that's already closed, a Beta under way, and a Launch further out.
async fn milestones_for(project: &Project) -> laravel::Result<HashMap<&'static str, i64>> {
    let today = laravel::time::today();
    let mut milestones = HashMap::new();

    let alpha = create!(Milestone {
        project,
        name: "Alpha",
        description: "The first version our own team uses.",
        starts_on: days_from(today, -42),
        due_on: days_from(today, -21),
        closed_at: laravel::now(),
    })
    .await?;

    for (name, description, starts_in, due_in) in [
        ("Beta", "Open to the first customers.", -14, 14),
        ("Launch", "Public launch.", 14, 45),
    ] {
        let milestone = create!(Milestone {
            project,
            name,
            description,
            starts_on: days_from(today, starts_in),
            due_on: days_from(today, due_in),
        })
        .await?;

        milestones.insert(name, milestone.id);
    }

    milestones.insert("Alpha", alpha.id);

    Ok(milestones)
}

/// A week of logged time on the tasks that are under way or done.
async fn log_time(tasks: &HashMap<&str, Task>, people: &HashMap<&str, User>, today: Date) -> laravel::Result<()> {
    let entries = [
        ("Set up the staging server", "linus@example.com", -6, 90),
        ("Set up the staging server", "linus@example.com", -5, 45),
        ("Design the hero section", "grace@example.com", -4, 180),
        ("Build the landing page", "grace@example.com", -2, 240),
        ("Build the landing page", "grace@example.com", -1, 120),
        ("Fix the login redirect loop", "ada@example.com", 0, 30),
    ];

    for (title, email, days_ago, minutes) in entries {
        let Some(spent_on) = days_from(today, days_ago) else {
            continue;
        };

        create!(TimeEntry {
            task: &tasks[title],
            user: &people[email],
            spent_on,
            minutes,
        })
        .await?;
    }

    Ok(())
}

/// A bug report and a release checklist, with the release already used once.
async fn templates_for(project: &Project, labels: &HashMap<&str, i64>, user: &User) -> laravel::Result<()> {
    create!(TaskTemplate {
        project,
        name: "Bug report",
        title: "Bug: ",
        description: "What happened, what you expected, and how to make it happen again.",
        priority: Priority::High,
        estimate_minutes: 60,
        label_ids: Json(vec![labels["bug"]]),
        checklist: Json(vec![
            "Reproduce it".to_owned(),
            "Write a failing test".to_owned(),
            "Fix it".to_owned(),
        ]),
    })
    .await?;

    let release = create!(TaskTemplate {
        project,
        name: "Release",
        title: "Release the next version",
        priority: Priority::Medium,
        checklist: Json(vec![
            "Update the changelog".to_owned(),
            "Tag the release".to_owned(),
            "Deploy to production".to_owned(),
            "Announce it".to_owned(),
        ]),
    })
    .await?;

    actions::templates::create_task(&release, project, user).await?;

    Ok(())
}

/// Urgent tasks nobody has picked up go to the project's lead.
async fn triage_rule(organization: &Organization, project: &Project, lead: &User) -> laravel::Result<()> {
    create!(AutomationRule {
        organization,
        project,
        name: "Send urgent tasks to the lead",
        trigger: Trigger::TaskCreated,
        conditions: Json(vec![
            RuleCondition {
                field: ConditionField::Priority,
                operator: ConditionOperator::Is,
                value: "urgent".into(),
            },
            RuleCondition {
                field: ConditionField::Assignee,
                operator: ConditionOperator::IsNotSet,
                value: serde_json::Value::Null,
            },
        ]),
        actions: Json(vec![RuleAction {
            kind: ActionType::SetAssignee,
            value: lead.id.into(),
        }]),
    })
    .await?;

    Ok(())
}

fn days_from(today: Date, days: i64) -> Option<Date> {
    today.checked_add(days.days()).ok()
}
