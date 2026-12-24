# FUI patch to windows-core 0.62.2

Upstream: `windows-core` 0.62.2, MIT OR Apache-2.0 (licenses kept beside this file).

`src/imp/bindings.rs` and `src/imp/marshaler.rs`: for the custom
`target_vendor = "win7"` target, link `CoTaskMemAlloc`, `CoTaskMemFree` and
`CoCreateFreeThreadedMarshaler` from `ole32.dll` instead of `combase.dll`.
These COM functions are exported by `ole32.dll` on Windows 7 and are still exported
there on later Windows; `combase.dll` is not part of a stock Windows 7 installation.
All other targets keep the upstream `combase.dll` bindings, so enabling all features
on a normal Windows target cannot collide with the `windows` crate's own imports.
Other COM/WinRT bindings are left unchanged.

`src/imp/weak_ref_count.rs`: keep the existing `fetch_update` calls and allow the
deprecation warning on the three affected methods. Newer Rust releases renamed
this method to `try_update`, which is not available on the workspace's Rust 1.89
minimum toolchain; without the local allowance, `-D warnings` builds fail.

FUI also gates an experimental `fui` `win7-compat` feature. Only when its compiled
target has `target_vendor = "win7"` (the nightly `x86_64-win7-windows-msvc` target)
does `platform/windows/win7_compat.rs` supply `CoTaskMemFree` and
`CoCreateFreeThreadedMarshaler` by resolving them from `ole32.dll`; this overrides
the remaining static references from `windows` and the `windows-core` binding.
Normal Windows targets never compile these replacements, even with `--all-features`.
The patched bindings here make that override possible without also importing a
second copy from `combase.dll`.

Status: the experimental probe imports no `combase.dll` and no Windows 8+
`GetPointerType`, and opens its window on Windows 11. On 2026-12-24 the
maintainer reported that the spike package built from source commit `9b3935d`
runs on a Windows 7 x64 machine. The feedback confirms that the import barrier
was crossed, not that every input-method, clipboard, drag-and-drop or dialog
path has been checked; see `docs/progress.md` in the FUI repository.
