"""Build, ad-hoc sign and verify a self-contained macOS application and ZIP."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile

from notices import dependency_notices
from package import ROOT, runtime_files


NAME = "ASTRA"
APP = NAME + ".app"
MINIMUM = "12.0"
ARCHES = {"arm64": ("aarch64-apple-darwin", 0x0100000C), "x86_64": ("x86_64-apple-darwin", 0x01000007)}
DIST = ROOT / "dist"
WORK = ROOT / "target" / "mac-package"


def run(*args, **kwargs):
    subprocess.run(args, check=True, cwd=ROOT, **kwargs)


def digest(stream):
    h = hashlib.sha256()
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        h.update(block)
    return h.hexdigest()


def icon():
    """Package the existing PNG icon sizes as ICNS without re-encoding them."""
    ico = (ROOT / "assets/astra.ico").read_bytes()
    types = {16: (b"icp4",), 32: (b"icp5", b"ic11"), 64: (b"icp6", b"ic12"),
             128: (b"ic07",), 256: (b"ic08", b"ic13")}
    chunks = []
    for index in range(struct.unpack_from("<H", ico, 4)[0]):
        w, h, size, offset = struct.unpack_from("<BB6xII", ico, 6 + index * 16)
        png = ico[offset:offset + size]
        if len(png) != size or not png.startswith(b"\x89PNG\r\n\x1a\n") or w != h:
            raise ValueError("Expected square PNG icons in astra.ico")
        for kind in types.get(w or 256, ()):
            chunks.append(struct.pack(">4sI", kind, size + 8) + png)
    body = b"".join(chunks)
    return struct.pack(">4sI", b"icns", len(body) + 8) + body


def validate_slice(data, cpu, signed):
    magic, actual, subtype, file_type, commands = struct.unpack_from("<5I", data)
    if (magic, actual, file_type) != (0xFEEDFACF, cpu, 2):
        raise ValueError("Unexpected Mach-O executable or architecture")
    pos = 32
    version = signature = False
    libraries = set()
    for _ in range(commands):
        command, size = struct.unpack_from("<II", data, pos)
        if size < 8 or pos + size > len(data):
            raise ValueError("Truncated load command")
        if command == 0x32:  # LC_BUILD_VERSION
            system, minimum = struct.unpack_from("<II", data, pos + 8)
            version = system == 1 and minimum == 12 << 16
        elif command == 0x1D:  # LC_CODE_SIGNATURE
            start, length = struct.unpack_from("<II", data, pos + 8)
            signature = (start + length <= len(data) and length > 0
                         and data[start:start + 4] == b"\xfa\xde\x0c\xc0")
        elif command in (0xC, 0x80000018):  # LC_LOAD_DYLIB, LC_LOAD_WEAK_DYLIB
            offset, = struct.unpack_from("<I", data, pos + 8)
            lib = data[pos+offset:pos+size].split(b"\0")[0].decode()
            if not lib.startswith(("/System/Library/", "/usr/lib/")):
                raise ValueError("External runtime dependency: " + lib)
            libraries.add(lib.split("/")[-1])
        pos += size
    if not version or (signed and not signature):
        raise ValueError("Incorrect macOS deployment target or missing code signature")
    if not {"Metal", "AppKit", "CoreAudio", "GameController", "CoreHaptics"} <= libraries:
        raise ValueError("Incomplete macOS framework linkage")
    return subtype


def verify_adhoc(data, info, resources):
    # An ad-hoc signature has no certificate or CMS signer. Check the
    # SHA-256 CodeDirectory, its special slots and every page of each slice.
    pos = 32
    for _ in range(struct.unpack_from("<I", data, 16)[0]):
        command, size = struct.unpack_from("<II", data, pos)
        if command == 0x1D:
            limit, length = struct.unpack_from("<II", data, pos + 8)
            break
        pos += size
    else:
        raise ValueError("Missing LC_CODE_SIGNATURE")
    signature = data[limit:limit + length]
    magic, total, count = struct.unpack_from(">3I", signature)
    if magic != 0xFADE0CC0 or total > len(signature):
        raise ValueError("Invalid signature")
    slots = {}
    for i in range(count):
        slot, start = struct.unpack_from(">2I", signature, 12 + i * 8)
        size, = struct.unpack_from(">I", signature, start + 4)
        if size < 8 or start + size > total:
            raise ValueError("Truncated signature slot")
        slots[slot] = signature[start:start + size]
    cd = slots[0]
    magic, size, _, flags, offset, identifier, n_special, n_code, end, width, kind, _, page_shift = (
        struct.unpack_from(">9I4B", cd))
    if (magic, size, flags & 2, width, kind, end) != (0xFADE0C02, len(cd), 2, 32, 2, limit):
        raise ValueError("Unexpected ad-hoc code directory")
    if cd[identifier:].split(b"\0")[0].decode() != plistlib.loads(info)["CFBundleIdentifier"]:
        raise ValueError("Mismatched bundle identifier")
    page = 1 << page_shift
    if n_code != (limit + page - 1) // page or n_special < 3:
        raise ValueError("Incorrect number of signed pages or special slots")

    def check(i, payload):
        start = offset + i * width
        if cd[start:start + width] != hashlib.sha256(payload).digest():
            raise ValueError(f"Incorrect code directory hash at slot {i}")
    check(-1, info)
    check(-2, slots[2])
    check(-3, resources)
    for i in range(n_code):
        check(i, data[i*page:min((i+1)*page, limit)])
    print("Verified", n_code, "signed pages and all bundle metadata")


def combine(sources, destination):
    if len(sources) == 1:
        destination.write_bytes(sources[0][1])
    elif sys.platform == "darwin":
        run("lipo", "-create", *(src for src, _, _ in sources), "-output", destination)
    else:
        # FAT_MAGIC and fat_arch are big-endian. Align both Mach-O images
        # to 16 KiB, including the slice for Intel.
        header = struct.pack(">II", 0xCAFEBABE, len(sources))
        with destination.open("wb") as output:
            pos = 16384
            for _, data, cpu in sources:
                subtype = validate_slice(data, cpu, False)
                header += struct.pack(">5I", cpu, subtype, pos, len(data), 14)
                output.seek(pos)
                output.write(data)
                pos = (output.tell() + 16383) & ~16383
            output.seek(0)
            output.write(header)
    destination.chmod(0o755)


def validate_binary(data, cpus, metadata=None):
    if len(cpus) == 1:
        validate_slice(data, next(iter(cpus)), True)
        if metadata:
            verify_adhoc(data, *metadata)
        return
    if struct.unpack_from(">II", data) != (0xCAFEBABE, len(cpus)):
        raise ValueError("Expected universal Mach-O")
    seen = set()
    for i in range(len(cpus)):
        cpu, subtype, pos, size, align = struct.unpack_from(">5I", data, 8 + 20 * i)
        if pos % (1 << align) or pos + size > len(data):
            raise ValueError("Invalid slice alignment or size")
        if cpu == ARCHES["arm64"][1] and pos % 16384:
            raise ValueError("Unaligned arm64 slice")
        if validate_slice(data[pos:pos+size], cpu, True) != subtype:
            raise ValueError("Architecture mismatch")
        if metadata:
            verify_adhoc(data[pos:pos+size], *metadata)
        seen.add(cpu)
    if seen != cpus:
        raise ValueError("Missing architecture")


def populate(folder, sources, targets, version):
    app = folder / APP
    contents = app / "Contents"
    exe = contents / "MacOS" / NAME
    resources = contents / "Resources"
    notices = resources / "docs"
    for path in (exe.parent, resources / "assets", resources / "shaders", notices):
        path.mkdir(parents=True)
    combine(sources, exe)
    info = {
        "CFBundleName": NAME,
        "CFBundleDisplayName": "ASTRA / AIRBORNE",
        "CFBundleExecutable": NAME,
        "CFBundleIdentifier": "io.github.chitsii.astra-airborne",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "CFBundlePackageType": "APPL",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleDevelopmentRegion": "ja",
        "CFBundleIconFile": "ASTRA.icns",
        "LSMinimumSystemVersion": MINIMUM,
        "LSApplicationCategoryType": "public.app-category.racing-games",
        "NSHighResolutionCapable": True,
        "GCSupportsControllerUserInteraction": True,
        "GCSupportedGameControllers": [{"ProfileName": "ExtendedGamepad"}],
        "NSPrincipalClass": "NSApplication",
        "NSLocalNetworkUsageDescription": "フレンド対戦で同じネットワークにいる対戦相手を探して接続します。",
        "NSBonjourServices": ["_astragt._udp"],
        "NSHumanReadableCopyright": "Copyright © 2026 chitsii",
    }
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    (resources / "ASTRA.icns").write_bytes(icon())
    for source, relative in runtime_files():
        if relative.suffix != ".ico":
            shutil.copyfile(source, resources / relative)
    dependency_notices(notices / "THIRD_PARTY.txt", targets, "macOS")
    shutil.copyfile(ROOT / "遊び方.txt", folder / "遊び方.txt")
    return app, exe


def sign(app, exe, cpus, rcodesign):
    if rcodesign:
        config = app.parent.parent / "empty.toml"
        config.write_text("", "utf-8")
        run(rcodesign, "sign", "-C", config, app)
        contents = app / "Contents"
        info = (contents / "Info.plist").read_bytes()
        sealed = (contents / "_CodeSignature/CodeResources").read_bytes()
        actual = {}
        for entry in (contents / "Resources").rglob("*"):
            if entry.is_file():
                with entry.open("rb") as stream:
                    actual[entry.relative_to(contents).as_posix()] = digest(stream)
        recorded = {k: v["hash2"].hex() for k, v in plistlib.loads(sealed)["files2"].items()}
        if actual != recorded:
            raise ValueError("Resource signature does not match app contents")
        validate_binary(exe.read_bytes(), cpus, (info, sealed))
    else:
        run("codesign", "--force", "--sign", "-", "--timestamp=none", app)
        run("codesign", "--verify", "--strict", "--all-architectures", "--verbose=2", app)


def archive(folder, output, exe, cpus):
    staged = output.with_suffix(".zip.partial")
    files = {}
    with zipfile.ZipFile(staged, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
        for path in sorted(folder.rglob("*")):
            if not path.is_file():
                continue
            name = path.relative_to(folder).as_posix()
            with path.open("rb") as f:
                files[name] = digest(f)
            entry = zipfile.ZipInfo.from_file(path, name)
            entry.create_system = 3
            entry.external_attr = (0o100755 if path == exe else 0o100644) << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            with path.open("rb") as f, z.open(entry, "w") as out:
                shutil.copyfileobj(f, out, 1024 * 1024)
    with zipfile.ZipFile(staged) as z:
        if sorted(z.namelist()) != sorted(files):
            raise ValueError("Archive contents changed")
        for name, value in files.items():
            with z.open(name) as stream:
                if digest(stream) != value:
                    raise ValueError("Archive mismatch: " + name)
        key = exe.relative_to(folder).as_posix()
        if (z.getinfo(key).external_attr >> 16) & 0o777 != 0o755:
            raise ValueError("Missing Unix execute bits")
        validate_binary(z.read(key), cpus)
    staged.replace(output)
    with output.open("rb") as f:
        sha = digest(f)
    print(output, len(files), "files", output.stat().st_size, "bytes", sha)
    output.with_suffix(".zip.sha256").write_text(f"{sha}  {output.name}\n", "ascii")
    files[output.name] = sha
    (WORK / (output.stem + ".json")).write_text(json.dumps(files, indent=2, ensure_ascii=False) + "\n", "utf-8")


def smoke(output):
    # Exercise the signed app after extraction, from a separate directory.
    # Redirect the profile even on early failures, before window creation.
    with tempfile.TemporaryDirectory(prefix="展開 テスト ", dir=WORK) as tmp:
        test = Path(tmp)
        run("ditto", "-x", "-k", output, test)
        app = test / APP
        run("codesign", "--verify", "--strict", "--all-architectures", "--verbose=2", app)
        log = WORK / "smoke.log"
        exe = app / "Contents/MacOS" / NAME
        home = test / "profile"
        home.mkdir()
        with log.open("wb") as f:
            result = subprocess.run([exe, "--smoke", "--metal"], cwd=test, stdout=f, stderr=f,
                                    env=dict(os.environ, HOME=str(home)), timeout=300)
        text = log.read_text("utf-8", errors="replace")
        print(text[-1400:])
        result.check_returncode()
        if "SMOKE OK" not in text or " Metal" not in text:
            raise RuntimeError("Incomplete Metal test")
        for name in ("native-home.png", "native-drive.png", "native-low.png"):
            shutil.copyfile(test / "shots" / name, WORK / name)
        run("codesign", "--verify", "--strict", "--all-architectures", app)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--universal", action="store_true", help="include arm64 and x86_64")
    parser.add_argument("--prebuilt", action="store_true", help="use already built target/<triple>/release binaries")
    parser.add_argument("--rcodesign", type=Path, help="path to rcodesign when packaging on a non-Mac host")
    parser.add_argument("--smoke", action="store_true", help="run the signed app with disposable game state on macOS")
    args = parser.parse_args()
    WORK.mkdir(parents=True, exist_ok=True)
    DIST.mkdir(exist_ok=True)
    if sys.platform != "darwin" and (not args.universal or not args.prebuilt or not args.rcodesign or args.smoke):
        parser.error("Build and play on macOS. Other hosts can package with --universal --prebuilt --rcodesign PATH.")
    arches = ("x86_64", "arm64") if args.universal else (platform.machine(),)
    targets = [ARCHES[a][0] for a in arches]
    manifest = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1",
        "--locked", "--no-deps"], cwd=ROOT))
    version = next(p["version"] for p in manifest["packages"] if p["name"] == "astra")
    if not args.prebuilt:
        flags = [s for t in targets for s in ("--target", t)]
        prefixes = [(Path.home(), "user"), (Path(os.environ.get("CARGO_HOME", Path.home()/".cargo")), "cargo"),
                    (ROOT, "astra")]
        remap = [f"--remap-path-prefix={path.resolve()}={label}" for path, label in prefixes]
        env = dict(os.environ, MACOSX_DEPLOYMENT_TARGET=MINIMUM)
        env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(remap)
        run("cargo", "build", "--locked", "--release", *flags, env=env)
    sources = []
    for arch in arches:
        target, cpu = ARCHES[arch]
        path = Path(manifest["target_directory"]) / target / "release/astra"
        data = path.read_bytes()
        validate_slice(data, cpu, False)
        sources.append((path, data, cpu))
    suffix = "Universal" if args.universal else arches[0]
    with tempfile.TemporaryDirectory(prefix="mac-", dir=WORK) as tmp:
        folder = Path(tmp) / "package"
        app, exe = populate(folder, sources, targets, version)
        cpus = {s[2] for s in sources}
        sign(app, exe, cpus, args.rcodesign.resolve() if args.rcodesign else None)
        output = DIST / f"ASTRA-macOS-{suffix}.zip"
        archive(folder, output, exe, cpus)
        if args.smoke:
            smoke(output)


if __name__ == "__main__":
    main()
