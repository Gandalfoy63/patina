#!/usr/bin/env python3
"""Renders the logo's intro to video for every logo type.

Reads the shapes from packages/ui/src/brand/geometry.ts and the motion from
packages/ui/src/brand/logo.css, so the renders always match what the apps
play. Frames come from headless Chromium, frozen at each moment through the
Web Animations API, and ffmpeg encodes them.

Writes to brand/intro/: <type>.webm (transparent), <type>.mp4 and <type>.gif
on navy, and intro.html, the page the frames are taken from.

Usage: pnpm brand:intro   (needs chromium and ffmpeg on the PATH)
"""

import concurrent.futures
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
BRAND = ROOT / "packages/ui/src/brand"
OUT = ROOT / "brand/intro"

FPS = 30
# The intro ends at 1.62 s; the rest holds the finished logo before a loop.
DURATION_MS = 2400
BRAND_COLOUR = "#65bff4"  # --sky-400
TEXT_COLOUR = "#d8e3eb"  # --navy-100, the dark theme's text
NAVY = "#0f151f"  # --navy-950
EASE_STANDARD = "cubic-bezier(0.2, 0, 0, 1)"
SCALE = 2  # output pixels per logo unit
RENDER_TIMEOUT_SECONDS = 60
PARALLEL_RENDERS = 6

# name -> (viewBox, output width, output height): padding leaves room for the knock.
TYPES = {
    "mark": ("0 0 256 256", 512, 512),
    "full": ("16 0 565 256", 1130, 512),
    "app-icon": ("0 0 1024 1024", 512, 512),
}


def read_geometry() -> dict:
    source = (BRAND / "geometry.ts").read_text()

    def constant(name: str) -> str:
        match = re.search(rf'{name} =\s*"([^"]+)"', source)
        if not match:
            sys.exit(f"geometry.ts has no {name}")
        return match.group(1)

    letters = re.findall(r'/\* \w \*/ "([^"]+)"', source)
    streaks = [
        tuple(float(value) for value in match)
        for match in re.findall(
            r"\{ x: (-?[\d.]+), y: (-?[\d.]+), width: (-?[\d.]+), opacity: (-?[\d.]+) \}", source
        )
    ]
    if len(letters) != 5 or len(streaks) != 3:
        sys.exit("geometry.ts no longer has 5 letters and 3 streaks: update this script")
    return {
        "cartridge": constant("CARTRIDGE"),
        "p": constant("LETTER_P"),
        "word_transform": constant("WORD_TRANSFORM"),
        "letters": letters,
        "streaks": streaks,
    }


def mark_svg(geometry: dict, prefix: str) -> str:
    bounds = 'x="-640" y="-320" width="1280" height="896"'
    streaks = "".join(
        f'<rect x="{x:g}" y="{y:g}" width="{width:g}" height="8" rx="4" opacity="{opacity:g}"/>'
        for x, y, width, opacity in geometry["streaks"]
    )
    return f"""
      <defs>
        <mask id="{prefix}-hole" maskUnits="userSpaceOnUse" {bounds}>
          <rect {bounds} fill="white"/>
          <path class="patina-logo-fly" fill-rule="evenodd" d="{geometry["p"]}" fill="black"/>
        </mask>
        <mask id="{prefix}-outside" maskUnits="userSpaceOnUse" {bounds}>
          <rect {bounds} fill="white"/>
          <path d="{geometry["cartridge"]}" fill="black"/>
        </mask>
      </defs>
      <g class="patina-logo-knock">
        <path class="patina-logo-shell fill-brand" d="{geometry["cartridge"]}" mask="url(#{prefix}-hole)"/>
      </g>
      <g mask="url(#{prefix}-outside)">
        <g class="patina-logo-fly fill-brand">
          <g class="patina-logo-streaks">{streaks}</g>
          <path fill-rule="evenodd" d="{geometry["p"]}"/>
        </g>
      </g>"""


def word_svg(geometry: dict) -> str:
    letters = "".join(
        f'<path class="patina-logo-letter" style="--patina-letter: {index}" fill-rule="evenodd" d="{letter}"/>'
        for index, letter in enumerate(geometry["letters"])
    )
    return f"""
      <defs><clipPath id="word-clip"><rect x="200" y="0" width="360" height="176"/></clipPath></defs>
      <g clip-path="url(#word-clip)">
        <g transform="{geometry["word_transform"]}" class="fill-fg">{letters}</g>
      </g>"""


def page(geometry: dict) -> str:
    motion = (BRAND / "logo.css").read_text()
    mark = mark_svg(geometry, "mark")
    full = mark_svg(geometry, "full") + word_svg(geometry)
    icon = f"""
      <defs><clipPath id="tile"><rect x="64" y="64" width="896" height="896" rx="200"/></clipPath></defs>
      <rect x="64" y="64" width="896" height="896" rx="200" fill="{NAVY}"/>
      <g clip-path="url(#tile)"><g transform="translate(140.8 140.8) scale(2.9)">{mark_svg(geometry, "icon")}</g></g>"""
    drawings = {"mark": mark, "full": full, "app-icon": icon}
    stages = "\n".join(
        f'<svg id="{name}" class="patina-logo-intro" viewBox="{view_box}" width="{width}" height="{height}">'
        f"{drawings[name]}</svg>"
        for name, (view_box, width, height) in TYPES.items()
    )
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Patina logo intro</title>
<style>
  :root {{ --ease-standard: {EASE_STANDARD}; }}
  html, body {{ margin: 0; background: transparent; }}
  body.preview {{ background: {NAVY}; display: flex; flex-wrap: wrap; gap: 32px; padding: 32px; }}
  body:not(.preview) svg {{ display: none; }}
  body:not(.preview) svg.shown {{ display: block; }}
  .fill-brand {{ fill: {BRAND_COLOUR}; }}
  .fill-fg {{ fill: {TEXT_COLOUR}; }}
{motion}
</style>
</head>
<body>
{stages}
<script>
  // ?type=full&t=700 shows one type frozen at 700 ms, for rendering.
  // With no parameters, every type plays; click one to replay it.
  const params = new URLSearchParams(location.search);
  const type = params.get("type");
  if (type === null) {{
    document.body.classList.add("preview");
    for (const svg of document.querySelectorAll("svg")) {{
      svg.addEventListener("click", () => svg.replaceWith(svg.cloneNode(true)));
    }}
  }} else {{
    document.getElementById(type).classList.add("shown");
    for (const animation of document.getAnimations()) {{
      animation.pause();
      animation.currentTime = Number(params.get("t"));
    }}
  }}
</script>
</body>
</html>
"""


def render_frame(chromium: str, html: pathlib.Path, name: str, width: int, height: int,
                 index: int, frames: pathlib.Path) -> None:
    time_ms = index * 1000 / FPS
    subprocess.run(
        [chromium, "--headless=new", "--disable-gpu", "--no-sandbox", "--hide-scrollbars",
         "--default-background-color=00000000", f"--window-size={width},{height}",
         "--virtual-time-budget=500", f"--screenshot={frames / f'{index:04d}.png'}",
         f"{html.as_uri()}?type={name}&t={time_ms:.1f}"],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        timeout=RENDER_TIMEOUT_SECONDS,
    )


def encode(name: str, width: int, height: int, frames: pathlib.Path) -> None:
    pattern = str(frames / "%04d.png")
    on_navy = f"color=c=0x{NAVY[1:]}:s={width}x{height}:r={FPS}[bg];[bg][0:v]overlay=shortest=1"
    ffmpeg = ["ffmpeg", "-y", "-loglevel", "error", "-framerate", str(FPS), "-i", pattern]
    subprocess.run(ffmpeg + ["-c:v", "libvpx-vp9", "-pix_fmt", "yuva420p", "-b:v", "0", "-crf", "30",
                             str(OUT / f"{name}.webm")], check=True)
    subprocess.run(ffmpeg + ["-filter_complex", f"{on_navy},format=yuv420p", "-c:v", "libx264",
                             "-crf", "18", "-movflags", "+faststart", str(OUT / f"{name}.mp4")], check=True)
    subprocess.run(ffmpeg + ["-filter_complex",
                             f"{on_navy},scale=iw/2:-1:flags=lanczos,split[a][b];"
                             "[a]palettegen=max_colors=64[p];[b][p]paletteuse=dither=none",
                             str(OUT / f"{name}.gif")], check=True)


def main() -> None:
    chromium = shutil.which("chromium") or shutil.which("google-chrome-stable") or shutil.which("google-chrome")
    if not chromium or not shutil.which("ffmpeg"):
        sys.exit("needs chromium (or google-chrome) and ffmpeg on the PATH")
    OUT.mkdir(parents=True, exist_ok=True)
    html = OUT / "intro.html"
    html.write_text(page(read_geometry()))
    frame_count = DURATION_MS * FPS // 1000
    for name, (_, width, height) in TYPES.items():
        with tempfile.TemporaryDirectory() as temp:
            frames = pathlib.Path(temp)
            with concurrent.futures.ThreadPoolExecutor(PARALLEL_RENDERS) as pool:
                jobs = [pool.submit(render_frame, chromium, html, name, width, height, index, frames)
                        for index in range(frame_count)]
                for job in jobs:
                    job.result()
            encode(name, width, height, frames)
        print(f"brand/intro/{name}: webm, mp4, gif")


if __name__ == "__main__":
    main()
