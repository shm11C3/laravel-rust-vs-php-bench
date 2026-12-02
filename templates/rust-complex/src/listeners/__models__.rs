use laravel::event::{Event, listener};
use laravel::mail;

use crate::events::__models__::__Model__Created;
use crate::mail::__models__::__Model__Receipt;

#[listener]
pub async fn send___model___receipt(event: Event<__Model__Created>) -> laravel::Result<()> {
    mail::to(&event.email)
        .send(__Model__Receipt {
            __model___id: event.__model___id,
        })
        .await?;

    Ok(())
}
