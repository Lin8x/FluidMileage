#!/usr/bin/env python3
"""Fill every packaging template with a release's version and SHA-256 hashes.

    scripts/render-manifests.py VERSION path/to/SHA256SUMS [--out dist/manifests]

Hashes come only from SHA256SUMS (which CI signs), never from re-downloading.
Writes rendered copies to --out.
"""
import argparse, datetime, pathlib, re, shutil, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEMPLATES = [
    "packaging/linux/io.github.lin8x.fluidmileage.metainfo.xml",
    "packaging/flatpak/io.github.lin8x.fluidmileage.yml",
    "packaging/snap/snapcraft.yaml",
    "packaging/aur/fluidmileage-bin/PKGBUILD",
    "packaging/rpm/fluidmileage.spec",
    "packaging/winget/Lin8x.FluidMileage.yaml",
    "packaging/winget/Lin8x.FluidMileage.installer.yaml",
    "packaging/winget/Lin8x.FluidMileage.locale.en-US.yaml",
    "packaging/scoop/fluidmileage.json",
    "packaging/chocolatey/fluidmileage.nuspec",
    "packaging/chocolatey/tools/chocolateyinstall.ps1",
]


def parse_sums(path):
    sums = {}
    for line in pathlib.Path(path).read_text().splitlines():
        m = re.match(r"^([0-9a-f]{64})\s+\*?(.+)$", line.strip())
        if m:
            sums[m.group(2)] = m.group(1)
    return sums


def render(text, version, sums, strict):
    today = datetime.date.today()
    text = (text.replace("@VERSION@", version)
                .replace("@DATE@", today.isoformat())
                .replace("@RPMDATE@", today.strftime("%a %b %d %Y")))

    def sub(m):
        name = m.group(2)
        if name not in sums:
            if strict:
                sys.exit(f"{name} is not in SHA256SUMS")
            return "0" * 64
        return sums[name].upper() if m.group(1) == "SHA256U" else sums[name]

    return re.sub(r"@(SHA256U?):([^@]+)@", sub, text)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("version")
    p.add_argument("sums")
    p.add_argument("--out", default="dist/manifests")
    p.add_argument("--lenient", action="store_true", help="allow assets missing from SHA256SUMS (local testing)")
    a = p.parse_args()
    version = a.version.lstrip("v")
    sums = parse_sums(a.sums)
    out = pathlib.Path(a.out)
    for t in TEMPLATES:
        src = ROOT / t
        dst = out / pathlib.Path(t).relative_to("packaging")
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_text(render(src.read_text(), version, sums, not a.lenient))
    # Files the Flatpak manifest references by relative path.
    for extra in ["packaging/linux/io.github.lin8x.fluidmileage.desktop", "packaging/chocolatey/tools/chocolateyuninstall.ps1", "packaging/chocolatey/tools/VERIFICATION.txt"]:
        dst = out / pathlib.Path(extra).relative_to("packaging")
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / extra, dst)

    print(f"Rendered {len(TEMPLATES)} manifests for {version} into {out}")


if __name__ == "__main__":
    main()
