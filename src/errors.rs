//! Error types.

// use crate::model::{EmailError, FamilyNameError, GivenNameError, PhoneError};
// use derive_more::Debug;
use thiserror::Error;

/// An error can be the client's fault ([Self::Client]) or the server's fault ([Self::Server]).
#[derive(Error, Debug)]
pub enum Error {
    #[error("Client error: {0}")]
    Client(#[from] ClientError),

    #[error("Server error: {0}")]
    Server(ServerError),
}

/// An error that is the client's fault. We will display an error page to the client.
#[derive(Error, Debug)]
pub enum ClientError {
    /// The page that the client requested does not exist.
    #[error("Page not found")]
    NotFound,
    // #[error("{0}")]
    // NotUnique(#[from] NotUniqueError),
}

// /// Indicates that the user entered an item that must be unique but already exists in the database.
// #[derive(Error, Debug)]
// pub enum NotUniqueError {
//     /// Indicates that the user entered an email address that already exists in the database.
//     #[error("The email address is not unique")]
//     Email,
// }

/// An error that is the server's fault. We will return an Internal Server Error to the client, and
/// log the error message.
#[derive(Error, Debug)]
pub enum ServerError {
    /// The application couldn't bind a socket.
    #[error("Couldn't bind socket: {0}")]
    Bind(#[source] std::io::Error),
    // /// The application couldn't start.
    // #[error("Couldn't start server: {0}")]
    // Run(#[source] std::io::Error),
    //
    /// An HTTP route failed to render a template.
    #[error("Couldn't render template: {0}")]
    Render(#[from] askama::Error),
    /// An HTTP route failed to render a template.
    #[error("Couldn't render template: {0}")]
    RenderM(#[from] minijinja::Error),
    //
    // #[error("Database error: {0}")]
    // Database(#[from] DatabaseError),
    //
    // #[error("JSON error: {0}")]
    // Json(#[from] serde_json::Error),
    //
    // #[error("Regex error: {0}")]
    // Regex(#[from] regex::Error),
    //
    // #[error("Locale error: {0}")]
    // Locale(#[from] LocaleError),
    //
    // #[error("HTTP error: {0}")]
    // Http(#[from] axum::http::Error),
    //
    // #[error("Parsing error: {0}")]
    // Parsing(#[from] ParseError),
}

// #[derive(thiserror::Error, Debug, PartialEq)]
// pub enum ParseError {
//     #[error("{0}")]
//     GivenName(#[from] GivenNameError),
//
//     #[error("{0}")]
//     FamilyName(#[from] FamilyNameError),
//
//     #[error("{0}")]
//     Email(#[from] EmailError),
//
//     #[error("{0}")]
//     Phone(#[from] PhoneError),
//
//     #[error("{0}")]
//     Cursor(#[from] CursorError),
// }
/// Given a error that can be converted into a [ServerError], converts it into an [Error::Server].
impl<E> From<E> for Error
where
    E: Into<ServerError>,
{
    fn from(err: E) -> Self {
        Error::Server(err.into())
    }
}
// class MissingError(Exception):
//     """Raised when something is missing."""
//
//     def __init__(self, *, title: str, header: str, message: str) -> None:
//         self.title = title
//         self.header = header
//         self.message = message
//
//
// class UnknownDirError(MissingError):
//     """Raised when an dir is missing."""
//
//     def __init__(self, *, dir: str) -> None:
//         super().__init__(
//             title="Okänd mapp", header="Mapp saknas", message=f"Mappen '{dir}' saknas"
//         )
//
//
// class UnknownFileError(MissingError):
//     """Raised when a file is missing."""
//
//     def __init__(self, *, dir: str, file: str) -> None:
//         super().__init__(
//             title="Okänd fil",
//             header="Fil saknas",
//             message=f"Filen '{file}' saknas i mappen '{dir}'",
//         )
