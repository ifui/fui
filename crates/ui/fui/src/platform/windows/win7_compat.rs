//! Windows 7 compatibility for COM entry points that the `windows` ecosystem links to
//! `combase.dll`, which Windows 7 does not have.
//!
//! The generated bindings in `windows` and `windows-core` refer to these functions as
//! ordinary imports, so merely avoiding them in FUI does not remove them from the
//! executable: LTO still resolves symbols in dependency code. On Windows 7 both
//! functions live in `ole32.dll`; resolving them there at run time keeps `combase.dll`
//! out of the import table. These definitions deliberately take the imported names over
//! the generated thunks. This feature is opt-in: it is only used by the nightly,
//! statically linked Windows 7 probe build, where the linker prefers these definitions.

use core::ffi::c_void;
use std::sync::OnceLock;

use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

type CoTaskMemFreeFn = unsafe extern "system" fn(*const c_void);
type CoCreateFreeThreadedMarshalerFn =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;

fn ole32_export<F: Copy>(name: &core::ffi::CStr) -> Option<F> {
    const OLE32: [u16; 10] = [
        b'o' as u16,
        b'l' as u16,
        b'e' as u16,
        b'3' as u16,
        b'2' as u16,
        b'.' as u16,
        b'd' as u16,
        b'l' as u16,
        b'l' as u16,
        0,
    ];
    // SAFETY: `OLE32` is NUL-terminated; `LoadLibraryW` returns a borrowed module
    // handle, and `GetProcAddress` returns an address with the named export's ABI.
    unsafe {
        let module = LoadLibraryW(OLE32.as_ptr());
        if module.is_null() {
            return None;
        }
        let address = GetProcAddress(module, name.as_ptr().cast())?;
        Some(std::mem::transmute_copy(&address))
    }
}

/// Keeps the wrapper definitions in the executable: the rlib is an archive, so an
/// unreferenced member would never reach the linker.
pub(super) fn install() {
    core::hint::black_box((
        co_task_mem_free as *const () as usize,
        co_create_free_threaded_marshaler as *const () as usize,
    ));
}

/// The COM allocator functions are exported by `ole32.dll` on Windows 7.
#[unsafe(export_name = "CoTaskMemFree")]
pub unsafe extern "system" fn co_task_mem_free(pv: *const c_void) {
    static FUNCTION: OnceLock<Option<CoTaskMemFreeFn>> = OnceLock::new();
    if let Some(function) = *FUNCTION.get_or_init(|| ole32_export(c"CoTaskMemFree")) {
        // SAFETY: the caller passes a pointer allocated by the COM task allocator.
        unsafe { function(pv) };
    }
}

/// `windows-core` uses this while marshaling COM delegates; it predates Windows 8.
#[unsafe(export_name = "CoCreateFreeThreadedMarshaler")]
pub unsafe extern "system" fn co_create_free_threaded_marshaler(
    outer: *mut c_void,
    marshaler: *mut *mut c_void,
) -> i32 {
    static FUNCTION: OnceLock<Option<CoCreateFreeThreadedMarshalerFn>> = OnceLock::new();
    if let Some(function) = *FUNCTION.get_or_init(|| ole32_export(c"CoCreateFreeThreadedMarshaler"))
    {
        // SAFETY: the caller provides the two out-pointers required by the COM API.
        unsafe { function(outer, marshaler) }
    } else {
        // E_NOINTERFACE
        -2_147_467_262
    }
}
