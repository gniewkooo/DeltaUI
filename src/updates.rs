use crate::win::{wide, PostMessageW, H};
use std::ptr::{null, null_mut};

const HOST: &str = "github.com";
const LATEST_PATH: &str = "/gniewkooo/DeltaUI/releases/latest";
const TAG_URL: &str = "https://github.com/gniewkooo/DeltaUI/releases/tag/v";
pub const RESULT_MESSAGE: u32 = 0x8002;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Checking,
    Current,
    Available,
    Failed,
}

impl Status {
    pub fn from_message(result: usize) -> Self {
        match result {
            1 => Self::Current,
            2 => Self::Available,
            _ => Self::Failed,
        }
    }
}

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access: u32,
        proxy: *const u16,
        bypass: *const u16,
        flags: u32,
    ) -> H;
    fn WinHttpConnect(session: H, server: *const u16, port: u16, reserved: u32) -> H;
    fn WinHttpOpenRequest(
        connection: H,
        method: *const u16,
        path: *const u16,
        version: *const u16,
        referer: *const u16,
        accept_types: *const *const u16,
        flags: u32,
    ) -> H;
    fn WinHttpSetTimeouts(handle: H, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    fn WinHttpSetOption(handle: H, option: u32, value: *const u32, size: u32) -> i32;
    fn WinHttpSendRequest(
        request: H,
        headers: *const u16,
        headers_len: u32,
        body: *const u8,
        body_len: u32,
        total_len: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(request: H, reserved: *mut u8) -> i32;
    fn WinHttpQueryHeaders(
        request: H,
        query: u32,
        name: *const u16,
        buffer: *mut u16,
        buffer_len: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(handle: H) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        window: H,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show: i32,
    ) -> H;
}

struct HttpHandle(H);

impl Drop for HttpHandle {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

fn version(text: &str) -> Option<(u32, u32, u32)> {
    if !text.bytes().all(|c| c.is_ascii_digit() || c == b'.') {
        return None;
    }
    let mut parts = text.split('.');
    let parsed = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(parsed)
}

fn newer_release(location: &str, current: &str) -> Option<bool> {
    let latest = location.strip_prefix(TAG_URL).and_then(version);
    Some(latest? > version(current)?)
}

fn check() -> Option<bool> {
    unsafe {
        // Match GitHub's latest stable release redirect by its full repository URL.
        // Leave the request at the redirect and avoid downloading release content.
        let session = HttpHandle(WinHttpOpen(wide("DeltaUI").as_ptr(), 4, null(), null(), 0));
        if session.0 == 0 || WinHttpSetTimeouts(session.0, 2500, 2500, 2500, 2500) == 0 {
            return None;
        }
        let connection = HttpHandle(WinHttpConnect(session.0, wide(HOST).as_ptr(), 443, 0));
        if connection.0 == 0 {
            return None;
        }
        let request = HttpHandle(WinHttpOpenRequest(
            connection.0,
            wide("HEAD").as_ptr(),
            wide(LATEST_PATH).as_ptr(),
            null(),
            null(),
            null(),
            0x00800000,
        ));
        if request.0 == 0
            || WinHttpSetOption(request.0, 88, &0, 4) == 0 // WINHTTP_OPTION_REDIRECT_POLICY_NEVER
            || WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return None;
        }
        let mut location = [0u16; 256];
        let mut size = std::mem::size_of_val(&location) as u32;
        if WinHttpQueryHeaders(
            request.0,
            33,
            null(),
            location.as_mut_ptr(),
            &mut size,
            null_mut(),
        ) == 0
        {
            return None;
        }
        let length = size as usize / 2;
        String::from_utf16(&location[..length])
            .ok()
            .and_then(|location| {
                newer_release(location.trim_end_matches('\0'), env!("CARGO_PKG_VERSION"))
            })
    }
}

pub fn check_async(window: H) {
    std::thread::spawn(move || {
        let result = match check() {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        };
        unsafe { PostMessageW(window, RESULT_MESSAGE, result, 0) };
    });
}

pub fn open_release(window: H) {
    let url = wide(&format!("https://{HOST}{LATEST_PATH}"));
    unsafe { ShellExecuteW(window, null(), url.as_ptr(), null(), null(), 1) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_newer_stable_release_from_this_repository_is_announced() {
        for (tag, result) in [
            ("1.10.0", Some(true)),
            ("1.9.9", Some(false)),
            ("1.9.8", Some(false)),
            ("2.0.0-beta.1", None),
            ("+2.0.0", None),
            ("2.0", None),
        ] {
            assert_eq!(newer_release(&format!("{TAG_URL}{tag}"), "1.9.9"), result);
        }
        assert_eq!(
            newer_release("https://example.org/releases/tag/v2.0.0", "1.9.9"),
            None
        );
    }

    #[test]
    #[ignore = "Live GitHub HTTPS request"]
    fn latest_release_is_reachable() {
        assert!(check().is_some());
    }
}
