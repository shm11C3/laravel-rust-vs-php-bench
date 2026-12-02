use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::__Model__;
use crate::services::__models__::fetch_quote;

#[derive(Queueable)]
pub struct Sync__Model__ {
    pub __model__: __Model__,
}

#[job]
impl Sync__Model__ {
    pub async fn handle(mut self) -> laravel::Result<()> {
        let quote = fetch_quote(&self.__model__).await?;

        update!(self.__model__ {
            total: quote.total,
            external_ref: quote.reference,
        })
        .await?;

        Ok(())
    }
}
