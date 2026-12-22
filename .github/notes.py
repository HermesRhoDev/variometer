"""Prints the notes of a version, read from CHANGELOG.md."""

import pathlib
import re
import sys

version = sys.argv[1]
text = pathlib.Path("CHANGELOG.md").read_text(encoding="utf-8")
found = re.search(rf"^## {re.escape(version)}\b[^\n]*\n(.*?)(?=^## |\Z)", text, re.M | re.S)
if not found or not found[1].strip():
    sys.exit(f"CHANGELOG.md does not describe version {version}")
print(found[1].strip())
