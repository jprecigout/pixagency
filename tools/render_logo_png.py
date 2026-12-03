"""Renders the PNG versions of the Pixagency logo from logo.svg.

Produces:
- crates/web/assets/apple-touch-icon.png (180x180 home screen icon);
- docs/images/logo.png (dark version of the logo with the name, for the README).

Requires Python Playwright with Chromium:
    pip install playwright && playwright install chromium
Usage, from the repository root:
    python3 tools/render_logo_png.py
"""

import base64
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates/web/assets"
SVG = ASSETS / "logo.svg"
FONT = ASSETS / "fonts/space-grotesk-700.woff2"
TOUCH_ICON = ASSETS / "apple-touch-icon.png"
README_LOGO = ROOT / "docs/images/logo.png"

INK = "#15171E"
PAPER = "#F4F5F7"


def main() -> None:
    """Renders both PNG files with a headless browser."""
    svg = SVG.read_text(encoding="utf-8").replace("<svg ", '<svg width="100%" height="100%" ')
    font = base64.b64encode(FONT.read_bytes()).decode()

    # 98 px = 7 grid cells x 14: whole-number scale, about 56 % of the icon as
    # in the design. iOS rounds the corners itself, so the background is square.
    touch = (
        f'<body style="margin:0;background:{INK};width:180px;height:180px;'
        f'display:grid;place-items:center"><div style="width:98px;height:98px">{svg}</div></body>'
    )
    # Dark version of the logo: icon 84 px (7 x 12) and name at 64 px, as in the design.
    banner = f"""<style>@font-face{{font-family:SG;font-weight:700;
src:url(data:font/woff2;base64,{font})}}</style>
<body style="margin:0;background:transparent;display:inline-block">
<div style="display:inline-flex;align-items:center;gap:22px;padding:40px 56px;
background:{INK};border-radius:20px">
<div style="width:84px;height:84px">{svg}</div>
<div style="font-family:SG;font-weight:700;font-size:64px;color:{PAPER};
letter-spacing:-0.03em;line-height:1">pixagency</div>
</div></body>"""

    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 180, "height": 180})
        page.set_content(touch)
        page.screenshot(path=str(TOUCH_ICON))
        page = browser.new_page(viewport={"width": 900, "height": 300}, device_scale_factor=2)
        page.set_content(banner)
        # Wait for the embedded font before taking the picture.
        page.evaluate("document.fonts.ready")
        page.locator("body").screenshot(path=str(README_LOGO), omit_background=True)
        browser.close()


if __name__ == "__main__":
    main()
