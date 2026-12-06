fn decode(chunks: &[&[u8]]) -> Result<Vec<Vec<u8>>, &'static str> {
    let mut pending = Vec::new();
    let mut frames = Vec::new();
    for chunk in chunks {
        pending.extend_from_slice(chunk);
        let mut consumed = 0;
        while let Some(&header) = pending.get(consumed) {
            let size = usize::from(header);
            if size > 8 {
                return Err("invalid frame length");
            }
            if pending.len() - consumed < 1 + size {
                break;
            }
            frames.push(pending[consumed + 1..consumed + 1 + size].to_vec());
            consumed += 1 + size;
        }
        pending.drain(..consumed);
    }
    if pending.is_empty() { Ok(frames) } else { Err("partial frame at EOF") }
}

fn mapping_demo() -> ([u8; 2], [u8; 2]) {
    let mut backing = [3, 8];
    let mut private_snapshot = backing;
    private_snapshot[0] = 4;
    assert_eq!(backing[0], 3);
    backing[1] = 9;
    let shared_read = &backing;
    (*shared_read, private_snapshot)
}

fn main() {
    let chunks: &[&[u8]] = &[b"\x03c", b"a", b"t\x03dog"];
    let frames = decode(chunks).unwrap();
    let words: Vec<&str> = frames.iter().map(|s| std::str::from_utf8(s).unwrap()).collect();
    println!("frames: {}", words.join(" "));
    let (shared, private) = mapping_demo();
    println!("mapping: {} {} / {} {}", shared[0], shared[1], private[0], private[1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_split() {
        let wire = b"\x03cat\x00\x03dog";
        for i in 0..=wire.len() {
            assert_eq!(decode(&[&wire[..i], &wire[i..]]).unwrap(),
                vec![b"cat".to_vec(), vec![], b"dog".to_vec()]);
        }
    }

    #[test]
    fn strict_eof_and_limit() {
        assert_eq!(decode(&[b"\x03ca"]), Err("partial frame at EOF"));
        assert_eq!(decode(&[b"\x09"]), Err("invalid frame length"));
        assert!(decode(&[]).unwrap().is_empty());
    }

    #[test]
    fn visibility() {
        assert_eq!(mapping_demo(), ([3, 9], [4, 8]));
    }
}
