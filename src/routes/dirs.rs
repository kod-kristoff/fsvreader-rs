use askama::Template;
use axum::{
    extract::State,
    response::{ErrorResponse, Html},
};

use crate::{
    errors::Error,
    metadata::METADATA,
    server::AppState,
    view::{IndexTemplate, ShowdirTemplate},
};

// from fastapi import APIRouter, Request
// from fastapi.responses import HTMLResponse
//
// from fsvreader.errors import UnknownDirError
// from fsvreader.metadata import METADATA
//
// router = APIRouter()
//
#[tracing::instrument]
#[axum::debug_handler]
pub async fn index(State(app): State<AppState>) -> Result<Html<String>, ErrorResponse> {
    // @router.get("/", response_class=HTMLResponse, name="home")
    // async def index(
    //     request: Request,
    // ) -> HTMLResponse:
    //     templates = request.app.state.templates
    //     return templates.TemplateResponse(request=request, name="firstpage.html")
    let template = IndexTemplate {
        title: None,
        root_path: &app.root_path,
    };
    Ok(Html(template.render().map_err(|err| {
        Error::from(err).to_error_response(&app.root_path)
    })?))
}
pub async fn showdir(
    State(app): State<AppState>,
    dirname: String,
) -> Result<Html<String>, ErrorResponse> {
    if !METADATA.contains_key(&dirname.as_str()) {
        todo!()
    }

    let metadata = &METADATA[&dirname.as_str()];
    let template = ShowdirTemplate {
        title: Some(metadata.title),
        metadata,
        root_path: &app.root_path,
    };
    Ok(Html(template.render().map_err(|err| {
        Error::from(err).to_error_response(&app.root_path)
    })?))
}
// @router.get("/dir/{dirname}", response_class=HTMLResponse, name="showdir")
// async def showdir(
//     request: Request,
//     dirname: str,
// ) -> HTMLResponse:
//     if dirname not in METADATA:
//         raise UnknownDirError(dir=dirname)
//     templates = request.app.state.templates
//     return templates.TemplateResponse(
//         request=request,
//         name=f"{dirname}.html",
//         context={"title": METADATA[dirname]["title"]},
//     )
