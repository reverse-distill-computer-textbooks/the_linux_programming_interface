import io
import unittest

from frame import MAX_PAYLOAD, encode_frame, read_frame


class ByteAtATime(io.BytesIO):
    def read(self, n: int = -1) -> bytes:
        return super().read(1 if n < 0 else min(n, 1))


class FrameTests(unittest.TestCase):
    def test_split_reads(self):
        wire = ByteAtATime(encode_frame(b"sample"))
        self.assertEqual(read_frame(wire), b"sample")
        self.assertIsNone(read_frame(wire))

    def test_merged_and_empty_frames(self):
        wire = io.BytesIO(encode_frame(b"") + encode_frame(b"hello"))
        self.assertEqual(read_frame(wire), b"")
        self.assertEqual(read_frame(wire), b"hello")
        self.assertIsNone(read_frame(wire))

    def test_truncated_header_and_body(self):
        for wire in (b"\x00", b"\x00\x02a"):
            with self.subTest(wire=wire), self.assertRaises(EOFError):
                read_frame(io.BytesIO(wire))

    def test_length_limit(self):
        with self.assertRaises(ValueError):
            encode_frame(b"x" * (MAX_PAYLOAD + 1))
        with self.assertRaises(ValueError):
            read_frame(io.BytesIO((MAX_PAYLOAD + 1).to_bytes(2, "big")))

    def test_fixed_wire_order(self):
        self.assertEqual(encode_frame(b"A"), b"\x00\x01A")


if __name__ == "__main__":
    unittest.main()
