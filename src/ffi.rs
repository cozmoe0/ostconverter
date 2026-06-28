//! Minimal FFI declarations for the subset of libpff used by this tool.
//!
//! libpff convention: functions return `1` on success, `0` when the value is
//! not available, and `-1` on error. Errors are returned through a
//! `libpff_error_t **` out-parameter which must be freed.
#![allow(non_camel_case_types)]

use std::os::raw::{c_char, c_int};

pub type libpff_file_t = std::ffi::c_void;
pub type libpff_item_t = std::ffi::c_void;
pub type libpff_error_t = std::ffi::c_void;

pub const LIBPFF_OPEN_READ: c_int = 1;

/// MAPI entry type for the RFC822 transport (internet) headers (PR_TRANSPORT_MESSAGE_HEADERS).
pub const LIBPFF_ENTRY_TYPE_MESSAGE_TRANSPORT_HEADERS: u32 = 0x007d;

extern "C" {
    // --- file lifecycle ---
    pub fn libpff_file_initialize(file: *mut *mut libpff_file_t, error: *mut *mut libpff_error_t) -> c_int;
    pub fn libpff_file_free(file: *mut *mut libpff_file_t, error: *mut *mut libpff_error_t) -> c_int;
    pub fn libpff_file_open(
        file: *mut libpff_file_t,
        filename: *const c_char,
        access_flags: c_int,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_file_close(file: *mut libpff_file_t, error: *mut *mut libpff_error_t) -> c_int;
    // Sets the codepage used to interpret PT_STRING8 (ASCII) values. Without
    // this, `get_plain_text_body` reports "not available" for messages whose
    // body is stored as a codepage string, so bodies come out empty.
    pub fn libpff_file_set_ascii_codepage(
        file: *mut libpff_file_t,
        ascii_codepage: c_int,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_file_get_root_folder(
        file: *mut libpff_file_t,
        root_folder: *mut *mut libpff_item_t,
        error: *mut *mut libpff_error_t,
    ) -> c_int;

    // --- item lifecycle ---
    pub fn libpff_item_free(item: *mut *mut libpff_item_t, error: *mut *mut libpff_error_t) -> c_int;

    // --- folder traversal ---
    pub fn libpff_folder_get_utf8_name_size(
        folder: *mut libpff_item_t,
        utf8_string_size: *mut usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_folder_get_utf8_name(
        folder: *mut libpff_item_t,
        utf8_string: *mut u8,
        utf8_string_size: usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_folder_get_number_of_sub_folders(
        folder: *mut libpff_item_t,
        number_of_sub_folders: *mut c_int,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_folder_get_sub_folder(
        folder: *mut libpff_item_t,
        sub_folder_index: c_int,
        sub_folder: *mut *mut libpff_item_t,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_folder_get_number_of_sub_messages(
        folder: *mut libpff_item_t,
        number_of_sub_messages: *mut c_int,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_folder_get_sub_message(
        folder: *mut libpff_item_t,
        sub_message_index: c_int,
        sub_message: *mut *mut libpff_item_t,
        error: *mut *mut libpff_error_t,
    ) -> c_int;

    // --- message content ---
    // NB: `libpff_message_get_utf8_transport_headers` is only a convenience
    // *macro* in libpff.h (it expands to the generic entry-value accessor with
    // entry type 0x007d), so it has no exported symbol. Call the real function
    // directly with LIBPFF_ENTRY_TYPE_MESSAGE_TRANSPORT_HEADERS.
    pub fn libpff_message_get_entry_value_utf8_string_size(
        message: *mut libpff_item_t,
        entry_type: u32,
        utf8_string_size: *mut usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_message_get_entry_value_utf8_string(
        message: *mut libpff_item_t,
        entry_type: u32,
        utf8_string: *mut u8,
        utf8_string_size: usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_message_get_plain_text_body_size(
        message: *mut libpff_item_t,
        utf8_string_size: *mut usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_message_get_plain_text_body(
        message: *mut libpff_item_t,
        utf8_string: *mut u8,
        utf8_string_size: usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_message_get_html_body_size(
        message: *mut libpff_item_t,
        utf8_string_size: *mut usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_message_get_html_body(
        message: *mut libpff_item_t,
        utf8_string: *mut u8,
        utf8_string_size: usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    // RTF body (decompressed; libpff returns it as UTF-8). Many Outlook/Exchange
    // messages store the body only as compressed RTF, with no plain/HTML entry.
    pub fn libpff_message_get_rtf_body_size(
        message: *mut libpff_item_t,
        size: *mut usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_message_get_rtf_body(
        message: *mut libpff_item_t,
        message_body: *mut u8,
        size: usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;

    // --- error handling ---
    pub fn libpff_error_free(error: *mut *mut libpff_error_t);
    pub fn libpff_error_sprint(
        error: *mut libpff_error_t,
        string: *mut c_char,
        size: usize,
    ) -> c_int;
}
