use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::PathBuf;

fn main() -> io::Result<()> {
    let dir = PathBuf::from(env::args_os().nth(1).expect("provide an owned scratch directory"));
    let (initial, alias) = (dir.join("original"), dir.join("alias"));
    let mut file = OpenOptions::new().create_new(true).read(true).write(true).open(&initial)?;
    file.write_all(b"abcdefgh")?;
    file.seek(SeekFrom::Start(2))?;
    let mut explicit = [0;3];
    file.read_exact_at(&mut explicit, 5)?;
    assert_eq!(&explicit, b"fgh");
    assert_eq!(file.stream_position()?, 2);
    let mut sequential = [0;2];
    file.read_exact(&mut sequential)?;
    assert_eq!(&sequential, b"cd");
    assert_eq!(file.stream_position()?, 4);
    assert_eq!(file.read_exact_at(&mut sequential, 7).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
    fs::hard_link(&initial, &alias)?;
    let (a, b) = (file.metadata()?, fs::metadata(&alias)?);
    assert_eq!((a.dev(), a.ino()), (b.dev(), b.ino()));
    fs::remove_file(&initial)?;
    assert_eq!(fs::read(&alias)?.as_slice(), b"abcdefgh");
    assert_eq!(file.stream_position()?, 4);
    println!("Rust: cursor, EOF, hard-link identity, and open object verified.");
    Ok(())
}
