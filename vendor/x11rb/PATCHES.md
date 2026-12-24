# Vendored x11rb 0.13.2

Source: crates.io `x11rb` 0.13.2 (upstream https://github.com/psychon/x11rb), copied from the
registry source snapshot. The crate's own `LICENSE-APACHE` and `LICENSE-MIT` are kept unchanged.

## Local change

`src/xcb_ffi/raw_ffi/ffi.rs`: when the `dl-libxcb` feature is enabled, `xcb_send_request_with_fds64`
is loaded optionally instead of being required for the library to open. The upstream
`XCBConnection` only calls that function for requests that carry file descriptors; requests
without descriptors use `xcb_send_request64`, which older libxcb releases already provide. An
attempt to send descriptors against a library without the symbol now reports a clear panic
instead of preventing all X11 use from loading.

No other upstream source files are modified. `Cargo.lock` and `.cargo-ok` from the registry copy
were omitted.
