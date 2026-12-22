import shutil
import tarfile
from hashlib import file_digest
from pathlib import Path, PurePosixPath
from urllib.request import urlretrieve

CHECKSUM = "086f7f95f2273575072ad9adaabb5336eaa81ea3a9636543c08ef956de4e3d9e"
VERSION = "23.1.8"
URL = f"https://github.com/llvm/llvm-project/releases/download/llvmorg-{VERSION}/LLVM-{VERSION}-Linux-X64.tar.xz"

# Create
directory = Path("llvm")
if directory.exists():
    shutil.rmtree(directory)

directory.mkdir()

# Download
print("Downloading...")

fp = Path(f"llvm/LLVM-{VERSION}-Linux-X64.tar.xz") # File Path
urlretrieve(URL, fp)

# Verify
print("Verifying...")
with fp.open("br") as file:
    checksum = file_digest(file, "sha256").hexdigest()
if checksum != CHECKSUM:
    raise ValueError("LLVM checksum mismatch")

# Extract
print("Extracting...")

with tarfile.open(fp, "r|xz") as archive:
    entries = (
        entry.replace(name=entry.name.removeprefix(f"LLVM-{VERSION}-Linux-X64/"))
        for entry in archive
    )
    members = (
        entry for entry in entries
        if PurePosixPath(entry.name).match("bin/llvm-config")
        or PurePosixPath(entry.name).full_match("include/llvm*/**")
        or PurePosixPath(entry.name).match("lib/libLLVM*.a")
        or PurePosixPath(entry.name).match("lib/libPolly*.a")
    )
    
    archive.extractall(fp.parent, members)

# Cleanup
print("Cleaning up...")

fp.unlink(missing_ok=True)