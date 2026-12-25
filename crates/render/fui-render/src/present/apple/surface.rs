//! Apple 平台的 IOSurface 表面封装：分配、可清除状态切换与占用检测。

use super::*;

pub(super) struct Surface {
    pub(super) surface: CFRetained<IOSurfaceRef>,
    /// Pixels per row; alignment may pad beyond the width.
    pub(super) stride: usize,
    pub(super) purgeable: bool,
    /// Frame serial last drawn; 0 means never.
    pub(super) drawn: u64,
}

impl Surface {
    /// `None` if the system cannot allocate it.
    pub(super) fn new(width: u32, height: u32) -> Option<Self> {
        let values =
            [width as i32, height as i32, 4, PIXEL_FORMAT_BGRA as i32].map(CFNumber::new_i32);
        // SAFETY: constant strings exported by IOSurface.framework, valid for the whole process.
        let keys: [&CFString; 4] = unsafe {
            [
                kIOSurfaceWidth,
                kIOSurfaceHeight,
                kIOSurfaceBytesPerElement,
                kIOSurfacePixelFormat,
            ]
        };
        let values: [&CFType; 4] = [&values[0], &values[1], &values[2], &values[3]];
        let properties = CFDictionary::from_slices(&keys, &values);
        // SAFETY: `CFString` keys and `CFNumber` values give width, height, element size and
        // pixel format, as `IOSurfaceCreate` requires. The dictionary outlives the call.
        let surface = unsafe { IOSurfaceRef::new(properties.as_opaque()) }?;
        // Tag as sRGB, or wide-gamut displays oversaturate it.

        // SAFETY: both are framework constant `CFString`s, as `IOSurfaceSetValue` requires.
        unsafe { surface.set_value(kIOSurfaceColorSpace, kCGColorSpaceSRGB) };
        let stride = surface.bytes_per_row() / 4;
        Some(Self {
            surface,
            stride,
            purgeable: false,
            drawn: 0,
        })
    }

    /// Returns whether the content was lost when becoming non-purgeable.
    pub(super) fn set_purgeable(&mut self, purgeable: bool) -> bool {
        if self.purgeable == purgeable {
            return false;
        }
        let state = if purgeable {
            IOSurfacePurgeabilityState::PurgeableVolatile
        } else {
            IOSurfacePurgeabilityState::PurgeableNonVolatile
        };
        let mut old = 0u32;
        // SAFETY: the surface is valid, and `old` points to a `u32` used only during the call.
        unsafe { self.surface.set_purgeable(state.0, &mut old) };
        self.purgeable = purgeable;
        !purgeable && old == IOSurfacePurgeabilityState::PurgeableEmpty.0
    }

    pub(super) fn in_use(&self) -> bool {
        self.surface.is_in_use()
    }
}
