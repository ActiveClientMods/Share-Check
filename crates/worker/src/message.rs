//! How the path of a file gets to the worker.

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

/// Returns `path` as bytes. Windows allows names that are no valid text, so it isn't sent as text.
pub fn encode_path(path: &Path) -> Vec<u8> {
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Returns the path in `bytes`, or `None` when they are empty or cut off.
pub fn decode_path(bytes: &[u8]) -> Option<PathBuf> {
    let (units, rest) = bytes.as_chunks();
    if units.is_empty() || !rest.is_empty() {
        return None;
    }
    let units: Vec<u16> = units.iter().copied().map(u16::from_le_bytes).collect();
    Some(OsString::from_wide(&units).into())
}

#[cfg(test)]
mod tests {
    //! Tests that every path arrives as it was sent.

    use super::*;

    /// A path that Windows allows although it is no valid text.
    mod given_a_path_that_is_no_text {
        use super::*;

        #[test]
        fn when_it_is_sent_then_the_same_path_arrives() {
            let path = PathBuf::from(OsString::from_wide(&[0x00FC, 0xD800, 0x0061]));

            assert_eq!(decode_path(&encode_path(&path)), Some(path));
        }
    }

    /// What arrives when the app ends too early.
    mod given_no_whole_path {
        use super::*;

        #[test]
        fn when_it_arrives_then_there_is_no_path() {
            assert_eq!(decode_path(&[]), None);
            assert_eq!(decode_path(&[0x61, 0x00, 0x62]), None);
        }
    }
}
