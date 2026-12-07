use axum::extract::{Path, State};
use axum::response::Html;
use minijinja::context;

use crate::errors::Error;
use crate::metadata::{self};
use crate::server::AppState;
use crate::view::ErrorResponse;

#[tracing::instrument]
#[axum::debug_handler]
pub async fn readerfile(
    State(app): State<AppState>,
    Path((textdir, textfile)): Path<(String, String)>,
) -> Result<Html<String>, ErrorResponse> {
    let Some(metadata) = metadata::get_textdir(&textdir) else {
        todo!()
    };
    let Some(text) = metadata.get_text(&textfile) else {
        todo!()
    };
    let template_name = format!("{textdir}_{textfile}");
    let title = format!("{} | {}", text.title, metadata.title);
    let template = app
        .env
        .get_template(&template_name)
        .map_err(|err| Error::from(err).to_error_response(&app))?;
    Ok(Html(
        template
            .render(context! {root_path => &app.root_path, back => &textdir, title => title})
            .map_err(|err| Error::from(err).to_error_response(&app))?,
    ))

    // @router.get(
    //     "/reader/{textdir}/{textfile}",
    //     response_class=HTMLResponse,
    //     name="reader",
    // )
    // async def readerfile(
    //     request: Request,
    //     textdir: str,
    //     textfile: str,
    // ) -> HTMLResponse:
    //     if textdir not in METADATA:
    //         raise UnknownDirError(dir=textdir)
    //     if textfile not in METADATA[textdir]["texts"]:
    //         raise UnknownFileError(dir=textdir, file=textfile)
    //     templates = request.app.state.templates
    //     title = f"{METADATA[textdir]['texts'][textfile]['title']} | {METADATA[textdir]['title']}"
    //     return templates.TemplateResponse(
    //         request=request,
    //         name=f"{textdir}_{textfile}",
    //         context={"title": title, "back": textdir},
    //     )
}
