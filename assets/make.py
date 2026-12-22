"""Builds index.html and overlay.html, the pages embedded in the app.

Usage: python assets/make.py [fonts folder]
"""

import base64
import html
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).parent
DEFAULT_FONTS = HERE.parent / "node_modules" / "@fontsource-variable"

# (CSS name, package, file, weights)
FONTS = [
    ("Bricolage Grotesque", "bricolage-grotesque", "bricolage-grotesque-latin-opsz-normal.woff2", "200 800"),
    ("Instrument Sans", "instrument-sans", "instrument-sans-latin-wght-normal.woff2", "400 700"),
    ("JetBrains Mono", "jetbrains-mono", "jetbrains-mono-latin-wght-normal.woff2", "100 800"),
]
APP_CSS = (
    ".mini.floating{position:fixed;inset:0;height:auto;z-index:10}"
    ".mini button{padding:6px 16px;font-size:.78rem;margin-top:4px}"
    ".top{flex-wrap:wrap;justify-content:flex-end}"
    ".update{position:fixed;right:24px;bottom:24px;z-index:5;display:flex;flex-wrap:wrap;gap:12px;"
    "align-items:center;max-width:calc(100vw - 48px);padding:16px 18px;border-radius:18px;"
    "background:var(--bg);color:var(--ink);border:1.5px solid var(--accent);"
    "box-shadow:0 8px 30px rgba(0,0,0,.3)}"
    ".update[hidden]{display:none}"
    "#about{width:min(760px,90vw);height:80vh;padding:24px;border:0;border-radius:24px;"
    "background:var(--panel);color:var(--on)}"
    "#about[open]{display:flex;flex-direction:column;gap:14px}#about::backdrop{background:rgba(0,0,0,.6)}"
    "#about h2{margin:0;font-family:var(--f-disp)}#about p{margin:0;font-size:.85rem}"
    "#about pre{flex:1;overflow:auto;margin:0;padding:14px;border-radius:12px;background:var(--field);"
    "font-family:var(--f-mono);font-size:.7rem;white-space:pre-wrap}"
    "#about div{display:flex;gap:12px;justify-content:flex-end}"
)


def read(name):
    return (HERE / name).read_text(encoding="utf-8")


def write(name, text):
    (HERE / name).write_bytes(text.encode("utf-8"))
    print(name, len(text))


def replace_once(text, old, new):
    """Replaces a marker, which must be present exactly once."""
    if text.count(old) != 1:
        sys.exit(f"Missing or duplicate marker: {old}")
    return text.replace(old, new)


def inline_scripts(page):
    """Embeds the files loaded with <script src="…">."""
    return re.sub(
        r'<script src="([^"]+)"></script>',
        lambda match: f"<script>\n{read(match[1])}</script>",
        page,
    )


def font_css(fonts):
    def face(family, package, file, weights):
        data = base64.b64encode((fonts / package / "files" / file).read_bytes()).decode()
        return (
            f"@font-face{{font-family:'{family}';font-weight:{weights};font-display:swap;"
            f"src:url(data:font/woff2;base64,{data}) format('woff2')}}"
        )

    return "".join(face(*font) for font in FONTS)


def main():
    fonts = font_css(pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_FONTS)

    # Fonts are embedded: the pages never contact a server.
    page = re.sub(r"<link\b[^>]*fonts\.g(?:oogleapis|static)\.com[^>]*>\s*", "", read("source.html"))
    page = inline_scripts(page)
    page = replace_once(page, "</style>", fonts + APP_CSS + "</style>")
    page = replace_once(page, "/* @overlay_host */", read("overlay_host.js"))
    page = replace_once(page, "<!-- @pip_host -->", f"<script>\n{read('pip_host.js')}</script>")
    page = replace_once(page, "<!-- @update_host -->", f"<script>\n{read('update_host.js')}</script>")
    about = replace_once(read("about.html"), "@licenses", html.escape(read("licenses.txt"), quote=False))
    script = f"<script>\n{read('about_host.js')}</script>"
    page = replace_once(page, "<!-- @about_host -->", about + script)
    write("index.html", page)

    overlay = inline_scripts(read("overlay_template.html"))
    write("overlay.html", replace_once(overlay, "/*FONTS*/", fonts))


if __name__ == "__main__":
    main()
