"""Run after a release build. Add --capture to regenerate the README media."""
from base64 import urlsafe_b64decode
import json
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from urllib.parse import urlsplit
import os
import sys


class Site(SimpleHTTPRequestHandler):
    def do_HEAD(self):
        self.serve(head=True)

    def do_GET(self):
        self.serve(head=False)

    def serve(self, head):
        if not self.path.startswith("/pack-fit/"):
            return self.send_error(404)
        self.path = self.path[len("/pack-fit"):]
        self.directory = "dist"
        if head:
            super().do_HEAD()
        else:
            super().do_GET()

    def log_message(self, *args):
        pass


def run(p, url, width, height, fallback=False):
    args = ["--disable-webgl"] if fallback else ["--enable-unsafe-swiftshader"]
    browser = p.chromium.launch(executable_path=os.getenv("CHROMIUM"), args=args)
    page = browser.new_page(viewport={"width": width, "height": height}, is_mobile=width < 600,
                            has_touch=width < 600)
    page.set_default_timeout(4500)
    failures = []
    requests = []
    page.on("console", lambda msg: failures.append(msg.text) if msg.type == "error" else None)
    page.on("pageerror", lambda err: failures.append(str(err)))
    page.on("request", lambda req: requests.append(req.url))
    page.on("requestfailed", lambda req: failures.append(req.failure))
    page.on("response", lambda res: failures.append(res.status) if res.status >= 400 else None)

    def check():
        dims = page.evaluate("""() => {
            const r=document.documentElement;
            return [r.scrollWidth,r.scrollHeight,r.clientWidth,r.clientHeight]
        }""")
        assert dims[0] <= dims[2] == width and dims[1] <= dims[3] == height, dims
        assert not failures, failures
        assert all(r.startswith(url) for r in requests), requests
        print("viewport", dims, "fallback", fallback, "requests", sorted({urlsplit(r).path for r in requests}),
              "errors", failures, flush=True)

    page.goto(url, wait_until="networkidle")
    check()
    assert page.inner_text("h1") == "기내 OK"
    assert ("2D" in page.inner_text("#mode")) == fallback
    name = "mobile" if width < 600 else "desktop"
    if "--capture" in sys.argv and not fallback:
        page.screenshot(path=f"docs/{name}.png")
    if fallback and "--capture" in sys.argv:
        page.screenshot(path="docs/fallback.png")
    def click(action, parent=""):
        page.locator(f"{parent} [data-act='{action}']:visible").first.click()

    def fill(key, value, parent=""):
        target = page.locator(f"{parent} [data-key='{key}']:visible")
        target.fill(str(value))
        target.press("Tab")

    def verdict(text):
        actual = page.inner_text("h1")
        assert actual == text, (actual, text)
        assert page.locator("#status p").count() == page.locator("#status small").count() == 1

    def close():
        page.locator("dialog .done").click()
        assert not page.locator("dialog").is_visible()

    recording = "--capture" in sys.argv and width == 1280 and not fallback
    frames, delays = [], []

    def frame(ms=110):
        if recording:
            from PIL import Image
            from io import BytesIO
            frames.append(Image.open(BytesIO(page.screenshot())).convert("RGB"))
            delays.append(ms)

    if width == 390:
        click("settings")
        click("expand", "dialog")
        close()
        verdict("크기 초과")
        click("settings")
        click("expand", "dialog")
        click("rules", "dialog")
        fill("cap", 5)
        close()
        verdict("무게 초과")
        click("items")
        click("add7", "dialog")
        fill("dim0", 54)
        fill("grams", 1.75)
        close()
        click("battery")
        fill("mah4", 27000)
        assert "99.9 Wh" in page.inner_text("dialog")
        fill("cv4", 4)
        assert "108 Wh" in page.inner_text("dialog")
        close()
        verdict("보조배터리 주의")
        click("pack", "#tabs")
    elif not fallback:
        frame(1050)
        box = page.locator("#overlay").bounding_box()
        x, y = box["x"], box["y"]
        page.mouse.move(x + 28, y + 110)
        page.mouse.down()
        for i in range(1, 16):
            page.mouse.move(x + 28 + 7 * i, y + 110 + 1.5 * i)
            frame(85)
        page.mouse.up()
        frame(400)
        click("reset")
        frame(550)
        click("expand")
        verdict("크기 초과")
        frame(1450)
        click("expand")
        frame(550)
        click("add5")
        verdict("무게 초과")
        frame(1250)
        page.select_option("[data-key=rule]", "1")
        verdict("기내 OK")
        frame(1150)
        click("top")
        frame(950)
        click("del5")
        click("reset")
        frame(700)
        if recording:
            from PIL import Image
            sample = Image.new("RGB", (1280, 1600))
            sample.paste(frames[0])
            sample.paste(frames[18], (0, 800))
            palette = sample.quantize(255)
            frames = [im.quantize(palette=palette, dither=Image.Dither.NONE) for im in frames]
            frames[0].save("docs/demo.gif", save_all=True, append_images=frames[1:],
                           duration=delays, loop=0, optimize=True)
            print("GIF frames captured", len(frames))
        fill("body0", 53)
        verdict("크기 초과")
        click("wheels")
        verdict("기내 OK")
        page.select_option("[data-key=rule]", "2")
        click("rules")
        fill("total", 110)
        close()
        verdict("크기 초과")
        click("rules")
        click("restore")
        close()
        verdict("기내 OK")
        click("compare")
        click("save")
        close()
        click("add6")
        click("compare")
        assert "6개" in page.inner_text("dialog") and "5개" in page.inner_text("dialog")
        close()
        click("share")
        link = page.input_value("#link")
        assert link == page.url and "#v1." in link
        click("copy")
        close()
        page.reload(wait_until="networkidle")
        assert "A 비교" in page.inner_text("#actions")
        assert page.locator("#packed .item").count() == 6
        assert page.input_value("[data-key=body0]") == "53"
        click("item4")
        fill("mah4", 50000)
        assert "반입 금지" in page.inner_text("dialog")
        close()
        verdict("보조배터리 주의")
        page.goto(url + "#v1.bad")
        page.wait_for_function("document.querySelector('h1').innerText === '기내 OK'")
        page.select_option("[data-key=bag]", "3")
        page.select_option("[data-key=rule]", "3")
        verdict("안 들어감")
        page.select_option("[data-key=bag]", "0")
    if width == 1280:
        click("side")
        click("plus")
        click("minus")
        click("reset")
        click("top")
        for i in range(4, 0, -1):
            click(f"del{i}")
        bounds = page.locator("#overlay").bounding_box()
        x, y = bounds["x"] + 160, bounds["y"] + 110
        def first_item():
            payload = page.evaluate("location.hash").split(".")[1]
            return json.loads(urlsafe_b64decode(payload + "==="))["items"][0]

        original = first_item()
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x + 48, y + 34, steps=6)
        page.mouse.up()
        moved = first_item()
        assert moved["pos"] != original["pos"]
        click("rotate", "#selection")
        assert first_item()["rot"] != moved["rot"]
        click("pack", "#palette")
    check()
    browser.close()


if __name__ == "__main__":
    if "--serve" in sys.argv:
        with ThreadingHTTPServer(("localhost", 8080), Site) as server:
            print("localhost:8080/pack-fit/", flush=True)
            try:
                server.serve_forever()
            except KeyboardInterrupt:
                pass
        sys.exit()

    from playwright.sync_api import sync_playwright

    with ThreadingHTTPServer(("localhost", 0), Site) as server, sync_playwright() as playwright:
        Thread(target=server.serve_forever, daemon=True).start()
        address = "http" + f"://localhost:{server.server_port}/pack-fit/"
        for w, h, flat in [(1280, 800, False), (390, 844, False), (1280, 800, True)]:
            run(playwright, address, w, h, flat)
        server.shutdown()
