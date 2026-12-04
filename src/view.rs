use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
};

use crate::{
    errors::{ClientError, Error},
    metadata::Metadata,
};

/// An HTML template for the first page.
#[derive(Debug, Template)]
#[template(path = "firstpage.html")]
pub struct IndexTemplate<'root> {
    pub title: Option<String>,
    pub root_path: &'root str,
}

/// An HTML template for the showdir page.
#[derive(Debug, Template)]
#[template(path = "showdir.html")]
pub struct ShowdirTemplate<'root> {
    pub title: Option<&'root str>,
    pub root_path: &'root str,
    pub metadata: &'root Metadata,
}

/// An HTML template for error responses.
#[derive(Debug, Template)]
#[template(path = "error.html")]
struct ErrorPage<'root> {
    title: Option<String>,
    root_path: &'root str,
    err: Error,
}

/// Error rendered as an HTML response.
#[derive(thiserror::Error, Debug)]
#[error("Error response")]
pub struct ErrorResponse {
    status: StatusCode,
    body: Html<String>,
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> axum::http::Response<axum::body::Body> {
        (self.status, Html(self.body)).into_response()
    }
}

impl Error {
    // Converts this error into a translated HTML response.
    pub fn to_error_response(self, root_path: &str) -> ErrorResponse {
        let status = match self {
            // `NotFound` is the only client error for which we return an error page. Other client
            // errors refer to specific form fields, and are displayed along with their fields.
            Self::Client(ClientError::NotFound) => StatusCode::NOT_FOUND,

            _ => {
                // Anything else is an internal server error, so we log it.
                tracing::error!("{}", self);
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        let page = ErrorPage {
            title: None,
            root_path,
            //     t,
            //     lang: t.properties().language().id.clone(),
            //     lang_uris: vec![],
            err: self,
            //     flashed_messages: vec![],
        };

        if let Ok(body) = page.render() {
            // if status == StatusCode::NOT_FOUND {
            ErrorResponse {
                status,
                // body: Html("Not found".into()),
                body: Html(body),
            }
        } else {
            ErrorResponse {
                status,
                body: Html(String::from("Something went wrong")),
            }
        }
    }
}
