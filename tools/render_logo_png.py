"""Renders the PNG versions of the Pixagency logo from logo.svg.

Produces:
- crates/web/assets/apple-touch-icon.png (180x180 home screen icon);
- docs/images/logo.png (logo with name and tagline, for the README).

Requires Python Playwright with Chromium:
    pip install playwright && playwright install chromium
Usage, from the repository root:
    python3 tools/render_logo_png.py
"""

import base64
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
SVG = ROOT / "crates/web/assets/logo.svg"
FONT = ROOT / "crates/web/assets/fonts/press-start-2p.woff2"
TOUCH_ICON = ROOT / "crates/web/assets/apple-touch-icon.png"
README_LOGO = ROOT / "docs/images/logo.png"

# Colours of the interface (see crates/web/assets/style.css).
BG = "#1a1424"
PANEL = "#2b2240"
EDGE = "#120d1a"
TEXT = "#efeaf8"
MUTED = "#a49cba"


def main() -> None:
    """Renders both PNG files with a headless browser."""
    svg = SVG.read_text(encoding="utf-8").replace("<svg ", '<svg width="100%" height="100%" ')
    font = base64.b64encode(FONT.read_bytes()).decode()

    # 128 px = 16 logo pixels x 8: whole-number scale, centred on the background.
    touch = (
        f'<body style="margin:0;background:{BG};width:180px;height:180px;'
        f'display:grid;place-items:center"><div style="width:128px;height:128px">{svg}</div></body>'
    )
    # 144 px = 16 x 9 for the README logo, next to the name in the pixel font.
    banner = f"""<style>@font-face{{font-family:P;src:url(data:font/woff2;base64,{font})}}</style>
<body style="margin:0;padding:0 12px 12px 0;background:transparent;display:inline-block">
<div style="display:inline-flex;align-items:center;gap:32px;padding:28px 44px 28px 36px;
background:{PANEL};border:6px solid {EDGE};box-shadow:10px 10px 0 {EDGE}">
<div style="width:144px;height:144px">{svg}</div>
<div><div style="font-family:P;font-size:44px;color:{TEXT};text-shadow:5px 5px 0 {EDGE};
letter-spacing:4px">PIXAGENCY</div>
<div style="font-family:P;font-size:14px;color:{MUTED};margin-top:20px">vos agents IA au travail</div>
</div></div></body>"""

    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 180, "height": 180})
        page.set_content(touch)
        page.screenshot(path=str(TOUCH_ICON))
        page = browser.new_page(viewport={"width": 1000, "height": 320})
        page.set_content(banner)
        # Wait for the embedded font before taking the picture.
        page.evaluate("document.fonts.ready")
        page.locator("body").screenshot(path=str(README_LOGO), omit_background=True)
        browser.close()


if __name__ == "__main__":
    main()
