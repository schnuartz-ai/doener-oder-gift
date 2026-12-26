"""Compile the hand-drawn game controls and Lilita glyphs with Chromium."""
from base64 import b64encode, b64decode
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).parent
font = (root.parent / 'platz-da/schriften/lilita.woff2').read_bytes()
with sync_playwright() as pw:
    browser = pw.chromium.launch(headless=True)
    data, chars, widths = browser.new_page().evaluate(
        (root / 'ui.js').read_text(encoding='utf8'),
        'data:font/woff2;base64,' + b64encode(font).decode())
    browser.close()
(root / 'stage/assets/ui.png').write_bytes(b64decode(data.split(',')[1]))
(root / 'src/font.rs').write_text(
    f'pub const CHARS: &str = "{chars}";\npub const WIDTHS: &[u8] = &{widths};\n',
    encoding='utf8')
