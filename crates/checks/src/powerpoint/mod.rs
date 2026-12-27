//! Checks of PowerPoint presentations.

mod area;
mod comments;
mod external_links;
mod hidden_objects;
mod hidden_slides;
mod presentation;
mod slide_content;
mod speaker_notes;

pub use comments::Comments;
pub use external_links::ExternalLinks;
pub use hidden_objects::HiddenObjects;
pub use hidden_slides::HiddenSlides;
pub use presentation::Presentation;
pub use speaker_notes::SpeakerNotes;
