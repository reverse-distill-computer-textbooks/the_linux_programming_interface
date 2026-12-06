"""Test descriptor cursor and inode identity in a caller-owned scratch directory."""
import os
import pathlib
import sys

def exact_at(fd, size, start):
    data = bytearray()
    while len(data) < size:
        chunk = os.pread(fd, size - len(data), start + len(data))
        if not chunk:
            raise EOFError("short explicit-offset read")
        data.extend(chunk)
    return bytes(data)

root = pathlib.Path(sys.argv[1])
initial, alias = root / "original", root / "alias"
with initial.open("x+b", buffering=0) as f:
    f.write(b"abcdefgh")
    f.seek(2)
    assert exact_at(f.fileno(), 3, 5) == b"fgh"
    assert f.tell() == 2
    assert f.read(2) == b"cd"
    assert f.tell() == 4
    try:
        exact_at(f.fileno(), 2, 7)
    except EOFError:
        pass
    else:
        raise AssertionError("short read accepted")
    os.link(initial, alias)
    a, b = os.fstat(f.fileno()), alias.stat()
    assert (a.st_dev, a.st_ino) == (b.st_dev, b.st_ino)
    initial.unlink()
    assert alias.read_bytes() == b"abcdefgh"
    assert f.tell() == 4
print("Python: cursor, EOF, hard-link identity, and open object verified.")
