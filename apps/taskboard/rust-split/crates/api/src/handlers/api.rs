//! The JSON API under `/api/v1`, authenticated with personal access tokens. It answers with the
//! same permissions as the web pages, judged for the token's owner.

pub mod projects;
pub mod tasks;
