"""Builds assets/licenses.txt: the licenses of everything the exe contains.

Usage: python licenses/make.py (after cargo fetch and npm ci)
"""

import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).parent
ROOT = HERE.parent
FONTS = ROOT / "node_modules" / "@fontsource-variable"
PREFIXES = ("LICEN", "COPYING", "NOTICE", "UNLICENSE")

# Licenses missing from the packages, copied by hand into this folder.
MISSING = {"webview2-com": "webview2-com.txt", "webview2-com-sys": "webview2-com.txt"}
OTHERS = {
    "Vocal Variometer (GPL-3.0-only)": ROOT / "LICENSE",
    "Rust standard library (MIT OR Apache-2.0)": HERE / "rust-std.txt",
    "Microsoft WebView2 SDK": HERE / "webview2-sdk.txt",
    "Bricolage Grotesque font (OFL-1.1)": FONTS / "bricolage-grotesque" / "LICENSE",
    "Instrument Sans font (OFL-1.1)": FONTS / "instrument-sans" / "LICENSE",
    "JetBrains Mono font (OFL-1.1)": FONTS / "jetbrains-mono" / "LICENSE",
}


def linked_packages():
    """Packages present in the Windows exe: no build tools, no macros."""
    command = "cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc"
    data = json.loads(subprocess.check_output(command.split(), cwd=ROOT))
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    root = data["resolve"]["root"]
    seen, todo = set(), [root]
    while todo:
        current = todo.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            macro = any("proc-macro" in t["kind"] for t in packages[dep["pkg"]]["targets"])
            if not macro and any(k["kind"] is None for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    return [packages[i] for i in seen - {root}]


def license_files(package):
    folder = pathlib.Path(package["manifest_path"]).parent
    found = [f for f in sorted(folder.iterdir()) if f.is_file() and f.name.upper().startswith(PREFIXES)]
    if not found and package["name"] in MISSING:
        found = [HERE / MISSING[package["name"]]]
    if not found:
        sys.exit(f"No license found for {package['name']}: add it to licenses/")
    return found


def main():
    texts = {}  # text without layout -> (text, components)

    def add(name, file):
        text = file.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip("\n")
        texts.setdefault(" ".join(text.split()), (text, set()))[1].add(name)

    for name, file in OTHERS.items():
        add(name, file)
    for package in sorted(linked_packages(), key=lambda p: (p["name"], p["version"])):
        for file in license_files(package):
            add(f"{package['name']} {package['version']} ({package['license']})", file)

    line = "=" * 72
    blocks = [
        "\n".join([line, *sorted(names), line, "", text, ""])
        for text, names in texts.values()
    ]
    output = "\n".join(blocks)
    (ROOT / "assets" / "licenses.txt").write_bytes(output.encode("utf-8"))
    print("licenses.txt", len(output))


if __name__ == "__main__":
    main()
