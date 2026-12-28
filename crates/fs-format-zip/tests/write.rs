//! The writing side: a zip written here reads back entry for entry, the same entries give the same bytes, and what the guard refuses on the
//! reading side is refused on the writing side with the same word.

use fs_format_zip::{Entry, Limits, Refusal, read, write};

fn entry(name: &str, bytes: &[u8]) -> Entry {
    Entry {
        name: name.to_owned(),
        bytes: bytes.to_vec(),
    }
}

fn limits() -> Limits {
    Limits::new(100, 1000, 1024 * 1024)
}

#[test]
fn what_is_written_reads_back_entry_for_entry_in_order() {
    let entries = vec![
        entry("notes/a.txt", b"first text"),
        entry("images/b.png", b"\x89PNG not really"),
        entry("c.txt", &vec![b'c'; 5000]),
    ];
    let bytes = write(&entries, &limits()).expect("a good zip");
    assert_eq!(read(&bytes, &limits()).expect("it reads"), entries);
}

#[test]
fn the_same_entries_give_the_same_bytes() {
    let entries = vec![entry("a.txt", b"one"), entry("b.txt", b"two")];
    let first = write(&entries, &limits()).expect("first");
    let second = write(&entries, &limits()).expect("second");
    assert_eq!(first, second);
}

#[test]
fn a_path_that_leaves_the_archive_is_refused() {
    let entries = vec![entry("../outside.txt", b"x")];
    assert_eq!(write(&entries, &limits()), Err(Refusal::PathOutside));
}

#[test]
fn a_duplicate_name_is_refused() {
    let entries = vec![entry("a.txt", b"1"), entry("a.txt", b"2")];
    assert_eq!(write(&entries, &limits()), Err(Refusal::DuplicateName));
}

#[test]
fn a_nested_archive_is_refused() {
    let entries = vec![entry("inner.zip", b"PK")];
    assert_eq!(write(&entries, &limits()), Err(Refusal::NestedArchive));
}

#[test]
fn more_entries_than_the_bound_are_refused_before_anything_is_written() {
    let entries = vec![entry("a", b"1"), entry("b", b"2"), entry("c", b"3")];
    assert_eq!(
        write(&entries, &Limits::new(2, 1000, 1024 * 1024)),
        Err(Refusal::TooManyEntries)
    );
}

#[test]
fn entries_over_the_unpacked_bound_are_refused() {
    let entries = vec![
        entry("a.txt", &vec![b'a'; 700]),
        entry("b.txt", &vec![b'b'; 700]),
    ];
    assert_eq!(
        write(&entries, &Limits::new(10, 1000, 1000)),
        Err(Refusal::TooLargeUnpacked)
    );
}

#[test]
fn an_empty_list_is_a_valid_empty_zip() {
    let bytes = write(&[], &limits()).expect("an empty zip");
    assert_eq!(
        read(&bytes, &limits()).expect("it reads"),
        Vec::<Entry>::new()
    );
}
