use std::sync::Arc;

use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
};
use minijinja::{Value, context, value::Enumerator};

use crate::{
    errors::{ClientError, Error},
    metadata::{Metadata, Text},
    server::AppState,
};
// impl minijinja::value::Object for Text {
//     fn get_value(self: &std::sync::Arc<Self>, key: &minijinja::Value) -> Option<minijinja::Value> {
//         match key.as_str()? {
//             "title" => Some(minijinja::Value::from(self.title)),
//             "commentary" => Some(minijinja::Value::from(self.commentary)),
//             _ => None,
//         }
//     }
//
//     fn enumerate(self: &Arc<Self>) -> Enumerator {
//         Enumerator::Str(&["title", "commentary"])
//     }
// }
// impl minijinja::value::Object for Metadata {
//     fn get_value(self: &std::sync::Arc<Self>, key: &minijinja::Value) -> Option<minijinja::Value> {
//         match key.as_str()? {
//             "title" => Some(minijinja::Value::from(self.title)),
//             "texts" => Some(minijinja::Value::make_object_map(
//                 self.clone(),
//                 |this| Box::new(this.texts.keys().map(|k| Value::from(*k))),
//                 |this, key| {
//                     this.texts
//                         .get(key.as_str()?)
//                         .map(|v| Value::from_object(*v))
//                 }, // self.texts
//                    // .iter()
//                    // .map(|(k, v)| (*k, minijinja::Value::from_object(*v))),
//             )),
//             _ => None,
//         }
//     }
//     fn enumerate(self: &Arc<Self>) -> Enumerator {
//         Enumerator::Str(&["title", "texts"])
//     }
// }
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
    pub fn to_error_response(self, app: &AppState) -> ErrorResponse {
        let (status, msg) = match self {
            // `NotFound` is the only client error for which we return an error page. Other client
            // errors refer to specific form fields, and are displayed along with their fields.
            Self::Client(ClientError::NotFound) => {
                (StatusCode::NOT_FOUND, String::from("Sidan finns inte"))
            }

            _ => {
                // Anything else is an internal server error, so we log it.
                tracing::error!("{}", self);
                (StatusCode::INTERNAL_SERVER_ERROR, "Oväntat fel".to_string())
            }
        };

        match app.env.get_template("error.html") {
            Ok(page) => match page.render(context! {msg, root_path => &app.root_path}) {
                Ok(body) => {
                    return ErrorResponse {
                        status,
                        body: Html(body),
                    };
                }
                Err(err) => {
                    tracing::error!("{}", err);
                }
            },
            Err(err) => {
                tracing::error!("{}", err);
            }
        }
        ErrorResponse {
            status,
            body: Html(String::from("Oväntat fel")),
        }
    }
}
