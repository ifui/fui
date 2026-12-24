# FUI patch to windows-core 0.62.2

Upstream: `windows-core` 0.62.2, MIT OR Apache-2.0 (licenses kept beside this file).

`src/imp/bindings.rs` and `src/imp/marshaler.rs`: link `CoTaskMemAlloc`,
`CoTaskMemFree` and `CoCreateFreeThreadedMarshaler` from `ole32.dll` instead of
`combase.dll`. These COM functions are exported by `ole32.dll` on Windows 7 and are
still exported there on later Windows; `combase.dll` is not part of a stock
Windows 7 installation. Other COM/WinRT bindings are left unchanged.

FUI also gates an experimental `fui` `win7-compat` feature. On the nightly
`x86_64-win7-windows-msvc` target, `platform/windows/win7_compat.rs` supplies
`CoTaskMemFree` and `CoCreateFreeThreadedMarshaler` by resolving them from
`ole32.dll`; this overrides the remaining static references from `windows` and
the original `windows-core` binding. The patched bindings here make that
override possible without also importing a second copy from `combase.dll`.

Status: the experimental probe imports no `combase.dll` and no Windows 8+
`GetPointerType`, and opens its window on Windows 11. It has not been run on a
Windows 7 machine, so this is not a claim that Windows 7 is validated.
