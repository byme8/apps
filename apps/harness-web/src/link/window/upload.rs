use tauri::http::HeaderMap;
use tauri::ipc::{InvokeBody, Request};
use tauri::{State, WebviewWindow};

use super::{Desk, name_of};
use crate::desk::Note;
use crate::store::images::MOST_READ;
use crate::thread::ThreadId;

const THREAD: &str = "x-thread";
const NUMBER: &str = "x-number";
const NOT_RAW: &str = "The web view did not hand over its bytes.";
const UNNAMED: &str = "It is not said which message it belongs to.";
const TOO_LONG: &str = "It is too large.";
const ENDED: &str = "Harness is quitting.";

fn number<Number: std::str::FromStr>(headers: &HeaderMap, name: &str) -> Option<Number> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

fn taken(body: &InvokeBody, headers: &HeaderMap) -> Result<(ThreadId, u32, Vec<u8>), &'static str> {
    let InvokeBody::Raw(bytes) = body else {
        return Err(NOT_RAW);
    };
    let thread = number(headers, THREAD).map(ThreadId);
    let (thread, number) = thread.zip(number(headers, NUMBER)).ok_or(UNNAMED)?;
    if bytes.len() > MOST_READ {
        return Err(TOO_LONG);
    }
    Ok((thread, number, bytes.clone()))
}

#[tauri::command]
pub fn upload(
    request: Request<'_>,
    window: WebviewWindow,
    desk: State<Desk>,
) -> Result<(), &'static str> {
    let (thread, number, bytes) = taken(request.body(), request.headers())?;
    let window = name_of(&window).ok_or(UNNAMED)?;
    let note = Note::Bytes {
        window,
        thread,
        number,
        bytes,
    };
    desk.send(note).map_err(|_| ENDED)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(named: &[(&'static str, &'static str)]) -> HeaderMap {
        let pair = |&(name, value): &(&'static str, &str)| {
            (
                name.parse().expect("a name"),
                value.parse().expect("a value"),
            )
        };
        named.iter().map(pair).collect()
    }

    #[test]
    fn the_bytes_come_with_their_thread_and_number() {
        let named = headers(&[(THREAD, "18446744073709551615"), (NUMBER, "7")]);
        let raw = InvokeBody::Raw(vec![0, 255]);
        let expected = (ThreadId(u64::MAX), 7, vec![0, 255]);
        assert_eq!(taken(&raw, &named), Ok(expected));

        let as_json = InvokeBody::Json(vec![0, 255].into());
        assert_eq!(taken(&as_json, &named), Err(NOT_RAW));
        for odd in [&[(THREAD, "1")][..], &[(THREAD, "one"), (NUMBER, "7")]] {
            assert_eq!(taken(&raw, &headers(odd)), Err(UNNAMED));
        }
    }

    #[test]
    fn nothing_longer_than_a_picture_may_be_is_taken() {
        let named = headers(&[(THREAD, "1"), (NUMBER, "1")]);
        let longest = InvokeBody::Raw(vec![0; MOST_READ]);
        assert!(taken(&longest, &named).is_ok());
        let longer = InvokeBody::Raw(vec![0; MOST_READ + 1]);
        assert_eq!(taken(&longer, &named), Err(TOO_LONG));
    }
}
