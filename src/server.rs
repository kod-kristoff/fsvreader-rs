use axum::debug_handler;
use axum::extract::State;
use axum::http::Request;
use axum::routing::get;
use karp_red_api_client::client::Client;
use minijinja::{Environment, path_loader};
use tower::ServiceBuilder;
use tower_http::request_id::{MakeRequestUuid, RequestId};
use tower_http::{ServiceBuilderExt, services::ServeDir, trace::TraceLayer};

use crate::config::{AppSettings, Settings};
use crate::errors::{ClientError, Error};
use crate::routes::{dirs, reader};
use crate::view::ErrorResponse;

// import traceback
// from contextlib import asynccontextmanager
// from logging.config import dictConfig
//
// import asgi_correlation_id
// import karp_api_client
// from asgi_correlation_id import CorrelationIdMiddleware
// from asgi_correlation_id.context import correlation_id
// from fastapi import FastAPI, HTTPException, Request, status
// from fastapi.exception_handlers import http_exception_handler
// from fastapi.staticfiles import StaticFiles
//
// from fsvreader import routes, templating
// from fsvreader.config import Settings
// from fsvreader.errors import MissingError

#[derive(Debug, Clone)]
pub struct AppState {
    pub root_path: String,
    pub env: minijinja::Environment<'static>,
    pub karp_client: Client,
}

pub fn create_server(settings: Settings) -> axum::Router {
    let app = init_app_state(settings);
    let middleware = ServiceBuilder::new()
        .set_x_request_id(MakeRequestUuid)
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request<_>| {
                // Log the request id as generated.
                let request_id = request.extensions().get::<RequestId>().unwrap();

                match request_id.header_value().to_str() {
                    Ok(request_id) => tracing::info_span!("http_request", request_id),
                    Err(_) => tracing::info_span!("http_request", request_id = ?request_id),
                }
            }),
        )
        // send headers from request to response headers
        .propagate_x_request_id();

    axum::Router::new()
        .route(&format!("{}/", app.root_path), get(dirs::index))
        .route(
            &format!("{}/dir/{{dirname}}", app.root_path),
            get(dirs::showdir),
        )
        .route(
            &format!("{}/reader/{{textdir}}/{{textfile}}", app.root_path),
            get(reader::readerfile),
        )
        .route(
            &format!("{}/lexseasy/{{words}}", app.root_path),
            get(reader::readerfile),
        )
        .fallback(not_found)
        .nest_service(
            &format!("{}/static", app.root_path),
            ServiceBuilder::new().service(ServeDir::new("static")),
        )
        .layer(middleware)
        .with_state(app)
}

fn init_app_state(settings: Settings) -> AppState {
    let Settings {
        app: AppSettings {
            root_path,
            template_directory,
        },
    } = settings;
    let mut env = Environment::new();
    env.set_loader(path_loader(&template_directory));
    AppState {
        root_path,
        env,
        karp_client: Client::new(),
    }
}
// def create_server(*, settings: Settings) -> FastAPI:
//     configure_logging()
//     webapp = FastAPI(
//         title="FSvReader",
//         lifespan=lifespan,
//     )
//
//     webapp.state.settings = settings
//     webapp.state._karp_client = karp_api_client.Client()
//     webapp.state.templates = templating.init_template_engine(settings.app)
//     webapp.include_router(routes.router)
//     webapp.mount("/static", StaticFiles(directory="static"), name="static")
//
//     _configure_exception_handlers(webapp)
//     webapp.add_middleware(CorrelationIdMiddleware)
//
//     return webapp
//
//
// def configure_logging() -> None:
//     dictConfig(
//         {
//             "version": 1,
//             "disable_existing_loggers": False,
//             "filters": {
//                 "correlation_id": {
//                     "()": asgi_correlation_id.CorrelationIdFilter,
//                     "uuid_length": 32,
//                 }
//             },
//             "formatters": {
//                 "console": {
//                     "class": "logging.Formatter",
//                     "format": "%(levelname)s:\t\b%(asctime)s %(name)s:%(lineno)d [%(correlation_id)s] %(message)s",
//                 },
//             },
//             "handlers": {
//                 "console": {
//                     "class": "logging.StreamHandler",
//                     "filters": ["correlation_id"],
//                     "formatter": "console",
//                     "stream": "ext://sys.stderr",
//                 },
//             },
//             "loggers": {
//                 "fsvreader": {
//                     "level": "INFO",
//                     "propagate": True,
//                     "handlers": ["console"],
//                 },
//                 # third-party package loggers
//                 "sqlalchemy": {"level": "WARNING", "handlers": ["console"]},
//                 "uvicorn": {"level": "INFO", "handlers": ["console"]},
//                 # "elasticsearch": {"level": "DEBUG", "handlers": ["console"]},
//             },
//         }
//     )
//
//
// def _configure_exception_handlers(app: FastAPI) -> None:
//     @app.exception_handler(MissingError)
//     async def _missing_error(request: Request, exc: MissingError):
//         templates = request.app.state.templates
//         return templates.TemplateResponse(
//             request=request,
//             name="404.html",
//             status_code=status.HTTP_404_NOT_FOUND,
//             context={
//                 "title": exc.title,
//                 "header": exc.header,
//                 "message": exc.message,
//             },
//         )
//
//     @app.exception_handler(Exception)
//     async def _unhandled_exception_handler(request: Request, exc: Exception):
//         def extract_exceptions(excs):
//             output = []
//             for inner_exc in excs:
//                 if hasattr(inner_exc, "exceptions"):
//                     output.extend(extract_exceptions(inner_exc.exceptions))
//                 else:
//                     output.append(inner_exc)
//             return output
//
//         for out_exc in extract_exceptions([exc]):
//             traceback.print_exception(out_exc)
//         return await http_exception_handler(
//             request,
//             HTTPException(
//                 status.HTTP_500_INTERNAL_SERVER_ERROR,
//                 detail="Internal server error",
//                 headers={
//                     "X-Request-ID": correlation_id.get() or "",
//                     "Access-Control-Expose-Headers": "X-Request-ID",
//                 },
//             ),
//         )
//
//

// Called when none of the routes matched.
#[debug_handler]
async fn not_found(
    State(app): State<AppState>,
    // uri: Uri,
    // headers: HeaderMap,
) -> Result<ErrorResponse, ErrorResponse> {
    // Try to get a language code from the path.
    // let lang = if let Some(captures) = URI_LANG_REGEX.captures(uri.path()) {
    //     let lang = &captures["lang"];
    //
    //     // See if we have a locale for that language code.
    //     if let Some(locale) = LOCALES
    //         .iter()
    //         .find(|available_lang| available_lang.id.to_string() == lang)
    //     {
    //         locale.id.clone()
    //     } else {
    //         // We don't have a locale matching the language code in the path;
    //         // try the Accept-Language header.
    //         localisation::best_match_lang_from_header(&headers)
    //     }
    // } else {
    //     // There isn't a language code in the path; try the Accept-Language header.
    //     localisation::best_match_lang_from_header(&headers)
    // };
    //
    // let t = app.translation(&lang);
    Err(Error::Client(ClientError::NotFound).to_error_response(&app))
}
