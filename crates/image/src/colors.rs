//! The fixed colors images are drawn with. Colors that come from a core live
//! in `gbcli-view`; only the chrome and the DMG grays are here.

/// DMG shades 0 (lightest) to 3 as gray: SameBoy's `GB_PALETTE_GREY`, and the
/// grays the corpus judge compares against.
pub const DMG_GRAYS: [u32; 4] = [0xFF_FF_FF, 0xAA_AA_AA, 0x55_55_55, 0x00_00_00];
/// The viewport rectangle on a tilemap.
pub const VIEWPORT: u32 = 0xFF_00_00;
/// Color 0 of an object, which the PPU never draws.
pub const TRANSPARENT: u32 = 0xFF_00_FF;
/// Between the cells of a sheet or an OAM view.
pub const GAP: u32 = 0x30_30_60;
/// A pixel that differs between two frames.
pub const CHANGED: u32 = 0xFF_00_00;
