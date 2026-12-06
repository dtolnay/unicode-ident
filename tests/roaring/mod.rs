#![allow(clippy::incompatible_msrv)]

use roaring::RoaringBitmap;

#[allow(
    dead_code,
    clippy::duplicate_mod,
    clippy::redundant_static_lifetimes,
    clippy::unreadable_literal
)]
#[rustfmt::skip]
#[path = "../tables/tables.rs"]
mod tables;

pub fn xid_start_bitmap() -> RoaringBitmap {
    bitmap(tables::XID_START)
}

pub fn xid_continue_bitmap() -> RoaringBitmap {
    bitmap(tables::XID_CONTINUE)
}

fn bitmap(ranges: &[(u32, u32)]) -> RoaringBitmap {
    let mut bitmap = RoaringBitmap::new();
    for &(lo, hi) in ranges {
        bitmap.extend(lo..=hi);
    }
    bitmap
}
