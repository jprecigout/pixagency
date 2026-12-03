"""Generates the Pixagency pixel-art logo as an SVG of 1x1 rects.

Usage: python3 tools/gen_logo.py crates/web/assets/logo.svg

Edit the PIXELS grid below and re-run the script to change the logo, then
regenerate the PNG versions with tools/render_logo_png.py.
"""
import sys
from pathlib import Path

# 16x16 pixel map: a monitor whose screen shows a friendly agent face,
# and a small "!" speech bubble (an agent waiting for you), as in the office.
PIXELS = [
    "...........OOOOO",
    "...........OBYBO",
    "...........OBYBO",
    "...........OBBBO",
    ".OOOOOOOOOOOBYBO",
    ".OEEEEEEEEEOOOOO",
    ".OESSSSSSSSEOO..",
    ".OESGGSSGGSEO...",
    ".OESGGSSGGSEO...",
    ".OESSSSSSSSEO...",
    ".OEGSSSSSSGEO...",
    ".OESGGGGGGSEO...",
    ".OEEEEEEEEEEO...",
    ".OOOOOOOOOOOO...",
    ".....OWWO.......",
    "...OWWWWWWO.....",
]
COLORS = {
    "O": "#1a1424",  # outline
    "E": "#454a60",  # monitor bezel
    "S": "#2b2240",  # screen
    "G": "#4cd98a",  # agent face (running green)
    "B": "#f7f4ea",  # speech bubble, as in the office
    "Y": "#ffc94d",  # "!" (waiting amber)
    "W": "#b86f3c",  # wooden stand
}
assert all(len(row) == 16 for row in PIXELS) and len(PIXELS) == 16



def render_svg() -> str:
    """Returns the logo as SVG markup, one rect per horizontal run of a colour."""
    rects = []
    for y, row in enumerate(PIXELS):
        x = 0
        while x < 16:
            c = row[x]
            if c == ".":
                x += 1
                continue
            # Merge horizontal runs of the same colour to keep the file small.
            start = x
            while x < 16 and row[x] == c:
                x += 1
            rects.append(
                f'<rect x="{start}" y="{y}" width="{x - start}" height="1" fill="{COLORS[c]}"/>'
            )
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" '
        'shape-rendering="crispEdges">\n'
        "  <title>Pixagency</title>\n  "
        + "\n  ".join(rects)
        + "\n</svg>\n"
    )


def main() -> None:
    """Writes the SVG to the path given on the command line."""
    if len(sys.argv) != 2:
        sys.exit("usage: python3 tools/gen_logo.py <output.svg>")
    Path(sys.argv[1]).write_text(render_svg(), encoding="utf-8")


if __name__ == "__main__":
    main()
