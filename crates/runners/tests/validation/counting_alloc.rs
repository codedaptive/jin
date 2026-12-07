// GlobalAlloc requires unsafe calls to the system allocator; counting uses allocation-free thread-local cells.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

pub struct CountingAlloc;

#[derive(Clone, Copy, Default)]
pub(super) struct Counts {
    pub(super) enabled: bool,
    pub(super) current: usize,
    pub(super) peak: usize,
}

thread_local! {
    pub(super) static COUNTS: Cell<Counts> = const { Cell::new(Counts { enabled: false, current: 0, peak: 0 }) };
}

fn update(added: usize, removed: usize) {
    let _ = COUNTS.try_with(|cell| {
        let mut counts = cell.get();
        if counts.enabled {
            counts.current = counts.current.saturating_sub(removed).saturating_add(added);
            counts.peak = counts.peak.max(counts.current);
            cell.set(counts);
        }
    });
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            update(layout.size(), 0);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        update(0, layout.size());
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            if new_size >= layout.size() {
                update(new_size - layout.size(), 0);
            } else {
                update(0, layout.size() - new_size);
            }
        }
        new_ptr
    }
}

