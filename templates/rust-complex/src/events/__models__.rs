use laravel::event::Event;

#[derive(Event)]
pub struct __Model__Created {
    pub __model___id: i64,
    pub email: String,
}
