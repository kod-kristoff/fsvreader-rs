use axum::{Router, routing};

use crate::server::AppState;

pub mod dirs;
pub mod lookup;
pub mod reader;
// from fastapi import APIRouter
//
// from fsvreader.routes import dirs, lookup, reader, statics
//
// router = APIRouter()
//
// router.include_router(dirs.router)
// router.include_router(reader.router)
// router.include_router(statics.router)
// router.include_router(lookup.router)

pub fn router(app: AppState) -> Router {
    Router::new()
        .route("/", routing::get(dirs::index))
        .with_state(app)
}
