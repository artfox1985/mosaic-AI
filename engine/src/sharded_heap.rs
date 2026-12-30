//! Getrennte Windows-Heaps je Faden statt des einen Prozess-Heaps, nur im Bau fuer das Self-Play auf der Grafikkarte.
//!
//! Mit 256 Partie-Faeden auf dem gemeinsamen Heap brach der Durchsatz nach einigen Minuten auf ein Siebtel ein, ohne dass
//! Karte oder Prozessor ausgelastet waren; mit getrennten Heaps nicht (`PREREG_gpu_selfplay_collector.md` par.7).
//!
//! Jeder Faden bekommt reihum einen von `SHARDS` Heaps. Ein Block merkt sich seinen Heap, darf also von jedem Faden
//! freigegeben werden.
use std::alloc::{GlobalAlloc, Layout};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

#[link(name = "kernel32")]
extern "system" {
    fn HeapCreate(options: u32, initial: usize, maximum: usize) -> *mut c_void;
    fn HeapDestroy(heap: *mut c_void) -> i32;
    fn HeapAlloc(heap: *mut c_void, flags: u32, bytes: usize) -> *mut c_void;
    fn HeapReAlloc(heap: *mut c_void, flags: u32, block: *mut c_void, bytes: usize) -> *mut c_void;
    fn HeapFree(heap: *mut c_void, flags: u32, block: *mut c_void) -> i32;
}

const SHARDS: usize = 256;
const HEADER: usize = 16;
static HEAPS: [AtomicPtr<c_void>; SHARDS] = [const { AtomicPtr::new(std::ptr::null_mut()) }; SHARDS];
static NEXT: AtomicUsize = AtomicUsize::new(0);
thread_local!(static MINE: Cell<usize> = const { Cell::new(usize::MAX) });

pub struct ShardedHeap;

fn my_heap() -> *mut c_void {
    let shard = MINE
        .try_with(|m| {
            if m.get() == usize::MAX {
                m.set(NEXT.fetch_add(1, Ordering::Relaxed) % SHARDS);
            }
            m.get()
        })
        .unwrap_or(0);
    let heap = HEAPS[shard].load(Ordering::Acquire);
    if !heap.is_null() {
        return heap;
    }
    let fresh = unsafe { HeapCreate(0, 0, 0) };
    match HEAPS[shard].compare_exchange(std::ptr::null_mut(), fresh, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => fresh,
        Err(other) => {
            unsafe { HeapDestroy(fresh) };
            other
        }
    }
}

// SAFETY: jeder Block kommt aus einem Windows-Heap mit eigener Sperre und traegt davor seinen Heap und seinen Blockanfang
// (je 8 Byte); `dealloc` und `realloc` lesen nur diese beiden Werte. Heaps leben bis zum Prozessende.
unsafe impl GlobalAlloc for ShardedHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let heap = my_heap();
        if heap.is_null() {
            return std::ptr::null_mut();
        }
        let extra = if layout.align() <= 16 { HEADER } else { HEADER + layout.align() };
        let base = HeapAlloc(heap, 0, layout.size() + extra) as *mut u8;
        if base.is_null() {
            return base;
        }
        let offset = if layout.align() <= 16 { HEADER } else { HEADER + base.add(HEADER).align_offset(layout.align()) };
        let user = base.add(offset);
        (user.sub(16) as *mut *mut c_void).write(heap);
        (user.sub(8) as *mut *mut u8).write(base);
        user
    }
    unsafe fn dealloc(&self, user: *mut u8, _layout: Layout) {
        let heap = (user.sub(16) as *mut *mut c_void).read();
        let base = (user.sub(8) as *mut *mut u8).read();
        HeapFree(heap, 0, base.cast());
    }
    unsafe fn realloc(&self, user: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if layout.align() <= 16 {
            let heap = (user.sub(16) as *mut *mut c_void).read();
            let base = (user.sub(8) as *mut *mut u8).read();
            let moved = HeapReAlloc(heap, 0, base.cast(), new_size + HEADER) as *mut u8;
            if moved.is_null() {
                return moved;
            }
            let user = moved.add(HEADER);
            (user.sub(8) as *mut *mut u8).write(moved);
            return user;
        }
        let fresh = self.alloc(Layout::from_size_align_unchecked(new_size, layout.align()));
        if !fresh.is_null() {
            std::ptr::copy_nonoverlapping(user, fresh, layout.size().min(new_size));
            self.dealloc(user, layout);
        }
        fresh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Inhalt und Ausrichtung ueberleben Vergroessern und Verkleinern, auch wenn ein anderer Faden freigibt.
    #[test]
    fn blocks_keep_content_and_alignment_across_threads() {
        for align in [1usize, 8, 16, 32, 64, 4096] {
            for (old, new) in [(1usize, 70_000usize), (70_000, 24), (24, 24)] {
                let layout = Layout::from_size_align(old, align).unwrap();
                let resized = Layout::from_size_align(new, align).unwrap();
                // SAFETY: Bloecke werden mit genau dem Layout benutzt und freigegeben, mit dem sie angefordert sind.
                let address = unsafe {
                    let p = ShardedHeap.alloc(layout);
                    assert!(!p.is_null() && p as usize % align == 0);
                    for i in 0..old {
                        p.add(i).write(i as u8);
                    }
                    let q = ShardedHeap.realloc(p, layout, new);
                    assert!(!q.is_null() && q as usize % align == 0);
                    assert!((0..old.min(new)).all(|i| q.add(i).read() == i as u8));
                    q as usize
                };
                std::thread::spawn(move || unsafe { ShardedHeap.dealloc(address as *mut u8, resized) }).join().unwrap();
            }
        }
    }
}
