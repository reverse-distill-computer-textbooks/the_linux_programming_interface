"""Byte-stream framing and mapping visibility teaching models."""
import sys
import unittest

LIMIT = 8


def decode(chunks):
    pending = bytearray()
    frames = []
    for chunk in chunks:
        pending.extend(chunk)
        while pending:
            size = pending[0]
            if size > LIMIT:
                raise ValueError("invalid frame length")
            if len(pending) < 1 + size:
                break
            frames.append(bytes(pending[1:1 + size]))
            del pending[:1 + size]
    if pending:
        raise ValueError("partial frame at EOF")
    return frames


def mapping_demo():
    backing = bytearray([3, 8])
    shared_alias = backing
    private_snapshot = backing.copy()
    private_snapshot[0] = 4
    assert shared_alias[0] == 3
    backing[1] = 9
    return shared_alias, private_snapshot


class IpcTests(unittest.TestCase):
    def test_every_split(self):
        wire = b"\x03cat\x00\x03dog"
        for i in range(len(wire) + 1):
            self.assertEqual(decode([wire[:i], wire[i:]]), [b"cat", b"", b"dog"])

    def test_strict_eof_and_limit(self):
        with self.assertRaisesRegex(ValueError, "EOF"):
            decode([b"\x03ca"])
        with self.assertRaisesRegex(ValueError, "length"):
            decode([b"\x09"])
        self.assertEqual(decode([]), [])

    def test_visibility(self):
        shared, private = mapping_demo()
        self.assertEqual(list(shared), [3, 9])
        self.assertEqual(list(private), [4, 8])


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        unittest.main(argv=["ipc.py"])
    else:
        words = decode([b"\x03c", b"a", b"t\x03dog"])
        print("frames:", *(x.decode("ascii") for x in words))
        shared, private = mapping_demo()
        print("mapping:", *shared, "/", *private)
