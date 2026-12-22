"""Affiche les notes d'une version, lues dans CHANGELOG.md."""

import pathlib
import re
import sys

version = sys.argv[1]
text = pathlib.Path("CHANGELOG.md").read_text(encoding="utf-8")
found = re.search(rf"^## {re.escape(version)}\b[^\n]*\n(.*?)(?=^## |\Z)", text, re.M | re.S)
if not found or not found[1].strip():
    sys.exit(f"CHANGELOG.md ne décrit pas la version {version}")
print(found[1].strip())
