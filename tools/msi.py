#!/usr/bin/env python3
"""Build the x64 Windows Installer database and embedded cabinet for Kairox."""
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from struct import pack, pack_into
import sys
from uuid import UUID, uuid5

FREE = 0xFFFFFFFF
END = 0xFFFFFFFE
FAT = 0xFFFFFFFD
CLSID = UUID("000c1084-0000-0000-c000-000000000046")
COMPONENT = UUID("c750e71f-14e8-4f89-999f-48ee4f438ccd")
UPGRADE = UUID("04294a47-57a7-4868-8c6e-97b68d2c5eb3")
VERSION = "1.6.0"
PRODUCT = uuid5(UPGRADE, f"Kairox Mania {VERSION}")
ENCODING = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._"

def guid(value):
    return "{" + str(value).upper() + "}"

def pad(data, unit, value=b"\0"):
    return data + value * (-len(data) % unit)

def stream_name(name, table=True):
    pc = []
    idx = 0
    while idx < len(name):
        a = ENCODING.index(name[idx])
        idx += 1
        if idx == len(name):
            pc.append(chr(0x4800 + a))
        else:
            b = ENCODING.index(name[idx])
            pc.append(chr(0x3800 + a + (b << 6)))
            idx += 1
    return ("\u4840" if table else "") + "".join(pc)

@dataclass
class Entry:
    name: str
    start: int
    size: int
    left: int = FREE
    right: int = FREE
    color: int = 1

    def record(self, root=False):
        name = (self.name + "\0").encode("utf-16le")
        assert len(name) <= 64
        return (name.ljust(64, b"\0") + pack("<HBBIII", len(name), 5 if root else 2, self.color,
                self.left if not root else FREE, self.right, self.left if root else FREE)
                + (CLSID.bytes_le if root else bytes(16)) + bytes(20) + pack("<IQ", self.start, self.size))

def compound(streams):
    sectors, fat, mini_fat = [], [], []
    mini_stream = bytearray()

    def chain(data, unit, target, allocations):
        if not data:
            return END
        start = len(allocations)
        data = pad(data, unit)
        count = len(data) // unit
        allocations.extend(range(start + 1, start + count))
        allocations.append(END)
        if unit == 64:
            target.extend(data)
        else:
            target.extend(data[n:n + unit] for n in range(0, len(data), unit))
        return start

    entries = []
    for name, data in sorted(streams.items(), key=lambda item: (len(item[0]), item[0].upper())):
        start = chain(data, 64, mini_stream, mini_fat) if len(data) < 4096 else chain(data, 512, sectors, fat)
        entries.append(Entry(name, start, len(data)))

    depth_max = len(entries).bit_length() - 1
    def directory_tree(lo, hi, depth=0):
        if lo == hi:
            return FREE
        mid = (lo + hi) // 2
        node = entries[mid]
        node.left = directory_tree(lo, mid, depth + 1)
        node.right = directory_tree(mid + 1, hi, depth + 1)
        node.color = int(depth != depth_max or depth == 0)
        return mid + 1

    tree = directory_tree(0, len(entries))
    root = Entry("Root Entry", chain(bytes(mini_stream), 512, sectors, fat), len(mini_stream), left=tree)
    mini = pad(pack(f"<{len(mini_fat)}I", *mini_fat), 512, b"\xff")
    mini_start = chain(mini, 512, sectors, fat)
    directory_start = chain(root.record(root=True) + b"".join(e.record() for e in entries), 512, sectors, fat)
    fat_count = (len(fat) + 126) // 127
    assert fat_count <= 109
    fat_sectors = range(len(sectors), len(sectors) + fat_count)
    fat.extend([FAT] * fat_count)
    header = bytearray(512)
    header[:8] = bytes.fromhex("d0cf11e0a1b11ae1")
    pack_into("<5H", header, 24, 0x3E, 3, 0xFFFE, 9, 6)
    pack_into("<9I", header, 40, 0, fat_count, directory_start, 0, 4096,
              mini_start, len(mini) // 512, END, 0)
    header[76:] = pack("<109I", *fat_sectors, *([FREE] * (109 - fat_count)))
    return bytes(header) + b"".join(sectors) + pack(f"<{fat_count * 128}I", *fat, *([FREE] * (fat_count * 128 - len(fat))))

def summary(package):
    si = {
        1: pack("<Ihxx", 2, 1252),
        2: "Installation Database",
        3: "KAIROX MANIA",
        4: "Kairox Mania",
        5: "Installer",
        6: "Windows x64 game installation",
        7: "x64;1033",
        9: guid(package),
        14: pack("<II", 3, 200),
        15: pack("<II", 3, 2),
        18: "Kairox Mania release tools",
        19: pack("<II", 3, 2),
    }
    index = bytearray()
    data = bytearray()
    offset = 8 + len(si) * 8
    for prop, value in si.items():
        if isinstance(value, str):
            value = value.encode("cp1252") + b"\0"
            value = pack("<II", 30, len(value)) + pad(value, 4)
        index.extend(pack("<II", prop, offset + len(data)))
        data.extend(value)
    fmtid = UUID("f29f85e0-4ff9-1068-ab91-08002b27b3d9")
    return (pack("<HHI", 0xFFFE, 0, 0x00020006) + bytes(16) + pack("<I", 1)
            + fmtid.bytes_le + pack("<III", 48, offset + len(data), len(si)) + index + data)

def cabinet(game):
    file_info = pack("<IIHHHH", len(game), 0, 0, (46 << 9) | (12 << 5) | 3, 0, 0x20) + b"GameExe\0"
    chunks = [game[i:i+32768] for i in range(0, len(game), 32768)]
    blocks = b"".join(pack("<IHH", 0, len(chunk), len(chunk)) + chunk for chunk in chunks)
    header = pack("<4sIIIIIBBHHHHH", b"MSCF", 0, 44 + len(file_info) + len(blocks), 0, 44, 0, 3, 1, 1, 1, 0, 1, 0)
    return header + pack("<IHH", 44 + len(file_info), len(chunks), 0) + file_info + blocks

@dataclass
class Table:
    columns: tuple
    rows: list

def msi_database(game, package):
    def table(schema, *rows):
        return Table(tuple(tuple(entry.split(":")) for entry in schema.split()), list(rows))

    actions = [
        ("FindRelatedProducts", None, 25), ("LaunchConditions", None, 100), ("CostInitialize", None, 800), ("FileCost", None, 900),
        ("CostFinalize", None, 1000), ("InstallValidate", None, 1400), ("InstallInitialize", None, 1500),
        ("RemoveExistingProducts", "KAIROX_OLD AND NOT Installed", 1501),
        ("ProcessComponents", None, 1600), ("UnpublishFeatures", None, 1800), ("RemoveShortcuts", None, 3200),
        ("RemoveFiles", None, 3500), ("InstallFiles", None, 4000), ("CreateShortcuts", None, 4500),
        ("RegisterUser", None, 6000), ("RegisterProduct", None, 6100), ("PublishFeatures", None, 6300),
        ("PublishProduct", None, 6400), ("InstallFinalize", None, 6600),
    ]
    tables = {
        "Property": table("Property:S72! Value:L0", ("ALLUSERS", "1"), ("ARPNOMODIFY", "1"),
                          ("Manufacturer", "Kairox Mania"), ("ProductCode", guid(PRODUCT)),
                          ("ProductLanguage", "1033"), ("ProductName", "KAIROX MANIA"),
                          ("ProductVersion", VERSION), ("UpgradeCode", guid(UPGRADE)),
                          ("SecureCustomProperties", "KAIROX_OLD")),
        "Directory": table("Directory:S72! Directory_Parent:s72 DefaultDir:L255", ("TARGETDIR", None, "SourceDir"),
                           ("ProgramFiles64Folder", "TARGETDIR", "."), ("INSTALLDIR", "ProgramFiles64Folder", "KAIROX~1|KAIROX MANIA"),
                           ("ProgramMenuFolder", "TARGETDIR", ".")),
        "Feature": table("Feature:S38! Feature_Parent:s38 Title:l64 Description:l255 Display:i2 Level:I2 Directory_:s72 Attributes:I2",
                         ("Campaign", None, "KAIROX MANIA", "KAIROX MANIA", 1, 1, "INSTALLDIR", 0)),
        "Component": table("Component:S72! ComponentId:s38 Directory_:S72 Attributes:I2 Condition:s255 KeyPath:s72",
                           ("GameComponent", guid(COMPONENT), "INSTALLDIR", 256, None, "GameExe")),
        "FeatureComponents": table("Feature_:S38! Component_:S72!", ("Campaign", "GameComponent")),
        "File": table("File:S72! Component_:S72 FileName:L255 FileSize:I4 Version:s72 Language:s20 Attributes:i2 Sequence:I2",
                      ("GameExe", "GameComponent", "KAIROX~1.EXE|KAIROX_MANIA.exe", len(game), f"{VERSION}.0", None, 16384, 1)),
        "Media": table("DiskId:I2! LastSequence:I2 DiskPrompt:l64 Cabinet:s255 VolumeLabel:s32 Source:s72",
                       (1, 1, None, "#kairox.cab", None, None)),
        "Shortcut": table("Shortcut:S72! Directory_:S72 Name:L128 Component_:S72 Target:S72 Arguments:s255 Description:l255 Hotkey:i2 Icon_:s72 IconIndex:i2 ShowCmd:i2 WkDir:s72 DisplayResourceDLL:s255 DisplayResourceId:i2 DescriptionResourceDLL:s255 DescriptionResourceId:i2",
                          ("StartShortcut", "ProgramMenuFolder", "KAIROX~1|KAIROX MANIA", "GameComponent", "[#GameExe]",
                           None, "KAIROX MANIA", None, None, None, 1, "INSTALLDIR", None, None, None, None)),
        "Upgrade": table("UpgradeCode:S38! VersionMin:s20! VersionMax:s20! Language:s255! Attributes:I4! Remove:s255 ActionProperty:S72",
                         (guid(UPGRADE), None, VERSION, None, 0, None, "KAIROX_OLD")),
        "LaunchCondition": table("Condition:S255! Description:L255", ("VersionNT64", "KAIROX MANIA requires 64-bit Windows.")),
        "InstallExecuteSequence": table("Action:S72! Condition:s255 Sequence:i2", *actions),
        "InstallUISequence": table("Action:S72! Condition:s255 Sequence:i2",
                                   *actions[:5], ("ExecuteAction", None, 1300)),
    }
    table_names = sorted(tables)

    def column_type(spec):
        kind, width = spec[0], int(spec[1:].rstrip("!"))
        return (0x100 | width | (0x800 if kind.lower() in "sl" else 0)
                | (0x200 if kind.lower() == "l" else 0)
                | (0x1000 if kind.islower() else 0) | (0x2000 if spec.endswith("!") else 0))

    tables["_Tables"] = table("Name:S64!", *((name,) for name in table_names))
    tables["_Columns"] = table("Table:S64! Number:I2! Name:S64 Type:I2",
                              *((name, n, key, column_type(spec)) for name in table_names
                                for n, (key, spec) in enumerate(tables[name].columns, 1)))
    strings = Counter(value for data in tables.values() for row in data.rows for value in row if isinstance(value, str))
    encoded = {}
    ids = {key: idx for idx, key in enumerate(sorted(strings), 1)}
    for name, data in tables.items():
        keys = [i for i, (_, kind) in enumerate(data.columns) if kind.endswith("!")]
        rows = sorted(data.rows, key=lambda row: tuple(ids[x] if isinstance(x, str) else (0 if x is None else x) for x in (row[i] for i in keys)))
        columns = bytearray()
        for index, (_, kind) in enumerate(data.columns):
            size = 4 if kind.lower().startswith("i4") else 2
            for row in rows:
                value = row[index]
                if value is None:
                    stored = 0
                elif isinstance(value, str):
                    stored = ids[value]
                else:
                    stored = value + (1 << (size*8-1))
                columns.extend(stored.to_bytes(size, "little"))
        encoded[stream_name(name)] = bytes(columns)
    contents = [s.encode("cp1252") for s in ids]
    encoded[stream_name("_StringData")] = b"".join(contents)
    encoded[stream_name("_StringPool")] = pack("<HH", 1252, 0) + b"".join(pack("<HH", len(data), strings[s]) for s, data in zip(ids, contents))
    encoded["\x05SummaryInformation"] = summary(package)
    encoded[stream_name("kairox.cab", table=False)] = cabinet(game)
    return compound(encoded)

if __name__ == "__main__":
    from hashlib import sha256
    game = Path(sys.argv[1]).read_bytes()
    package = uuid5(PRODUCT, sha256(game).hexdigest())
    Path(sys.argv[2]).write_bytes(msi_database(game, package))
