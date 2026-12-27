//! Writes the files that the end-to-end tests drop on the app into the folder given as argument.

use std::path::PathBuf;
use std::{env, fs, io};

use test_files::exif::Tag;
use test_files::pdf::{Annotation, Document, Page, bomb, build};
use test_files::{excel, heif, image, powerpoint, text, word};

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
    fs::write(folder.join("layers.pdf"), layers())?;
    fs::write(folder.join("offer.docx"), offer())?;
    fs::write(folder.join("prices.xlsx"), prices())?;
    fs::write(folder.join("talk.pptx"), talk())?;
    fs::write(folder.join("trip.docx"), trip())?;
    fs::write(folder.join("photo.jpg"), photo())?;
    fs::write(folder.join("phone.heic"), phone_photo())?;
    fs::write(folder.join("server.log"), server_log())?;
    fs::write(folder.join("session.har"), session())?;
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

/// Returns a document with a price on a layer that is switched off.
fn layers() -> Vec<u8> {
    let page = Page::new()
        .text(72.0, 700.0, "Price for you: 900")
        .on_layer(0, |page| page.text(72.0, 600.0, "Lowest price: 700"));
    Document::new(vec![page]).layer("Internal", false).build()
}

/// Returns a Word document with one problem of each kind.
fn offer() -> Vec<u8> {
    word::Document::new(
        "<w:p><w:pPr><w:pStyle w:val='H'/></w:pPr><w:r><w:t>Prices</w:t></w:r></w:p>\
         <w:p><w:r><w:t xml:space='preserve'>The price is </w:t></w:r>\
         <w:del w:author='Erika Muster'><w:r><w:delText>900</w:delText></w:r></w:del>\
         <w:ins w:author='Erika Muster'><w:r><w:t>1200</w:t></w:r></w:ins>\
         <w:r><w:t xml:space='preserve'> euros.</w:t><w:commentReference w:id='1'/></w:r></w:p>\
         <w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>We would also take 800</w:t></w:r></w:p>",
    )
    .styles("<w:style w:type='paragraph' w:styleId='H'><w:name w:val='heading 1'/></w:style>")
    .comments("<w:comment w:id='1' w:author='Max Muster'><w:p><w:r><w:t>They pay this</w:t></w:r></w:p></w:comment>")
    .core("<dc:creator>Erika Muster</dc:creator>")
    .app("<Application>Invented Writer</Application><Company>Muster GmbH</Company>")
    .build()
}

/// Returns an Excel workbook with one problem of each kind.
fn prices() -> Vec<u8> {
    excel::Workbook::default()
        .sheet(
            "Offer",
            "visible",
            "<cols><col min='3' max='3' hidden='1'/></cols><sheetData>\
             <row r='1'><c r='A1' t='str'><v>Screw</v></c><c r='C1'><v>0.12</v></c></row>\
             <row r='2' hidden='1'><c r='A2' t='str'><v>Discount for Muster GmbH</v></c></row></sheetData>",
        )
        .comments(
            "<authors><author>Erika Muster</author></authors><commentList>\
             <comment ref='A1' authorId='0'><text><t>Too cheap?</t></text></comment></commentList>",
        )
        .sheet(
            "Margin",
            "veryHidden",
            "<sheetData><row r='1'><c r='A1' t='str'><v>Margin</v></c><c r='B1'><v>42</v></c></row></sheetData>",
        )
        .link("file:///C:/Users/erika/Purchase.xlsx")
        .core("<dc:creator>Erika Muster</dc:creator>")
        .build()
}

/// Returns a PowerPoint presentation with one problem of each kind.
fn talk() -> Vec<u8> {
    use powerpoint::{placeholder, text_box};

    let on_slide = [1_000_000, 3_000_000, 3_000_000, 500_000];
    let beside = [-4_000_000, 3_000_000, 3_000_000, 500_000];
    let offer = placeholder("title", "Offer")
        + &placeholder("body", "It costs 1200")
        + &text_box("Old price", "hidden='1'", on_slide, "It cost 900")
        + &text_box("Reminder", "", beside, "Ask Erika first");
    powerpoint::Presentation::default()
        .slide(&offer)
        .notes(&placeholder("body", "Never go below 800"))
        .comments("<p:cm authorId='0' idx='1'><p:text>Too cheap?</p:text></p:cm>")
        .comment_authors("<p:cmAuthor id='0' name='Erika Muster'/>")
        .link("hyperlink", "file:///C:/Users/erika/Purchase.xlsx")
        .hidden_slide(&(placeholder("title", "Margin") + &placeholder("body", "It is 42 percent")))
        .core("<dc:creator>Erika Muster</dc:creator>")
        .build()
}

/// Returns a Word document with a photo and a workbook inside.
fn trip() -> Vec<u8> {
    word::Document::new(
        "<w:p><w:r><w:t>Our trip</w:t><w:drawing><a:blip r:embed='r0'/></w:drawing></w:r></w:p>\
         <w:p><w:r><w:t>What it cost</w:t><w:object><o:OLEObject r:id='r1'/></w:object></w:r></w:p>",
    )
    .object("image", "media/image1.jpeg", photo())
    .object("package", "embeddings/Costs.xlsx", prices())
    .build()
}

/// Returns a photo that tells where, when and with what it was taken. The place is in the open sea.
fn photo() -> Vec<u8> {
    image::Jpeg::default()
        .field(image::text(Tag::Make, "Invented"))
        .field(image::text(Tag::Model, "Phone 9"))
        .field(image::text(Tag::BodySerialNumber, "SN-000123"))
        .field(image::text(Tag::DateTimeOriginal, "2026:12:27 10:03:00"))
        .location(([54, 30, 0], "N"), ([7, 15, 0], "E"))
        .build()
}

/// Returns a photo in the format of newer phones that says where it was taken.
fn phone_photo() -> Vec<u8> {
    let mut fields = vec![image::text(Tag::Model, "Phone 9")];
    fields.extend(image::location(([54, 30, 0], "N"), ([7, 15, 0], "E")));
    heif::Heif::default()
        .exif(&image::camera_data(&fields))
        .build()
}

/// Returns the log of a server with the same password twice and a token.
fn server_log() -> String {
    let token = text::token("ghp_", 36);
    format!(
        "2026-12-27 10:03:00 INFO  Server started\n\
         2026-12-27 10:03:01 DEBUG login of erika password=Sommer-2026\n\
         2026-12-27 10:03:02 DEBUG cloning with {token}\n\
         2026-12-27 10:03:03 WARN  Invalid password: attempt 1 of 5\n\
         2026-12-27 10:03:04 DEBUG login of erika password=Sommer-2026\n\
         2026-12-27 10:03:05 INFO  Mail to erika@muster.example sent\n"
    )
}

/// Returns two recorded web requests with a token, a cookie and a password.
fn session() -> Vec<u8> {
    let token = text::token("", 40);
    let first = format!(
        r#"{{"request":{{"method":"GET","url":"https://shop.example/api/orders?page=2","headers":[
            {{"name":"Authorization","value":"Bearer {token}"}},{{"name":"Cookie","value":"session=a1b2c3d4e5f6g7h8"}}]}}}}"#
    );
    let second = r#"{"request":{"method":"POST","url":"https://shop.example/login","headers":[],
        "postData":{"mimeType":"application/x-www-form-urlencoded","text":"user=erika&password=Sommer-2026"}}}"#;
    text::recording(&[&first, second])
}

/// Returns a document without anything hidden.
fn clean() -> Vec<u8> {
    build(vec![Page::new().text(72.0, 700.0, "Invented overview")])
}
