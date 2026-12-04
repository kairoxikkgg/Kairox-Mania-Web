#!/usr/bin/env python3
"""Create native amd64/x86_64 package archives from the staged game files."""
from gzip import compress
from hashlib import md5, sha1, sha256
from io import BytesIO
from pathlib import Path
from struct import pack
import stat
import sys
import tarfile

VERSION = "1.6.0"
NAME = "kairox-mania"
TITLE = "KAIROX MANIA"
DESC = "Fast 2D platform game with a 100-act offline campaign."
STAMP = 1796256000

def tar_gz(files):
    data = BytesIO()
    with tarfile.open(fileobj=data, mode="w") as tar:
        for name, contents, mode in files:
            header = tarfile.TarInfo("./" + name)
            header.size = len(contents)
            header.mode = stat.S_IMODE(mode)
            header.mtime = STAMP
            tar.addfile(header, BytesIO(contents))
    return compress(data.getvalue(), mtime=0)

def ar(files):
    out = bytearray(b"!<arch>\n")
    for name, contents in files:
        header = f"{name + '/':16}{0:<12}{0:<6}{0:<6}{'100644':<8}{len(contents):<10}"
        out.extend(header.encode("ascii") + b"`\n" + contents)
        if len(contents) % 2:
            out.extend(b"\n")
    return out

def deb(files):
    control = f"""Package: {NAME}
Version: {VERSION}-1
Architecture: amd64
Maintainer: Kairox Mania
Section: games
Priority: optional
Installed-Size: {sum(len(data) for _, data, _ in files) // 1024 + 1}
Depends: libc6 (>= 2.34), libgcc-s1, libsdl2-2.0-0
Description: {DESC}
 Race across 25 zones with a keyboard or controller and master nine powers.
"""
    md5sums = "".join(f"{md5(data).hexdigest()}  {path}\n" for path, data, _ in files)
    metadata = tar_gz([("control", control.encode(), 0o644), ("md5sums", md5sums.encode(), 0o644)])
    return ar([("debian-binary", b"2.0\n"), ("control.tar.gz", metadata), ("data.tar.gz", tar_gz(files))])

def cpio(files):
    out = bytearray()
    for i, (path, data, mode) in enumerate(files + [("TRAILER!!!", b"", 0)], 1):
        name = ("./" + path if mode else path).encode("utf-8") + b"\0"
        values = (i, mode, 0, 0, 1, STAMP, len(data), 0, 0, 0, 0, len(name), 0)
        out.extend(("070701" + "".join(f"{v:08x}" for v in values)).encode("ascii") + name)
        out.extend(bytes(-len(out) % 4))
        out.extend(data)
        out.extend(bytes(-len(out) % 4))
    return bytes(out)

def rpm_header(region, fields):
    data = bytearray()
    records = []
    for tag, kind, value in sorted(fields):
        if kind in (6, 8, 9):
            strings = [value] if kind == 6 else value
            encoded = b"".join(x.encode("utf-8") + b"\0" for x in strings)
            count = len(strings)
        elif kind in (3, 4):
            width, fmt = (2, "H") if kind == 3 else (4, "I")
            numbers = value if isinstance(value, list) else [value]
            count = len(numbers)
            data.extend(bytes(-len(data) % width))
            encoded = pack(f">{count}{fmt}", *numbers)
        elif kind == 7:
            encoded = value
            count = len(value)
        else:
            raise ValueError(kind)
        records.append(pack(">IIII", tag, kind, len(data), count))
        data.extend(encoded)
    entries = len(fields) + 1
    head = pack(">IIII", region, 7, len(data), 16)
    data.extend(pack(">IIiI", region, 7, -16*entries, 16))
    return bytes.fromhex("8eade801") + bytes(4) + pack(">II", entries, len(data)) + head + b"".join(records) + data

def rpm(files):
    payload = cpio(files)
    zipped = compress(payload, compresslevel=9, mtime=0)
    directories = []
    basenames = []
    parents = []
    for path, _, _ in files:
        parent, leaf = ("/" + path).rsplit("/", 1)
        parent += "/"
        if parent not in directories:
            directories.append(parent)
        basenames.append(leaf)
        parents.append(directories.index(parent))
    requires = ["libSDL2-2.0.so.0()(64bit)", "libc.so.6(GLIBC_2.34)(64bit)", "libgcc_s.so.1()(64bit)",
                "rpmlib(CompressedFileNames)", "rpmlib(FileDigests)", "rpmlib(PayloadFilesHavePrefix)"]
    count = len(files)
    tags = [
        (100, 8, ["C"]), (1000, 6, NAME), (1001, 6, VERSION), (1002, 6, "1"),
        (1004, 9, [DESC]), (1005, 9, [DESC]), (1006, 4, STAMP),
        (1009, 4, sum(len(data) for _, data, _ in files)), (1014, 6, "Proprietary"),
        (1015, 6, "Kairox Mania"), (1016, 9, ["Amusements/Games"]), (1021, 6, "linux"), (1022, 6, "x86_64"),
        (1028, 4, [len(data) for _, data, _ in files]), (1030, 3, [mode for _, _, mode in files]),
        (1033, 3, [0]*count), (1034, 4, [STAMP]*count), (1035, 8, [sha256(data).hexdigest() for _, data, _ in files]),
        (1036, 8, [""]*count), (1037, 4, [0]*count), (1039, 8, ["root"]*count), (1040, 8, ["root"]*count),
        (1044, 6, "(none)"), (1045, 4, [0xFFFFFFFF]*count), (1047, 8, [NAME, NAME+"(x86-64)"]),
        (1048, 4, [0, 0, 0, 0x100000a, 0x100000a, 0x100000a]), (1049, 8, requires),
        (1050, 8, ["", "", "", "3.0.4-1", "4.6.0-1", "4.0-1"]), (1095, 4, [1]*count),
        (1096, 4, list(range(1,count+1))), (1097, 8, [""]*count), (1112, 4, [8,8]),
        (1113, 8, [VERSION+"-1"]*2), (1116, 4, parents), (1117, 8, basenames), (1118, 8, directories),
        (1124, 6, "cpio"), (1125, 6, "gzip"), (1126, 6, "9"), (5011, 4, 8), (5062, 6, "utf-8"),
        (5092, 8, [sha256(zipped).hexdigest()]), (5093, 4, 8), (5097, 8, [sha256(payload).hexdigest()]),
    ]
    header = rpm_header(63, tags)
    signature = rpm_header(62, [(269, 6, sha1(header).hexdigest()), (273, 6, sha256(header).hexdigest()),
                                (1000, 4, len(header)+len(zipped)), (1004, 7, md5(header+zipped).digest()),
                                (1007, 4, len(payload))])
    lead = pack(">4sBBHH66sHH16s", b"\xed\xab\xee\xdb", 3, 0, 0, 1, f"{NAME}-{VERSION}-1".encode(), 1, 5, bytes(16))
    return lead + signature + bytes(-len(signature) % 8) + header + zipped

if __name__ == "__main__":
    stage, output = map(Path, sys.argv[1:])
    files = [(p.relative_to(stage).as_posix(), p.read_bytes(), stat.S_IFREG | stat.S_IMODE(p.stat().st_mode))
             for p in sorted(stage.rglob("*")) if p.is_file()]
    output.mkdir(parents=True, exist_ok=True)
    (output / f"{NAME}_{VERSION}-1_amd64.deb").write_bytes(deb(files))
    (output / f"{NAME}-{VERSION}-1.x86_64.rpm").write_bytes(rpm(files))
