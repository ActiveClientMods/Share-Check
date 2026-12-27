//! Writes the files that the end-to-end tests drop on the app into the folder given as argument.

use std::path::PathBuf;
use std::{env, fs, io};

use test_files::pdf::{Annotation, Document, Page, bomb, build};

/// Writes all files over those of an earlier run.
///
/// # Errors
///
/// Fails when no folder is given or it can't be written to.
fn main() -> io::Result<()> {
    let folder = env::args_os().nth(1).map(PathBuf::from).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "Name the folder to write to")
    })?;
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("covered-name.pdf"), covered_name())?;
    fs::write(folder.join("comment.pdf"), comment())?;
    fs::write(folder.join("properties.pdf"), properties())?;
    fs::write(folder.join("clean.pdf"), clean())?;
    fs::write(folder.join("bomb.pdf"), bomb()?)?;
    fs::write(folder.join("damaged.pdf"), &clean()[..40])
}

/// Returns a document with a name under a black bar.
fn covered_name() -> Vec<u8> {
    build(vec![
        Page::new().text(72.0, 700.0, "Offer for a customer"),
        Page::new()
            .text(72.0, 700.0, "Customer:")
            .text(140.0, 700.0, "Erika Muster")
            .bar([138.0, 696.0, 80.0, 14.0], 0.0),
    ])
}

/// Returns a document with a comment and an attached file.
fn comment() -> Vec<u8> {
    let page = Page::new()
        .text(72.0, 700.0, "Offer for a customer")
        .annotation(Annotation::Comment {
            area: [72.0, 696.0, 120.0, 16.0],
            kind: "Highlight",
            text: "Zu teuer?\nBitte prüfen",
            author: "Erika Muster",
        });
    Document::new(vec![page]).attach("prices.xlsx").build()
}

/// Returns a document that says who made it, with what and when.
fn properties() -> Vec<u8> {
    Document::new(vec![Page::new().text(72.0, 700.0, "Invented overview")])
        .info("Title", "Offer, second try")
        .info("Author", "Erika Muster")
        .info("Company", "Muster GmbH")
        .info("Creator", "Invented Writer 7")
        .info("CreationDate", "D:20261227100300+01'00'")
        .info("Project", "Bluebird")
        .build()
}

/// Returns a document without anything hidden.
fn clean() -> Vec<u8> {
    build(vec![Page::new().text(72.0, 700.0, "Invented overview")])
}
