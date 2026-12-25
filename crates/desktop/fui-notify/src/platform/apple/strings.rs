//! Objective-C 字符串与 `NSError` 的转换辅助。

#![allow(unsafe_code)] // Objective-C messaging and runtime

use std::ffi::c_void;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

const UTF8: usize = 4;
/// The code and message of an `NSError`.
///
/// # Safety
///
/// `error` is an `NSError`.
pub(super) unsafe fn describe(error: &AnyObject) -> (isize, String) {
    // SAFETY: guaranteed by the caller; the methods return an integer and an NSString.
    unsafe {
        let code: isize = msg_send![error, code];
        let message: Option<Retained<AnyObject>> = msg_send![error, localizedDescription];
        (code, rust_string(message.as_deref()))
    }
}

/// The identifier of a `UNNotification`'s request: the key.
pub(super) fn identifier(notification: &AnyObject) -> String {
    // SAFETY: public UNNotification and UNNotificationRequest methods; the results are a request
    // and an NSString.
    unsafe {
        let request: Option<Retained<AnyObject>> = msg_send![notification, request];
        let Some(request) = request else {
            return String::new();
        };
        let key: Option<Retained<AnyObject>> = msg_send![&*request, identifier];
        rust_string(key.as_deref())
    }
}

pub(super) fn ns_string(text: &str) -> Option<Retained<AnyObject>> {
    // SAFETY: the uninitialized `alloc` result is initialized at once; the bytes are valid for the
    // call with the right length; failure returns nil.
    unsafe {
        let string: Allocated<AnyObject> = msg_send![class!(NSString), alloc];
        let bytes = text.as_ptr().cast::<c_void>();
        msg_send![string, initWithBytes: bytes, length: text.len(), encoding: UTF8]
    }
}

/// Copies an `NSString`; nil is empty.
///
/// Reads by length, not up to the first NUL, so that keys come back exactly as sent.
///
/// # Safety
///
/// `string` is nil or an `NSString`.
pub(super) unsafe fn rust_string(string: Option<&AnyObject>) -> String {
    let Some(string) = string else {
        return String::new();
    };
    // SAFETY: guaranteed by the caller; the data object owns `length` bytes at `bytes`, which are
    // copied while it is alive.
    unsafe {
        let data: Option<Retained<AnyObject>> = msg_send![string, dataUsingEncoding: UTF8];
        let Some(data) = data else {
            return String::new();
        };
        let length: usize = msg_send![&*data, length];
        let bytes: *const c_void = msg_send![&*data, bytes];
        if bytes.is_null() || length == 0 {
            return String::new();
        }
        let bytes = std::slice::from_raw_parts(bytes.cast::<u8>(), length);
        String::from_utf8_lossy(bytes).into_owned()
    }
}
