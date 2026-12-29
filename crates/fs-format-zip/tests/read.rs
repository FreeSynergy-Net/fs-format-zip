//! The reading side: a zip made here reads back entry for entry, and every bound of the guard refuses before a byte is returned.

use std::io::{Cursor, Write};

use fs_format_zip::{Entry, Limits, Refusal, read};
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

fn zip_of(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, bytes) in parts {
        if name.ends_with('/') {
            writer.add_directory(*name, options).expect("a directory");
        } else {
            writer.start_file(*name, options).expect("a file");
            writer.write_all(bytes).expect("its bytes");
        }
    }
    writer.finish().expect("the zip").into_inner()
}

fn limits() -> Limits {
    Limits::new(100, 1000, 1024 * 1024)
}

#[test]
fn the_entries_read_back_in_order_and_a_directory_is_skipped() {
    let data = zip_of(&[
        ("notes/", b""),
        ("notes/a.txt", b"first"),
        ("images/b.png", b"second"),
    ]);
    let entries = read(&data, &limits()).expect("a good zip");
    assert_eq!(
        entries,
        [
            Entry {
                name: "notes/a.txt".to_owned(),
                bytes: b"first".to_vec()
            },
            Entry {
                name: "images/b.png".to_owned(),
                bytes: b"second".to_vec()
            },
        ]
    );
}

#[test]
fn bytes_that_are_no_zip_are_refused() {
    assert_eq!(read(b"not a zip at all", &limits()), Err(Refusal::NotZip));
}

#[test]
fn a_path_that_leaves_the_archive_is_refused() {
    let data = zip_of(&[("../outside.txt", b"x")]);
    assert_eq!(read(&data, &limits()), Err(Refusal::PathOutside));
}

#[test]
fn a_nested_archive_is_refused() {
    let data = zip_of(&[("inner.zip", b"PK")]);
    assert_eq!(read(&data, &limits()), Err(Refusal::NestedArchive));
}

#[test]
fn more_entries_than_the_bound_are_refused() {
    let data = zip_of(&[("a", b"1"), ("b", b"2"), ("c", b"3")]);
    assert_eq!(
        read(&data, &Limits::new(2, 1000, 1024 * 1024)),
        Err(Refusal::TooManyEntries)
    );
}

#[test]
fn an_archive_that_unpacks_beyond_the_bound_is_refused() {
    let data = zip_of(&[("big.txt", &vec![b'a'; 4096])]);
    let refused = read(&data, &Limits::new(10, 1000, 1024)).expect_err("too large");
    assert!(matches!(
        refused,
        Refusal::TooLargeUnpacked | Refusal::BombRatio
    ));
}

#[test]
fn entries_that_pass_one_by_one_but_break_the_total_are_refused() {
    let data = zip_of(&[
        ("a.txt", &vec![b'a'; 600]),
        ("b.txt", &vec![b'b'; 600]),
        ("c.txt", &vec![b'c'; 600]),
    ]);
    assert_eq!(
        read(&data, &Limits::new(10, 1000, 1000)),
        Err(Refusal::TooLargeUnpacked)
    );
}

#[test]
fn a_directory_name_that_carries_bytes_is_refused_not_skipped() {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    writer
        .start_file("folder/", options)
        .expect("a file named like a folder");
    writer.write_all(b"hidden bytes").expect("its bytes");
    let data = writer.finish().expect("the zip").into_inner();
    assert!(read(&data, &limits()).is_err());
}
