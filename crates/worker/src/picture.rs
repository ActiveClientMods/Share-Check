//! How the picture of a page gets from the worker to the app.
//!
//! The first byte says what follows. A picture is sent as it is, as text would make it much larger.

use checks::{CheckError, FailureKind};

/// The first byte when a picture follows.
const DRAWN: u8 = 1;

/// The first byte when the reason follows why there is no picture.
const FAILED: u8 = 0;

/// Returns the bytes for a picture, or for the reason why there is none.
pub fn encode_picture(result: Result<Vec<u8>, CheckError>) -> serde_json::Result<Vec<u8>> {
    let (kind, content) = match result {
        Ok(picture) => (DRAWN, picture),
        Err(cause) => (FAILED, serde_json::to_vec(&cause.kind())?),
    };
    let mut answer = vec![kind];
    answer.extend(content);
    Ok(answer)
}

/// Returns the picture in `answer`, or the reason why there is none.
///
/// # Errors
///
/// Fails when the answer is none that [`encode_picture`] makes.
pub fn decode_picture(mut answer: Vec<u8>) -> serde_json::Result<Result<Vec<u8>, FailureKind>> {
    if answer.first() == Some(&DRAWN) {
        answer.remove(0);
        return Ok(Ok(answer));
    }
    let reason = answer.strip_prefix(&[FAILED]).unwrap_or(&answer);
    Ok(Err(serde_json::from_slice(reason)?))
}
