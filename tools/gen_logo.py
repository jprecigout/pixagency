"""Generates the Pixagency logo SVG files from its pixel grid.

The logo is a "P" drawn on a 7x7 grid (design: "Logo Pixagency" in Claude
Design): the accent eye watches the agents, and the accent pixel at the
bottom signals an active session.

Usage, from the repository root:
    python3 tools/gen_logo.py

Writes crates/web/assets/logo.svg (dark backgrounds) and
crates/web/assets/favicon.svg (small sizes). Then regenerate the PNG versions
with tools/render_logo_png.py.
"""

from pathlib import Path

# "#" = letter, "A" = accent, "." = empty.
GRID = [
    "#####..",
    "##AA##.",
    "##AA##.",
    "#####..",
    "##.....",
    "##.....",
    "##...A.",
]

INK = "#15171E"  # dark brand colour
PAPER = "#F4F5F7"  # light brand colour
ACCENT = "#F5C518"  # signal colour

ASSETS = Path(__file__).resolve().parent.parent / "crates/web/assets"


def rects(letter: str, accent: str | None, offset: int = 0) -> list[str]:
    """Returns one <rect> per horizontal run of a colour of the grid.

    `accent=None` draws the accent cells empty (used when the background
    itself is the accent colour).
    """
    colors = {"#": letter, "A": accent}
    out = []
    for y, row in enumerate(GRID):
        x = 0
        while x < len(row):
            cell = row[x]
            start = x
            # Merge runs of the same cell to keep the file small.
            while x < len(row) and row[x] == cell:
                x += 1
            # "." (empty) and a disabled accent have no colour: nothing drawn.
            color = colors.get(cell)
            if color:
                out.append(
                    f'<rect x="{start + offset}" y="{y + offset}" '
                    f'width="{x - start}" height="1" fill="{color}"/>'
                )
    return out


def svg(view: int, body: list[str]) -> str:
    """Wraps rects in an SVG document with a square viewBox."""
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {view} {view}">\n'
        "  <title>Pixagency</title>\n  " + "\n  ".join(body) + "\n</svg>\n"
    )


def main() -> None:
    """Writes the logo and the favicon."""
    # Logo for dark backgrounds (header): light letter, accent eye and pixel.
    logo = ['<g shape-rendering="crispEdges">', *rects(PAPER, ACCENT), "</g>"]
    (ASSETS / "logo.svg").write_text(svg(7, logo), encoding="utf-8")

    # Favicon: dark letter on a rounded accent square, readable at 16-32 px.
    favicon = [
        f'<rect width="11" height="11" rx="2.4" fill="{ACCENT}"/>',
        '<g shape-rendering="crispEdges">',
        *rects(INK, None, offset=2),
        "</g>",
    ]
    (ASSETS / "favicon.svg").write_text(svg(11, favicon), encoding="utf-8")


if __name__ == "__main__":
    main()
