"""Drives the browser demo like a user. Usage: python web/tests/demo_test.py [url]"""
import sys
from playwright.sync_api import sync_playwright

URL = sys.argv[1] if len(sys.argv) > 1 else "https://sanatladkat.github.io/knotwork/"
failed = 0


def check(name, cond, detail=""):
    global failed
    print("ok  " if cond else "FAIL", name, "" if cond else detail)
    failed += 0 if cond else 1


with sync_playwright() as p:
    browser = p.chromium.launch()
    page = browser.new_page(viewport={"width": 1200, "height": 700})
    errors = []
    page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.goto(URL)
    page.wait_for_function("document.getElementById('status').textContent.length > 0")
    status = lambda: page.locator("#status").inner_text()

    check("loads with no console errors", not errors, errors)
    check("fan example runs", status() == "16 points, 8 lines", status())
    check("three sliders", page.locator("#sliders input[type=range]").count() == 3)

    # slider changes the geometry
    page.locator("#sliders input[type=range]").nth(2).fill("10")
    page.wait_for_function("document.getElementById('status').textContent.includes('12 lines')")
    check("divisions slider -> 12 lines", "12 lines" in status(), status())
    check("graph text follows the slider", '"value": 10' in page.locator("#graph").input_value())

    # dragging rotates the view
    canvas = page.locator("#view")
    before = canvas.screenshot()
    box = canvas.bounding_box()
    page.mouse.move(box["x"] + 600, box["y"] + 300)
    page.mouse.down()
    page.mouse.move(box["x"] + 700, box["y"] + 360, steps=5)
    page.mouse.up()
    check("dragging changes the view", canvas.screenshot() != before)
    before = canvas.screenshot()
    page.mouse.move(box["x"] + 600, box["y"] + 300)
    page.mouse.wheel(0, -300)
    page.wait_for_timeout(200)
    check("wheel zooms", canvas.screenshot() != before)

    # search and add a component
    page.fill("#q", "divide evenly")
    page.wait_for_selector("#hits li")
    first = page.locator("#hits li b").first.inner_text()
    check("search ranks range first", first.startswith("range"), first)
    page.locator("#hits li").first.click()
    check("clicking a hit adds the node", '"range_1"' in page.locator("#graph").input_value())

    # a made-up component is refused with a suggestion
    page.fill("#graph", '{"nodes":[{"id":"a","component":"distnce"}],"wires":[]}')
    page.wait_for_function("document.getElementById('status').className === 'err'")
    check("made-up component is refused", "distance" in status(), status())

    # broken JSON is reported, not crashed
    page.fill("#graph", '{"nodes": [')
    page.wait_for_function("document.getElementById('status').textContent.startsWith('not valid JSON')")
    check("broken JSON is reported", True)

    # other example
    page.select_option("#example", "stairs")
    page.wait_for_function("document.getElementById('status').className !== 'err'")
    check("stairs example runs", "lines" in status() and page.locator("#sliders input[type=range]").count() == 3, status())
    check("still no console errors", not errors, errors)
    browser.close()

sys.exit(1 if failed else 0)
