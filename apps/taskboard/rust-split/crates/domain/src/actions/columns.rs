use laravel::db;
use laravel::model::update;
use taskboard_core::models::Column;
use taskboard_core::support::positions;

/// Moves a column to `position` among its project's columns and renumbers them from zero.
pub async fn move_to(column: &Column, position: usize) -> laravel::Result<()> {
    let ids = ordered_ids(column.project_id).await?;

    renumber(&positions::move_to(&ids, column.id, position)).await
}

/// Deletes a column and closes the gap it leaves.
pub async fn delete(column: Column) -> laravel::Result<()> {
    db::transaction(async |_| {
        let ids = ordered_ids(column.project_id).await?;
        let remaining = positions::remove(&ids, column.id);

        column.delete().await?;

        renumber(&remaining).await
    })
    .await
}

pub async fn next_position(project_id: i64) -> laravel::Result<i32> {
    let count = Column::query()
        .filter(Column::project_id.eq(project_id))
        .count()
        .await?;

    Ok(i32::try_from(count)?)
}

async fn ordered_ids(project_id: i64) -> laravel::Result<Vec<i64>> {
    Column::query()
        .filter(Column::project_id.eq(project_id))
        .order_by(Column::position)
        .order_by(Column::id)
        .pluck(Column::id)
        .await
}

async fn renumber(ids: &[i64]) -> laravel::Result<()> {
    db::transaction(async |_| {
        for (position, id) in (0..).zip(ids) {
            update!(Column::query().filter(Column::id.eq(*id)) { position }).await?;
        }

        Ok(())
    })
    .await
}
