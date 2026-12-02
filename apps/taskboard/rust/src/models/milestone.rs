use laravel::db::{self, Builder};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{Project, Task};

#[model]
pub struct Milestone {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub starts_on: Option<Date>,
    pub due_on: Option<Date>,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub tasks: HasMany<Task>,
    #[has_many(filter = Task::completed_at.is_not_null())]
    pub done_tasks: HasMany<Task>,
}

impl Milestone {
    pub fn is_closed(&self) -> bool {
        self.closed_at.is_some()
    }

    /// The project's milestones as lists show them: open ones first, then by due date with
    /// undated ones last, then by ID.
    pub fn listed_in(project_id: i64) -> Builder<Milestone> {
        Milestone::query()
            .filter(Milestone::project_id.eq(project_id))
            .order_by(db::raw!("closed_at is not null"))
            .order_by(db::raw!("due_on is null"))
            .order_by(Milestone::due_on)
            .order_by(Milestone::id)
    }

    pub async fn belongs_to_project(id: i64, project_id: i64) -> laravel::Result<bool> {
        Milestone::query()
            .filter(Milestone::id.eq(id) & Milestone::project_id.eq(project_id))
            .exists()
            .await
    }
}

/// The `{id, name}` shape task forms offer as choices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MilestoneRef {
    pub id: i64,
    pub name: String,
}

impl MilestoneRef {
    /// The project's open milestones, the ones a task can be put in, in list order.
    pub async fn open_in(project_id: i64) -> laravel::Result<Vec<MilestoneRef>> {
        let milestones = Milestone::listed_in(project_id)
            .filter(Milestone::closed_at.is_null())
            .get()
            .await?;

        Ok(milestones.iter().map(MilestoneRef::from).collect())
    }
}

impl From<&Milestone> for MilestoneRef {
    fn from(milestone: &Milestone) -> Self {
        Self {
            id: milestone.id,
            name: milestone.name.clone(),
        }
    }
}

#[factory(Milestone)]
pub struct MilestoneFactory;

impl MilestoneFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Milestone> {
        create!(Milestone {
            project: Project::factory(),
            name: fake.unique().word(),
        })
    }

    #[must_use]
    pub fn closed(self) -> Self {
        self.state(|milestone, _| milestone.closed_at(laravel::now()))
    }
}
