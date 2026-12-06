//! Offline model of a bounded, big-endian length-prefixed byte stream.
use std::io::{self, ErrorKind, Read};

const MAX_PAYLOAD: usize = 1024;

fn encode_frame(payload: &[u8]) -> io::Result<Vec<u8>> {
    if payload.len() > MAX_PAYLOAD {
        return Err(io::Error::new(ErrorKind::InvalidInput, "frame exceeds limit"));
    }
    let mut wire = (payload.len() as u16).to_be_bytes().to_vec();
    wire.extend_from_slice(payload);
    Ok(wire)
}

fn read_frame<R: Read>(reader: &mut R) -> io::Result<Option<Vec<u8>>> {
    let mut header = [0u8; 2];
    // Reading one byte separately distinguishes clean EOF from a short header.
    loop {
        match reader.read(&mut header[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    reader.read_exact(&mut header[1..])?;
    let n = usize::from(u16::from_be_bytes(header));
    if n > MAX_PAYLOAD {
        return Err(io::Error::new(ErrorKind::InvalidData, "frame exceeds limit"));
    }
    let mut payload = vec![0u8; n];
    reader.read_exact(&mut payload)?;
    Ok(Some(payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Read};

    struct ByteAtATime<R>(R);

    impl<R: Read> Read for ByteAtATime<R> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = buf.len().min(1);
            self.0.read(&mut buf[..n])
        }
    }

    #[test]
    fn split_reads() -> io::Result<()> {
        let mut wire = ByteAtATime(Cursor::new(encode_frame(b"sample")?));
        assert_eq!(read_frame(&mut wire)?, Some(b"sample".to_vec()));
        assert_eq!(read_frame(&mut wire)?, None);
        Ok(())
    }

    #[test]
    fn merged_and_empty_frames() -> io::Result<()> {
        let mut bytes = encode_frame(b"")?;
        bytes.extend(encode_frame(b"hello")?);
        let mut wire = Cursor::new(bytes);
        assert_eq!(read_frame(&mut wire)?, Some(Vec::new()));
        assert_eq!(read_frame(&mut wire)?, Some(b"hello".to_vec()));
        assert_eq!(read_frame(&mut wire)?, None);
        Ok(())
    }

    #[test]
    fn truncated_header_and_body() {
        for bytes in [&b"\x00"[..], &b"\x00\x02a"[..]] {
            let error = read_frame(&mut Cursor::new(bytes)).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
        }
    }

    #[test]
    fn length_limit() {
        let oversized = (MAX_PAYLOAD as u16 + 1).to_be_bytes();
        assert_eq!(
            read_frame(&mut Cursor::new(oversized)).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(
            encode_frame(&[0; MAX_PAYLOAD + 1]).unwrap_err().kind(),
            ErrorKind::InvalidInput
        );
    }

    #[test]
    fn fixed_wire_order() -> io::Result<()> {
        assert_eq!(encode_frame(b"A")?, vec![0, 1, b'A']);
        Ok(())
    }
}
