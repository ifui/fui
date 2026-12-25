//! Anonymous memory files without the glibc `memfd_create` wrapper.
//!
//! The wrapper is only exported by glibc 2.27+, while the syscall itself exists since
//! Linux 3.17. Calling it through `libc::syscall` keeps binaries usable on older
//! distributions (such as glibc 2.23) whose kernels still provide the syscall.

#![allow(unsafe_code)]

use std::ffi::CStr;
use std::fs::File;
use std::os::fd::FromRawFd;

/// Creates an anonymous memory file with `flags`, or `None` if the kernel rejects the call.
pub(super) fn create(name: &CStr, flags: libc::c_uint) -> Option<File> {
    // SAFETY: `name` is a valid NUL-terminated string and `SYS_memfd_create` takes a name
    // pointer followed by the flags word; the return value is a new file descriptor or -1.
    let fd = unsafe { libc::syscall(libc::SYS_memfd_create, name.as_ptr(), flags) };
    let fd = i32::try_from(fd).ok().filter(|fd| *fd >= 0)?;
    // SAFETY: the syscall returned a fresh descriptor and ownership moves into `File`.
    Some(unsafe { File::from_raw_fd(fd) })
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Seek};

    use super::create;

    #[test]
    fn creates_a_sealable_private_file() {
        let mut file = create(
            c"fui-test-memfd",
            libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING,
        )
        .expect("kernel supports memfd_create");
        file.set_len(4096).expect("sizing a memory file");
        assert_eq!(file.metadata().expect("metadata").len(), 4096);

        let mut bytes = Vec::new();
        file.rewind().expect("rewind");
        file.read_to_end(&mut bytes).expect("read back");
        assert_eq!(bytes, vec![0; 4096]);
    }
}
