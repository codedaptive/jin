//! Hashing a 65 MiB file through `blob_id_from_reader` takes under 1 MiB of extra heap (threshold: Orc-Jin #5339,
//! for creator #5336). The counting allocator is global and counts only the test's thread while armed. The heap tests
//! in `proof_memory`, `directory_memory`, `store_memory` and `log_memory` arm it too; V-1 and V-2 never arm it, so
//! what they assert is unchanged. Each allocator method passes the call to `System` unchanged and records it: `dealloc`
//! records before it frees, the others after. Every allocation V-1 and V-2 make still goes through the thread-local
//! `ARMED` check; its cost is inside V-1's measured median of 134.8 ms over 5 runs with this allocator in the binary
//! (receipt 143f47265f40a991, `receipts-validation`), against V-1's 436 ms threshold, at load averages 29 to 49.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fs::File;
use std::io::Write;

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static LIVE: Cell<usize> = const { Cell::new(0) };
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

struct CountingAllocator;

fn record(removed: usize, added: usize) {
    let _ = ARMED.try_with(|armed| {
        if armed.get() {
            let _ = LIVE.try_with(|live| {
                let next = live.get().saturating_sub(removed).saturating_add(added);
                live.set(next);
                let _ = PEAK.try_with(|peak| peak.set(peak.get().max(next)));
            });
        }
    });
}

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            record(0, layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            record(0, layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record(layout.size(), 0);
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            record(layout.size(), new_size);
        }
        new_ptr
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

pub(crate) fn extra_heap<T>(f: impl FnOnce() -> T) -> (T, usize) {
    LIVE.with(|live| live.set(0));
    PEAK.with(|peak| peak.set(0));
    ARMED.with(|armed| armed.set(true));
    let result = f();
    ARMED.with(|armed| armed.set(false));
    (result, PEAK.with(Cell::get))
}

#[test]
fn large_file_blob_id_uses_less_than_one_mib_extra_heap() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("blob");
    let mut output = File::create(&path).unwrap();
    let buffer = [b'a'; 64 * 1024];
    for _ in 0..(65 * 1024 / 64) {
        output.write_all(&buffer).unwrap();
    }
    drop(output);
    let mut file = File::open(path).unwrap();
    let len = file.metadata().unwrap().len();
    assert_eq!(len, 68_157_440);

    let (result, peak) = extra_heap(|| receipts::blob_id_from_reader(&mut file, len));

    println!("extra heap: {peak} bytes");
    assert_eq!(result.unwrap(), "7a69189767d39f9a3e95d685268f53a415b5a7b9");
    assert!(peak < 1_048_576, "extra heap: {peak} bytes");
}
