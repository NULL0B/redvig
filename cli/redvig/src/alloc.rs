//! The allocator on Linux: mimalloc. The one of musl, which a static binary has, takes one lock for all threads. With 18
//! threads the index of symbols of Kubernetes then takes longer than with one, nearly all of it in the kernel.

use std::alloc::{GlobalAlloc, Layout};
use std::ffi::c_void;

use libmimalloc_sys::{mi_free, mi_malloc, mi_malloc_aligned, mi_realloc, mi_realloc_aligned, mi_zalloc, mi_zalloc_aligned};

struct Mimalloc;

#[global_allocator]
static ALLOCATOR: Mimalloc = Mimalloc;

// SAFETY: mimalloc keeps the promises of `GlobalAlloc`: the size and the alignment asked for, or null.
unsafe impl GlobalAlloc for Mimalloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { mi_malloc_aligned(layout.size(), layout.align()).cast() }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        unsafe { mi_zalloc_aligned(layout.size(), layout.align()).cast() }
    }

    unsafe fn dealloc(&self, at: *mut u8, _: Layout) {
        unsafe { mi_free(at.cast()) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe { mi_realloc_aligned(at.cast(), size, layout.align()).cast() }
    }
}

/// The parser does not expect null.
fn some(at: *mut c_void) -> *mut c_void {
    if at.is_null() { std::process::abort() } else { at }
}

unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
    some(unsafe { mi_malloc(size) })
}

unsafe extern "C" fn calloc(count: usize, size: usize) -> *mut c_void {
    some(count.checked_mul(size).map_or(std::ptr::null_mut(), |all| unsafe { mi_zalloc(all) }))
}

unsafe extern "C" fn realloc(at: *mut c_void, size: usize) -> *mut c_void {
    some(unsafe { mi_realloc(at, size) })
}

unsafe extern "C" fn free(at: *mut c_void) {
    unsafe { mi_free(at) }
}

/// The parser is C and has its own way to ask for memory. Call this before the first use of it.
pub fn use_in_c() {
    // SAFETY: nothing of tree-sitter is allocated yet, no other thread runs, and all four belong to one allocator.
    unsafe { tree_sitter::set_allocator(Some(tree_sitter::Allocator { malloc, calloc, realloc, free })) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_is_aligned_and_keeps_its_content() {
        std::thread::scope(|threads| {
            for n in 0..8u8 {
                threads.spawn(move || {
                    for align in [1, 8, 16, 64, 4096] {
                        for size in [1, 24, 1000, 70_000] {
                            let (layout, more) = (Layout::from_size_align(size, align).unwrap(), size * 3);
                            unsafe {
                                let at = ALLOCATOR.alloc_zeroed(layout);
                                assert!((0..size).all(|i| *at.add(i) == 0));
                                at.write_bytes(n + 1, size);
                                let at = ALLOCATOR.realloc(at, layout, more);
                                assert_eq!(at as usize % align, 0);
                                assert!((0..size).all(|i| *at.add(i) == n + 1));
                                ALLOCATOR.dealloc(at, Layout::from_size_align(more, align).unwrap());
                            }
                        }
                    }
                });
            }
        });
    }
}
