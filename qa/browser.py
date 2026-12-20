"""Exercise the real server from a browser and independently read a rendered QR.
Run from the project root after installing qa/requirements.txt and Chromium.
"""
from pathlib import Path
import base64
import io
import os
import subprocess
from urllib.parse import urlsplit

from PIL import Image
from playwright.sync_api import sync_playwright, expect
import zxingcpp

ROOT = Path(__file__).resolve().parents[1]
# Encoding fixture only. Never send funds to any test address in this repository.
ADDRESS = "ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w"
PUBLIC = "tmAMWUnnjjpM7TDb81PykSxGJpThsw453ND"


def run(page, url):
    errors, third_party = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("console", lambda msg: errors.append(msg.text)
            if "Content Security Policy" in msg.text else None)
    page.on("request", lambda req: third_party.append(req.url)
            if urlsplit(req.url).netloc != urlsplit(url).netloc else None)
    page.set_default_timeout(18000)
    page.goto(url, wait_until="domcontentloaded", timeout=90000)
    loc = page.locator
    click = page.click
    fill = page.fill
    page.evaluate("document.fonts.ready")
    assert page.evaluate("""document.fonts.check('500 15px "Manrope Variable"')""")
    for lang in ("en", "ru", "kk"):
        page.select_option("#lang", lang)
        click("#example")
        expect(loc(".finding")).to_have_count(3)
        click(".finding button")
        expect(loc(".finding")).to_have_count(2)
        click("#findings .secondary")
        expect(loc("#status")).to_have_attribute("data-state", "checked")
        text = loc("#text").input_value()
        assert text.count("[…]") == 3 and "@" not in text and "000" not in text
        for width in (320, 390, 768, 1024, 1440):
            page.set_viewport_size({"width": width, "height": 850})
            for tab in ("build", "read", "memo"):
                click(f"nav [data-page='{tab}']")
                assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
                assert page.evaluate("""() => [...document.querySelectorAll('button,textarea,select,input')]
                    .every(n=>n.offsetWidth===0||n.getBoundingClientRect().right <= innerWidth+1)"""), (lang,width,tab)
    print("PASS  Three languages, redaction and 45 viewport / language / page combinations")
    page.select_option("#lang", "en")
    fill("#text", "🙂 Dana, рақмет!")
    expect(loc("#status")).to_have_attribute("data-state", "idle")
    loc("#text").evaluate("e=>e.setSelectionRange(3,7)")
    click("#mask")
    expect(loc("#text")).to_have_value("🙂 […], рақмет!")
    expect(loc("#status")).to_have_attribute("data-state", "checked")
    click("#findings .secondary")
    expect(loc("#draft")).to_have_value("🙂 […], рақмет!")
    fill("#addr", ADDRESS)
    fill("#amount", "0.00000001")
    expect(loc("#addressInfo")).to_contain_text("Sapling")
    click("#generate")
    canvas = loc("#output canvas")
    expect(canvas).to_be_visible()
    uri = loc("#output code").inner_text()
    result = zxingcpp.read_barcode(Image.open(io.BytesIO(canvas.screenshot())))
    assert result is not None and result.text == uri
    encoded = uri.split("memo=")[1]
    assert base64.urlsafe_b64decode(encoded + "==").decode() == "🙂 […], рақмет!"
    click("#output .plain")
    expect(loc("#payments")).to_contain_text("0.00000001 TAZ")
    expect(loc("#payments")).to_contain_text("🙂 […], рақмет!")
    print("PASS  Selection, shared draft, actual QR pixels, independent decoding and link read-back")

    click("[data-page=build]")
    fill("#draft", "Call +7 700 000 00 00")
    expect(canvas).to_have_count(0)
    click("#generate")
    expect(loc("#buildError")).to_contain_text("blocked")
    expect(canvas).to_have_count(0)
    fill("#draft", "ә"*257)
    expect(loc("#draftCount")).to_contain_text("514")
    click("#generate")
    expect(loc("#buildError")).to_contain_text("512")
    fill("#draft", "Lunch")
    page.select_option("#network", "mainnet")
    click("#generate")
    expect(loc("#buildError")).to_contain_text("another network")
    page.select_option("#network", "testnet")
    fill("#addr", PUBLIC)
    click("#generate")
    expect(loc("#buildError")).to_contain_text("shielded")
    print("PASS  Stale QR removal, build gate, byte limit, wrong network and transparent memo")

    click("[data-page=read]")
    click("#exampleLink")
    expect(loc("#payments mark")).to_have_text("+7 701 123 45 67")
    fill("#uri", f"zcash:{ADDRESS}?amount=1&address.1={PUBLIC}&amount.1=2&label.1=%3Cb%3Ex%3C%2Fb%3E")
    click("#inspect")
    expect(loc("#payments .payment")).to_have_count(2)
    expect(loc("#payments")).to_contain_text("<b>x</b>")
    expect(loc("#payments b")).to_have_count(0)
    fill("#uri", "zcash:invalid")
    expect(loc("#payments .payment")).to_have_count(0)
    click("#inspect")
    expect(loc("#readError")).to_be_visible()
    print("PASS  Incoming identifier, multiple recipients, inert markup and invalid link")

    click("#reset")
    for control in ["text", "draft", "uri", "addr", "amount"]:
        expect(loc("#"+control)).to_have_value("")
    assert page.evaluate("localStorage.length + sessionStorage.length") == 0
    # Simulate a slow response. The edit must invalidate that in-flight request.
    page.evaluate("""() => {
      const send = window.fetch;
      window.fetch = async (...args) => {
        const response = await send(...args);
        await new Promise(resolve => { window.releaseScan = resolve; });
        return response;
      };
    }""")
    fill("#text", "Old text")
    click("#scan")
    page.wait_for_function("typeof window.releaseScan === 'function'")
    fill("#text", "dana@example.org")
    page.evaluate("window.releaseScan()")
    page.wait_for_timeout(200)
    expect(loc("#status")).to_have_attribute("data-state","idle")
    print("PASS  A late scan cannot approve a changed memo")
    page.context.set_offline(True)
    fill("#text", "Offline service")
    click("#scan")
    expect(loc("#memoError")).to_contain_text("unavailable")
    expect(loc("#status")).to_have_attribute("data-state","idle")
    assert not errors, errors
    assert not third_party, third_party
    print("PASS  Clear session, storage, unavailable backend, no external page requests")


def main():
    backend = ROOT / "backend"
    subprocess.run(["cargo", "build", "--locked"], cwd=backend, check=True)
    binary = "veilnote.exe" if os.name == "nt" else "veilnote"
    with subprocess.Popen(
        [str(backend / "target" / "debug" / binary)],
        stdout=subprocess.PIPE, text=True, env={**os.environ, "VEILNOTE_PORT":"0"}
    ) as app:
        try:
            url = app.stdout.readline().split()[1]
            assert url.startswith("http://127.0.0.1:")
            with sync_playwright() as driver:
                browser = driver.chromium.launch(executable_path=os.environ.get("VEILNOTE_CHROMIUM"))
                try:
                    run(browser.new_page(locale="en-US"), url)
                finally:
                    browser.close()
        finally:
            app.terminate()


if __name__ == "__main__":
    main()
