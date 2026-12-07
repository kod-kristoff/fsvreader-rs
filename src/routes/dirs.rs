use axum::{
    extract::{Path, State},
    response::{ErrorResponse, Html},
};
use minijinja::{Value, context, value::Serde};

use crate::{
    errors::Error,
    metadata::{self},
    server::AppState,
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
    let template = app
        .env
        .get_template("firstpage.html")
        .map_err(|err| Error::from(err).to_error_response(&app))?;
    Ok(Html(
        template
            .render(context! {root_path => &app.root_path})
            .map_err(|err| Error::from(err).to_error_response(&app))?,
    ))
}

#[tracing::instrument]
#[axum::debug_handler]
pub async fn showdir(
    State(app): State<AppState>,
    Path(dirname): Path<String>,
) -> Result<Html<String>, ErrorResponse> {
    let Some(metadata) = metadata::get_textdir(&dirname) else {
        todo!()
    };

    let template = app
        .env
        .get_template("showdir.html")
        .map_err(|err| Error::from(err).to_error_response(&app))?;
    Ok(Html(
        template
            .render(context! {metadata=> Serde(metadata),textdir => &dirname, root_path => &app.root_path})
            .map_err(|err| Error::from(err).to_error_response(&app))?,
    ))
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
