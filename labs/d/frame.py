"""Offline model of a bounded, big-endian length-prefixed byte stream."""
from typing import BinaryIO

MAX_PAYLOAD = 1024


def encode_frame(payload: bytes) -> bytes:
    if len(payload) > MAX_PAYLOAD:
        raise ValueError("frame exceeds limit")
    return len(payload).to_bytes(2, "big") + payload


def read_exact(reader: BinaryIO, n: int, *, clean_eof: bool = False) -> bytes | None:
    data = bytearray()
    while len(data) < n:
        chunk = reader.read(n - len(data))
        if not chunk:
            if clean_eof and not data:
                return None
            raise EOFError("partial frame")
        data.extend(chunk)
    return bytes(data)


def read_frame(reader: BinaryIO) -> bytes | None:
    header = read_exact(reader, 2, clean_eof=True)
    if header is None:
        return None
    n = int.from_bytes(header, "big")
    if n > MAX_PAYLOAD:
        raise ValueError("frame exceeds limit")
    return read_exact(reader, n)
