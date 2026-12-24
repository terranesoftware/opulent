import tarfile
from hashlib import file_digest
from pathlib import Path
from shutil import rmtree
from subprocess import run
from urllib.request import urlretrieve

CHECKSUM = "3c29e3e3f31b01df916fabbbf3590bb1901e6e88f96daa1891f9722a33916433"
VERSION = "23.1.8"
URL = f"https://github.com/llvm/llvm-project/releases/download/llvmorg-{VERSION}/llvm-project-{VERSION}.src.tar.xz"

# Create
directory = Path("llvm")
if directory.exists():
    rmtree(directory)

directory.mkdir()

# Download
print("Downloading...")

fp = Path(f"llvm/llvm-project-{VERSION}.src.tar.xz") # File Path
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
    archive.extractall(fp.parent)

# Configure
print("Configuring...")

bp = Path("llvm/build") # Build Path
ep = Path(f"llvm/llvm-project-{VERSION}.src") # Extracted Path

run([
    "cmake",
    "-B", bp,
    f"-DCMAKE_INSTALL_PREFIX={directory.resolve()}",
    "-DCMAKE_INSTALL_RPATH=$ORIGIN/..",
    "-DLLVM_DISTRIBUTION_COMPONENTS=lld;LLVM;llvm-config;llvm-headers",
    "-DLLVM_ENABLE_LIBXML2=OFF",
    "-DLLVM_ENABLE_PROJECTS=lld",
    "-DLLVM_LINK_LLVM_DYLIB=ON",
    "-DLLVM_TARGETS_TO_BUILD=AArch64;X86",
    "-G", "Ninja",
    "-S", f"{ep}/llvm"
], check=True)
run(["cmake", "--build", bp, "--target", "install-distribution"], check=True)

# Cleanup
print("Cleaning up...")

rmtree(bp)
rmtree(ep)
fp.unlink(missing_ok=True)