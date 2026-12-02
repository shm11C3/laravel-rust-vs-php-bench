use std::collections::{BTreeSet, HashMap, HashSet};

use laravel::db::{self, col, values};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Project;

/// The most task IDs one query of `task_labels` takes, as with the framework's eager loads.
const CHUNK: usize = 1000;

#[model]
pub struct Label {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub color: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
}

impl Label {
    pub async fn is_name_taken(project_id: i64, name: &str, except: Option<i64>) -> laravel::Result<bool> {
        Label::query()
            .filter(Label::project_id.eq(project_id) & Label::name.eq(name))
            .filter(except.map(|id| Label::id.ne(id)))
            .exists()
            .await
    }

    /// Whether every ID names one of the project's labels.
    pub async fn all_belong_to(project_id: i64, ids: &[i64]) -> laravel::Result<bool> {
        let ids: Vec<i64> = ids.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();

        if ids.is_empty() {
            return Ok(true);
        }

        let found = Label::query()
            .filter(Label::project_id.eq(project_id) & Label::id.is_in(&ids))
            .count()
            .await?;

        Ok(usize::try_from(found).is_ok_and(|found| found == ids.len()))
    }
}

/// The `task_labels` join table, which links tasks to their labels. It has no key of its own, so
/// it isn't a model.
pub struct TaskLabel;

impl TaskLabel {
    /// Labels joined to the rows that link them to tasks.
    fn linked() -> db::Builder {
        db::table("labels").join("task_labels", col("task_labels.label_id").eq(col("labels.id")))
    }

    /// The IDs of the task's labels.
    pub async fn label_ids(task_id: i64) -> laravel::Result<Vec<i64>> {
        Self::linked()
            .filter(col("task_labels.task_id").eq(task_id))
            .pluck("labels.id")
            .await
    }

    /// The IDs of the tasks with the label, as a subquery.
    pub fn task_ids(label_id: i64) -> db::Builder {
        db::table("task_labels")
            .filter(col("label_id").eq(label_id))
            .select(["task_id"])
    }

    /// How many tasks have each of the labels, by label ID. Labels on no task are left out.
    pub async fn task_counts(label_ids: &[i64]) -> laravel::Result<HashMap<i64, u64>> {
        if label_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let counts = db::table("task_labels")
            .select(("label_id", col("*").count()))
            .filter(col("label_id").is_in(label_ids))
            .group_by(["label_id"])
            .get::<(i64, i64)>()
            .await?;

        counts
            .into_iter()
            .map(|(label_id, count)| Ok((label_id, u64::try_from(count)?)))
            .collect()
    }

    /// Links the task to each of the labels, in order.
    pub async fn attach(task_id: i64, label_ids: &[i64]) -> laravel::Result<()> {
        if label_ids.is_empty() {
            return Ok(());
        }

        let rows: Vec<_> = label_ids
            .iter()
            .map(|&label_id| values! { task_id: task_id, label_id: label_id })
            .collect();

        db::table("task_labels").insert(rows).await?;

        Ok(())
    }

    pub async fn detach(task_id: i64, label_ids: &[i64]) -> laravel::Result<()> {
        if label_ids.is_empty() {
            return Ok(());
        }

        db::table("task_labels")
            .filter(col("task_labels.task_id").eq(task_id))
            .filter(col("task_labels.label_id").is_in(label_ids))
            .delete()
            .await?;

        Ok(())
    }
}

/// The `{id, name, color}` shape pages use for a label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LabelRef {
    pub id: i64,
    pub name: String,
    pub color: String,
}

impl LabelRef {
    /// The project's labels, by name.
    pub async fn all_in(project_id: i64) -> laravel::Result<Vec<LabelRef>> {
        let labels = Label::query()
            .filter(Label::project_id.eq(project_id))
            .order_by(Label::name)
            .order_by(Label::id)
            .get()
            .await?;

        Ok(labels.iter().map(LabelRef::from).collect())
    }

    /// The labels of each task, by task ID. Tasks without labels are left out.
    pub async fn of_tasks(task_ids: impl IntoIterator<Item = i64>) -> laravel::Result<HashMap<i64, Vec<LabelRef>>> {
        let mut seen = HashSet::new();
        let task_ids: Vec<i64> = task_ids.into_iter().filter(|id| seen.insert(*id)).collect();
        let mut labels: HashMap<i64, Vec<LabelRef>> = HashMap::new();

        for task_ids in task_ids.chunks(CHUNK) {
            let rows = TaskLabel::linked()
                .select(["task_labels.task_id", "labels.id", "labels.name", "labels.color"])
                .filter(col("task_labels.task_id").is_in(task_ids))
                .get::<(i64, i64, String, String)>()
                .await?;

            for (task_id, id, name, color) in rows {
                labels.entry(task_id).or_default().push(LabelRef { id, name, color });
            }
        }

        Ok(labels)
    }
}

impl From<&Label> for LabelRef {
    fn from(label: &Label) -> Self {
        Self {
            id: label.id,
            name: label.name.clone(),
            color: label.color.clone(),
        }
    }
}

#[factory(Label)]
pub struct LabelFactory;

impl LabelFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Label> {
        create!(Label {
            project: Project::factory(),
            name: fake.unique().word(),
            color: "#3B82F6",
        })
    }
}
