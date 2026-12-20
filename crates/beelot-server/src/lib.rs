//! Beelot's web server: local and online tables, accounts, match history and privacy, serving the frontend.

pub mod api;
pub mod app;
pub mod auth;
pub mod browser_traces;
pub mod clock;
pub mod config;
pub mod db;
pub mod error;
pub mod etags;
pub mod history;
pub mod jobs;
pub mod limits;
pub mod logs;
pub mod metrics;
pub mod mistakes;
pub mod preload;
pub mod privacy;
pub mod rating;
pub mod route_manifest;
pub mod routes;
pub mod season;
pub mod tables;
pub mod telemetry;
pub mod top_cache;
pub mod tournament;
pub mod traces;
