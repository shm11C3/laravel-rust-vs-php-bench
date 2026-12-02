use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "__Model__ #{__model___id} received")]
pub struct __Model__Receipt {
    pub __model___id: i64,
}
