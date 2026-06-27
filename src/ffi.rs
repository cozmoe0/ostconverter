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
    pub fn libpff_message_get_utf8_transport_headers_size(
        message: *mut libpff_item_t,
        utf8_string_size: *mut usize,
        error: *mut *mut libpff_error_t,
    ) -> c_int;
    pub fn libpff_message_get_utf8_transport_headers(
        message: *mut libpff_item_t,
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

    // --- error handling ---
    pub fn libpff_error_free(error: *mut *mut libpff_error_t);
    pub fn libpff_error_sprint(
        error: *mut libpff_error_t,
        string: *mut c_char,
        size: usize,
    ) -> c_int;
}
