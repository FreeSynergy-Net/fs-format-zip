//! The writing side: a zip written here reads back entry for entry, the same entries give the same bytes, and what the guard refuses on the
//! reading side is refused on the writing side with the same word.

use fs_format_zip::{Entry, Limits, Refusal, Stage, WriteProblem, read, write};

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
    // Either the container writer refuses the name at its start, or the guard refuses the finished zip: never a zip with that name.
    assert!(matches!(
        write(&entries, &limits()),
        Err(WriteProblem::Container(Stage::Start) | WriteProblem::Refused(Refusal::PathOutside))
    ));
}

#[test]
fn a_directory_name_that_carries_bytes_is_refused_and_one_without_bytes_is_kept() {
    let with_bytes = vec![entry("dir/", b"x")];
    assert_eq!(
        write(&with_bytes, &limits()),
        Err(WriteProblem::DirectoryWithBytes)
    );
    let empty = vec![entry("dir/", b""), entry("dir/a.txt", b"hello")];
    let bytes = write(&empty, &limits()).expect("a directory entry and a file in it");
    assert!(read(&bytes, &limits()).is_ok());
}

#[test]
fn the_words_of_the_problems_are_stable() {
    assert_eq!(
        WriteProblem::DirectoryWithBytes.word(),
        "zip-directory-with-bytes"
    );
    assert_eq!(
        WriteProblem::Container(Stage::Finish).word(),
        "zip-container-finish"
    );
    assert_eq!(
        WriteProblem::Refused(Refusal::NotZip).word(),
        Refusal::NotZip.word()
    );
}

#[test]
fn a_compressed_media_ending_is_stored_so_its_bytes_appear_in_the_zip() {
    let marker = b"MARKER-MARKER-MARKER-MARKER";
    let stored = write(&[entry("a.png", marker)], &limits()).expect("good");
    assert!(stored.windows(marker.len()).any(|w| w == marker));
    let deflated = write(&[entry("a.txt", marker)], &limits()).expect("good");
    assert!(!deflated.windows(marker.len()).any(|w| w == marker));
}

#[test]
fn a_duplicate_name_is_refused() {
    let entries = vec![entry("a.txt", b"1"), entry("a.txt", b"2")];
    assert_eq!(
        write(&entries, &limits()),
        Err(WriteProblem::Refused(Refusal::DuplicateName))
    );
}

#[test]
fn a_nested_archive_is_refused() {
    let entries = vec![entry("inner.zip", b"PK")];
    assert_eq!(
        write(&entries, &limits()),
        Err(WriteProblem::Refused(Refusal::NestedArchive))
    );
}

#[test]
fn more_entries_than_the_bound_are_refused_before_anything_is_written() {
    let entries = vec![entry("a", b"1"), entry("b", b"2"), entry("c", b"3")];
    assert_eq!(
        write(&entries, &Limits::new(2, 1000, 1024 * 1024)),
        Err(WriteProblem::Refused(Refusal::TooManyEntries))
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
        Err(WriteProblem::Refused(Refusal::TooLargeUnpacked))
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

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    for byte in bytes {
        write!(text, "{byte:02x}").expect("a string takes a write");
    }
    text
}

/// Pins the exact bytes of a small zip: "deterministic" holds per locked deflate backend, so a lock change that moves the deflate output
/// turns this red on purpose and the bytes are pinned again after a look at the change.
#[test]
fn the_bytes_of_a_small_zip_are_pinned() {
    let bytes = write(
        &[entry("a.txt", b"hello"), entry("b.png", b"PNGDATA")],
        &limits(),
    )
    .unwrap();
    assert_eq!(
        hex(&bytes),
        "504b03041400000008000000210086a61036070000000500000005000000612e747874cb48cdc9c90700504b03040a00000000000000210047181adb070000000700000005000000622e706e67504e4744415441504b010214031400000008000000210086a610360700000005000000050000000000000000000000a48100000000612e747874504b01020a030a00000000000000210047181adb0700000007000000050000000000000000000000a4812a000000622e706e67504b0506000000000200020066000000540000000000"
    );
}
