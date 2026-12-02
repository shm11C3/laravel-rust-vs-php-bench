//! 8 models tied into one cycle by `belongs_to` + `has_many`, plus 4 `belongs_to_many` between them.
//! `cargo check`: about 10 s. Delete the 4 `belongs_to_many` fields and it drops to about 0.8 s.

use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};

#[model]
pub struct M0 {
    pub id: i64,
    #[has_many(foreign_key = "m0_id")]
    pub m1s: HasMany<M1>,
    #[has_many(foreign_key = "m0_id")]
    pub m2s: HasMany<M2>,
    #[belongs_to_many(table = "links0")]
    pub linked0: BelongsToMany<M4>,
}

#[model]
pub struct M1 {
    pub id: i64,
    pub m0_id: i64,
    #[belongs_to]
    pub m0: BelongsTo<M0>,
    #[has_many(foreign_key = "m1_id")]
    pub m2s: HasMany<M2>,
    #[has_many(foreign_key = "m1_id")]
    pub m3s: HasMany<M3>,
    #[belongs_to_many(table = "links1")]
    pub linked1: BelongsToMany<M5>,
}

#[model]
pub struct M2 {
    pub id: i64,
    pub m0_id: i64,
    #[belongs_to]
    pub m0: BelongsTo<M0>,
    pub m1_id: i64,
    #[belongs_to]
    pub m1: BelongsTo<M1>,
    #[has_many(foreign_key = "m2_id")]
    pub m3s: HasMany<M3>,
    #[has_many(foreign_key = "m2_id")]
    pub m4s: HasMany<M4>,
    #[belongs_to_many(table = "links2")]
    pub linked2: BelongsToMany<M6>,
}

#[model]
pub struct M3 {
    pub id: i64,
    pub m1_id: i64,
    #[belongs_to]
    pub m1: BelongsTo<M1>,
    pub m2_id: i64,
    #[belongs_to]
    pub m2: BelongsTo<M2>,
    #[has_many(foreign_key = "m3_id")]
    pub m4s: HasMany<M4>,
    #[has_many(foreign_key = "m3_id")]
    pub m5s: HasMany<M5>,
    #[belongs_to_many(table = "links3")]
    pub linked3: BelongsToMany<M7>,
}

#[model]
pub struct M4 {
    pub id: i64,
    pub m2_id: i64,
    #[belongs_to]
    pub m2: BelongsTo<M2>,
    pub m3_id: i64,
    #[belongs_to]
    pub m3: BelongsTo<M3>,
    #[has_many(foreign_key = "m4_id")]
    pub m5s: HasMany<M5>,
    #[has_many(foreign_key = "m4_id")]
    pub m6s: HasMany<M6>,
}

#[model]
pub struct M5 {
    pub id: i64,
    pub m3_id: i64,
    #[belongs_to]
    pub m3: BelongsTo<M3>,
    pub m4_id: i64,
    #[belongs_to]
    pub m4: BelongsTo<M4>,
    #[has_many(foreign_key = "m5_id")]
    pub m6s: HasMany<M6>,
    #[has_many(foreign_key = "m5_id")]
    pub m7s: HasMany<M7>,
}

#[model]
pub struct M6 {
    pub id: i64,
    pub m4_id: i64,
    #[belongs_to]
    pub m4: BelongsTo<M4>,
    pub m5_id: i64,
    #[belongs_to]
    pub m5: BelongsTo<M5>,
    #[has_many(foreign_key = "m6_id")]
    pub m7s: HasMany<M7>,
}

#[model]
pub struct M7 {
    pub id: i64,
    pub m5_id: i64,
    #[belongs_to]
    pub m5: BelongsTo<M5>,
    pub m6_id: i64,
    #[belongs_to]
    pub m6: BelongsTo<M6>,
}

