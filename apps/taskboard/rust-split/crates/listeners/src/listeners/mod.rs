//! Listeners for the events in `taskboard_core::events`.
//!
//! Listeners for one event run in order of their module paths, so the activity log records an
//! event before the automation rules it triggers add entries of their own.
pub mod activity_log;
pub mod automation;
pub mod notifications;
pub mod webhooks;
