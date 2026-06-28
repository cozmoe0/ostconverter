//! Safe wrappers over the raw libpff FFI.

use crate::ffi;
use std::ffi::CString;
use std::os::raw::c_char;
use std::ptr;

/// Error carrying a libpff-formatted message where available.
#[derive(Debug)]
pub struct PffError(pub String);

impl std::fmt::Display for PffError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "libpff: {}", self.0)
    }
}
impl std::error::Error for PffError {}

/// Pull a human-readable string out of a libpff error and free it.
unsafe fn take_error(err: *mut *mut ffi::libpff_error_t, ctx: &str) -> PffError {
    let mut msg = ctx.to_string();
    if !(*err).is_null() {
        let mut buf = vec![0i8; 512];
        let rc = ffi::libpff_error_sprint(*err, buf.as_mut_ptr() as *mut c_char, buf.len());
        if rc > 0 {
            let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
            msg = format!("{ctx}: {}", String::from_utf8_lossy(&bytes));
        }
        ffi::libpff_error_free(err);
    }
    PffError(msg)
}

/// An opened OST/PST file. Owns the underlying libpff handle.
pub struct PffFile {
    handle: *mut ffi::libpff_file_t,
}

impl PffFile {
    pub fn open(path: &str) -> Result<Self, PffError> {
        unsafe {
            let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
            let mut handle: *mut ffi::libpff_file_t = ptr::null_mut();
            if ffi::libpff_file_initialize(&mut handle, &mut err) != 1 {
                return Err(take_error(&mut err, "file_initialize"));
            }
            let c_path = CString::new(path).map_err(|_| PffError("path contains NUL".into()))?;
            if ffi::libpff_file_open(handle, c_path.as_ptr(), ffi::LIBPFF_OPEN_READ, &mut err) != 1 {
                let e = take_error(&mut err, "file_open");
                ffi::libpff_file_free(&mut handle, ptr::null_mut());
                return Err(e);
            }
            // Required so codepage-string (PT_STRING8) bodies are decodable;
            // otherwise plain-text bodies come back as "not available". 1252
            // (Windows-1252) is the common default for Outlook stores.
            let mut cp_err: *mut ffi::libpff_error_t = ptr::null_mut();
            if ffi::libpff_file_set_ascii_codepage(handle, 1252, &mut cp_err) != 1 && !cp_err.is_null() {
                ffi::libpff_error_free(&mut cp_err);
            }
            Ok(PffFile { handle })
        }
    }

    pub fn root_folder(&self) -> Result<Item, PffError> {
        unsafe {
            let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
            let mut item: *mut ffi::libpff_item_t = ptr::null_mut();
            if ffi::libpff_file_get_root_folder(self.handle, &mut item, &mut err) != 1 {
                return Err(take_error(&mut err, "get_root_folder"));
            }
            Ok(Item { handle: item })
        }
    }
}

impl Drop for PffFile {
    fn drop(&mut self) {
        unsafe {
            ffi::libpff_file_close(self.handle, ptr::null_mut());
            ffi::libpff_file_free(&mut self.handle, ptr::null_mut());
        }
    }
}

/// A libpff item (folder or message).
pub struct Item {
    handle: *mut ffi::libpff_item_t,
}

/// Helper for the size+buffer two-call string pattern libpff uses.
/// Returns None when the value is not available (rc == 0).
unsafe fn get_utf8(
    item: *mut ffi::libpff_item_t,
    size_fn: unsafe extern "C" fn(*mut ffi::libpff_item_t, *mut usize, *mut *mut ffi::libpff_error_t) -> i32,
    get_fn: unsafe extern "C" fn(*mut ffi::libpff_item_t, *mut u8, usize, *mut *mut ffi::libpff_error_t) -> i32,
    ctx: &str,
) -> Result<Option<String>, PffError> {
    let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
    let mut size: usize = 0;
    let rc = size_fn(item, &mut size, &mut err);
    if rc == 0 || size == 0 {
        if !err.is_null() {
            ffi::libpff_error_free(&mut err);
        }
        return Ok(None);
    }
    if rc != 1 {
        return Err(take_error(&mut err, ctx));
    }
    let mut buf = vec![0u8; size];
    if get_fn(item, buf.as_mut_ptr(), size, &mut err) != 1 {
        return Err(take_error(&mut err, ctx));
    }
    // libpff includes a trailing NUL in the reported size; trim it.
    if buf.last() == Some(&0) {
        buf.pop();
    }
    Ok(Some(String::from_utf8_lossy(&buf).into_owned()))
}

impl Item {
    pub fn name(&self) -> Result<Option<String>, PffError> {
        unsafe {
            get_utf8(
                self.handle,
                ffi::libpff_folder_get_utf8_name_size,
                ffi::libpff_folder_get_utf8_name,
                "folder_name",
            )
        }
    }

    pub fn num_sub_folders(&self) -> Result<i32, PffError> {
        unsafe {
            let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
            let mut n: i32 = 0;
            if ffi::libpff_folder_get_number_of_sub_folders(self.handle, &mut n, &mut err) != 1 {
                return Err(take_error(&mut err, "number_of_sub_folders"));
            }
            Ok(n)
        }
    }

    pub fn sub_folder(&self, index: i32) -> Result<Item, PffError> {
        unsafe {
            let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
            let mut item: *mut ffi::libpff_item_t = ptr::null_mut();
            if ffi::libpff_folder_get_sub_folder(self.handle, index, &mut item, &mut err) != 1 {
                return Err(take_error(&mut err, "get_sub_folder"));
            }
            Ok(Item { handle: item })
        }
    }

    pub fn num_sub_messages(&self) -> Result<i32, PffError> {
        unsafe {
            let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
            let mut n: i32 = 0;
            if ffi::libpff_folder_get_number_of_sub_messages(self.handle, &mut n, &mut err) != 1 {
                return Err(take_error(&mut err, "number_of_sub_messages"));
            }
            Ok(n)
        }
    }

    pub fn sub_message(&self, index: i32) -> Result<Item, PffError> {
        unsafe {
            let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
            let mut item: *mut ffi::libpff_item_t = ptr::null_mut();
            if ffi::libpff_folder_get_sub_message(self.handle, index, &mut item, &mut err) != 1 {
                return Err(take_error(&mut err, "get_sub_message"));
            }
            Ok(Item { handle: item })
        }
    }

    pub fn transport_headers(&self) -> Result<Option<String>, PffError> {
        // Transport headers come from the generic entry-value accessor (the
        // dedicated getter is only a header macro), so the size/get calls take
        // the entry type and can't reuse `get_utf8`.
        unsafe {
            let item = self.handle;
            let ty = ffi::LIBPFF_ENTRY_TYPE_MESSAGE_TRANSPORT_HEADERS;
            let mut err: *mut ffi::libpff_error_t = ptr::null_mut();
            let mut size: usize = 0;
            let rc = ffi::libpff_message_get_entry_value_utf8_string_size(item, ty, &mut size, &mut err);
            if rc == 0 || size == 0 {
                if !err.is_null() {
                    ffi::libpff_error_free(&mut err);
                }
                return Ok(None);
            }
            if rc != 1 {
                return Err(take_error(&mut err, "transport_headers_size"));
            }
            let mut buf = vec![0u8; size];
            if ffi::libpff_message_get_entry_value_utf8_string(item, ty, buf.as_mut_ptr(), size, &mut err) != 1 {
                return Err(take_error(&mut err, "transport_headers"));
            }
            if buf.last() == Some(&0) {
                buf.pop();
            }
            Ok(Some(String::from_utf8_lossy(&buf).into_owned()))
        }
    }

    pub fn plain_text_body(&self) -> Result<Option<String>, PffError> {
        unsafe {
            get_utf8(
                self.handle,
                ffi::libpff_message_get_plain_text_body_size,
                ffi::libpff_message_get_plain_text_body,
                "plain_text_body",
            )
        }
    }

    pub fn html_body(&self) -> Result<Option<String>, PffError> {
        unsafe {
            get_utf8(
                self.handle,
                ffi::libpff_message_get_html_body_size,
                ffi::libpff_message_get_html_body,
                "html_body",
            )
        }
    }

    pub fn rtf_body(&self) -> Result<Option<String>, PffError> {
        unsafe {
            get_utf8(
                self.handle,
                ffi::libpff_message_get_rtf_body_size,
                ffi::libpff_message_get_rtf_body,
                "rtf_body",
            )
        }
    }
}

impl Drop for Item {
    fn drop(&mut self) {
        unsafe {
            ffi::libpff_item_free(&mut self.handle, ptr::null_mut());
        }
    }
}