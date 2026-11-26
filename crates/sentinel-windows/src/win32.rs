//! Small, auditable Win32 memory helpers.
//!
//! Windows returns variable-length C structures whose headers contain a count
//! followed by a flexible array. These helpers allocate over-aligned storage and
//! validate the declared count before creating a Rust slice.

use std::mem::{align_of, size_of, size_of_val};

/// Allocates zeroed `u32` words sufficient for `bytes` bytes.
///
/// Returns `None` when the requested size cannot be rounded without overflow.
pub(crate) fn u32_storage(bytes: u32) -> Option<Vec<u32>> {
    let bytes = usize::try_from(bytes).ok()?;
    let words = bytes.checked_add(size_of::<u32>() - 1)? / size_of::<u32>();
    Some(vec![0u32; words])
}

/// Allocates zeroed `usize` words sufficient for `bytes` bytes.
///
/// `usize` alignment is sufficient for pointer-bearing Windows structures such
/// as `TOKEN_USER`.
pub(crate) fn usize_storage(bytes: u32) -> Option<Vec<usize>> {
    let bytes = usize::try_from(bytes).ok()?;
    let words = bytes.checked_add(size_of::<usize>() - 1)? / size_of::<usize>();
    Some(vec![0usize; words])
}

/// Reads the row count stored in the first word of a Win32 MIB table.
pub(crate) fn table_count(storage: &[u32]) -> Option<u32> {
    storage.first().copied()
}

/// Copies `count` rows of `T` from an aligned Win32 table.
///
/// `row_offset` is normally `offset_of!(Table, table)`. Returns `None` when the
/// declared count does not fit in `used_bytes` or in the allocation, when `T`
/// requires more alignment than `u32`, or when the resulting pointer is not
/// aligned.
pub(crate) fn table_rows<T: Copy>(
    count: u32,
    storage: &[u32],
    used_bytes: usize,
    row_offset: usize,
) -> Option<Vec<T>> {
    if align_of::<T>() > align_of::<u32>() {
        return None;
    }

    let count = usize::try_from(count).ok()?;
    let row_bytes = count.checked_mul(size_of::<T>())?;
    let end = row_offset.checked_add(row_bytes)?;
    let capacity = size_of_val(storage);

    if end > used_bytes || end > capacity || end > isize::MAX as usize {
        return None;
    }

    // SAFETY: row_offset <= end <= capacity, so the byte offset stays inside
    // the allocation. `storage` is u32-aligned and T is no more aligned than u32.
    let ptr = unsafe { storage.as_ptr().cast::<u8>().add(row_offset).cast::<T>() };
    if !(ptr as usize).is_multiple_of(align_of::<T>()) {
        return None;
    }

    // SAFETY: `end` proves that `count * size_of::<T>()` bytes are within the
    // allocation, and the alignment check above passed.
    Some(unsafe { std::slice::from_raw_parts(ptr, count) }.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Row {
        first: u32,
        second: u32,
    }

    #[test]
    fn storage_is_aligned_and_rounded_up() {
        let words = u32_storage(5).expect("u32 storage");
        assert_eq!(words.len(), 2);
        assert!((words.as_ptr() as usize).is_multiple_of(align_of::<u32>()));

        let words = usize_storage(9).expect("usize storage");
        assert_eq!(words.len(), 2);
        assert!((words.as_ptr() as usize).is_multiple_of(align_of::<usize>()));
    }

    #[test]
    fn table_rows_reads_valid_rows() {
        let mut storage = vec![0u32; 5];
        storage[0] = 2;
        storage[1] = 7;
        storage[2] = 8;
        storage[3] = 9;
        storage[4] = 10;

        let rows =
            table_rows::<Row>(2, &storage, 20, size_of::<u32>()).expect("two rows should fit");
        assert_eq!(
            rows,
            vec![
                Row {
                    first: 7,
                    second: 8
                },
                Row {
                    first: 9,
                    second: 10
                }
            ]
        );
    }

    #[test]
    fn table_rows_rejects_truncated_count() {
        let mut storage = vec![0u32; 5];
        storage[0] = 3;

        assert!(table_rows::<Row>(3, &storage, 20, size_of::<u32>()).is_none());
        assert!(table_rows::<Row>(2, &storage, 8, size_of::<u32>()).is_none());
    }

    #[test]
    fn table_rows_allows_empty_tables() {
        let mut storage = vec![0u32; 1];
        storage[0] = 0;

        let rows = table_rows::<Row>(0, &storage, size_of::<u32>(), size_of::<u32>())
            .expect("empty table");
        assert!(rows.is_empty());
    }

    #[test]
    fn table_rows_rejects_misaligned_offsets() {
        let mut storage = vec![0u32; 5];
        storage[0] = 1;

        assert!(table_rows::<Row>(1, &storage, 20, 1).is_none());
    }

    #[test]
    fn table_count_requires_a_header() {
        assert_eq!(table_count(&[]), None);
        assert_eq!(table_count(&[4]), Some(4));
    }
}
