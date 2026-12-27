//! The parts of a HAR file that can hold secrets, as the file names them.
//!
//! Programs leave out parts or write `null` instead, so every part can be missing.

use serde::Deserialize;

/// A web request and its answer.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// What was sent.
    pub request: Option<Request>,
    /// The answer.
    pub response: Option<Response>,
    /// The messages over a connection that stayed open. Only some browsers write them.
    #[serde(rename = "_webSocketMessages")]
    pub messages: Option<Vec<Message>>,
}

/// What was sent.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Request {
    /// How it was made, such as `GET`.
    pub method: Option<String>,
    /// Where it went.
    pub url: Option<String>,
    /// Its headers.
    pub headers: Option<Vec<Field>>,
    /// Its cookies. They are in the headers too, unless a program left those out.
    pub cookies: Option<Vec<Field>>,
    /// Its content.
    #[serde(rename = "postData")]
    pub body: Option<Body>,
}

/// An answer.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Response {
    /// Its headers.
    pub headers: Option<Vec<Field>>,
    /// The cookies it sets. They are in the headers too, unless a program left those out.
    pub cookies: Option<Vec<Field>>,
    /// Its content.
    pub content: Option<Body>,
}

/// A name and its value.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Field {
    /// The name.
    pub name: Option<String>,
    /// The value.
    pub value: Option<String>,
}

/// The content of a request or an answer.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Body {
    /// Its type, such as `text/html`.
    #[serde(rename = "mimeType")]
    pub mime_type: Option<String>,
    /// The content.
    pub text: Option<String>,
    /// The fields of a form. A file can have them instead of the content.
    pub params: Option<Vec<Field>>,
    /// How the content is written, if not as it is.
    pub encoding: Option<String>,
}

/// A message over a connection that stayed open.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Message {
    /// What it says.
    pub data: Option<String>,
}
