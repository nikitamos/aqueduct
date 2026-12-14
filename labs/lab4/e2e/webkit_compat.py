#!/usr/bin/env python3
"""Runs a compact compatibility smoke test in WebKitGTK (Safari engine).

Playwright 1.65 cannot launch its bundled WebKit on this Arch host because the
expected ICU/XML libraries are not installed. The distribution ships
``WebKitWebDriver`` and MiniBrowser, so this script speaks the WebDriver
protocol directly and produces the third column of the compatibility matrix.

Run:
    python3 labs/lab4/e2e/webkit_compat.py
    python3 labs/lab4/e2e/webkit_compat.py --base-url http://127.0.0.1:8123/

The script needs an X11/Wayland display (``DISPLAY`` or ``WAYLAND_DISPLAY``).
"""

from __future__ import annotations

import argparse
import base64
import json
import socket
import subprocess
import time
import urllib.error
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
LAB4 = HERE.parent
EVIDENCE = LAB4 / "evidence"
SCREENSHOTS = EVIDENCE / "screenshots"

WEBKIT_DRIVER = "/usr/bin/WebKitWebDriver"


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


class WebDriver:
    def __init__(self, port: int) -> None:
        self.base = f"http://127.0.0.1:{port}"
        self.session: str | None = None

    def wait_ready(self, timeout: float = 10.0) -> None:
        deadline = time.time() + timeout
        while time.time() < deadline:
            try:
                with urllib.request.urlopen(f"{self.base}/status", timeout=1) as response:
                    if response.status == 200:
                        return
            except OSError:
                time.sleep(0.1)
        raise RuntimeError("WebKitWebDriver did not start")

    def request(self, method: str, path: str, payload=None) -> dict:
        data = None if payload is None else json.dumps(payload).encode()
        request = urllib.request.Request(
            f"{self.base}{path}",
            data=data,
            method=method,
            headers={"Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(request, timeout=20) as response:
                return json.load(response)["value"]
        except urllib.error.HTTPError as error:
            body = error.read().decode(errors="replace")
            raise RuntimeError(f"{method} {path}: {error.code} {body}") from error

    def start(self) -> dict:
        value = self.request("POST", "/session", {"capabilities": {"alwaysMatch": {}}})
        self.session = value["sessionId"]
        return value["capabilities"]

    def stop(self) -> None:
        if self.session:
            try:
                self.request("DELETE", f"/session/{self.session}")
            finally:
                self.session = None

    def navigate(self, url: str) -> None:
        self.request("POST", f"/session/{self.session}/url", {"url": url})

    def window_rect(self, width: int, height: int) -> None:
        self.request(
            "POST",
            f"/session/{self.session}/window/rect",
            {"width": width, "height": height, "x": 0, "y": 0},
        )

    def execute(self, script: str, *args):
        return self.request(
            "POST",
            f"/session/{self.session}/execute/sync",
            {"script": script, "args": list(args)},
        )

    def execute_async(self, script: str, *args):
        return self.request(
            "POST",
            f"/session/{self.session}/execute/async",
            {"script": script, "args": list(args)},
        )

    def wait_js(self, expression: str, timeout_ms: int = 10_000) -> None:
        self.execute_async(
            """
            const expression = arguments[0];
            const timeout = arguments[1];
            const done = arguments[arguments.length - 1];
            const deadline = Date.now() + timeout;
            (function check() {
                let value = false;
                try { value = eval(expression); } catch (_) {}
                if (value) return done(true);
                if (Date.now() >= deadline) return done(false);
                setTimeout(check, 50);
            })();
            """,
            expression,
            timeout_ms,
        )

    def screenshot(self, path: Path) -> None:
        value = self.request("GET", f"/session/{self.session}/screenshot")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(base64.b64decode(value))

    def title(self) -> str:
        return self.request("GET", f"/session/{self.session}/title")


class Checks:
    def __init__(self) -> None:
        self.items: list[dict] = []

    def add(self, name: str, passed: bool, detail: str = "") -> None:
        self.items.append({"check": name, "passed": bool(passed), "detail": detail})
        print(f"[{'PASS' if passed else 'FAIL'}] {name}" + (f" — {detail}" if detail else ""))

    @property
    def passed(self) -> int:
        return sum(item["passed"] for item in self.items)

    @property
    def failed(self) -> int:
        return len(self.items) - self.passed


def click_tab(driver: WebDriver, name: str) -> None:
    driver.execute(
        """
        const name = arguments[0];
        const link = Array.from(document.querySelectorAll('.tab-link'))
            .find(element => element.textContent.trim() === name);
        if (!link) throw new Error('tab not found: ' + name);
        link.click();
        """,
        name,
    )


def set_editor(driver: WebDriver, source: str) -> None:
    driver.execute(
        """
        const source = arguments[0];
        const textarea = document.querySelector('#editor-area');
        const setter = Object.getOwnPropertyDescriptor(
            HTMLTextAreaElement.prototype, 'value'
        ).set;
        setter.call(textarea, source);
        textarea.dispatchEvent(new Event('input', {bubbles: true}));
        """,
        source,
    )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-url", default="http://127.0.0.1:8123/")
    parser.add_argument("--output", default=str(EVIDENCE / "webkit-compat.json"))
    args = parser.parse_args()

    if not Path(WEBKIT_DRIVER).exists():
        print(f"error: {WEBKIT_DRIVER} not found", file=__import__("sys").stderr)
        return 2

    port = free_port()
    process = subprocess.Popen(
        [WEBKIT_DRIVER, f"--port={port}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    driver = WebDriver(port)
    checks = Checks()
    try:
        driver.wait_ready()
        capabilities = driver.start()
        version = capabilities.get("browserVersion", "unknown")
        print(f"WebKitGTK {version}")

        driver.window_rect(1024, 768)
        driver.navigate(args.base_url)
        driver.wait_js(
            "document.querySelectorAll('#flowchart-preview .block-text').length === 8"
        )

        checks.add("Страница загружается", driver.title() == "Caelus - Flowchart Compiler",
                   driver.title())
        favicon = driver.execute(
            "const link = document.querySelector('link[rel~=\"icon\"]');"
            "return link ? link.getAttribute('href') : null;"
        )
        checks.add("Favicon объявлен", favicon == "favicon.svg", str(favicon))
        initial = driver.execute(
            """
            return {
                blocks: document.querySelectorAll('#flowchart-preview .block-text').length,
                lines: document.querySelectorAll('.line-number').length,
                width: document.documentElement.scrollWidth,
                clientWidth: document.documentElement.clientWidth,
                height: document.documentElement.scrollHeight,
                clientHeight: document.documentElement.clientHeight,
            };
            """
        )
        checks.add("Начальный предпросмотр содержит 8 блоков", initial["blocks"] == 8,
                   str(initial["blocks"]))
        checks.add("Номера строк соответствуют 11 строкам", initial["lines"] == 11,
                   str(initial["lines"]))
        checks.add(
            "Нет переполнения при 1024×768",
            initial["width"] <= initial["clientWidth"] + 1
            and initial["height"] <= initial["clientHeight"] + 1,
            f"scroll={initial['width']}×{initial['height']}",
        )
        driver.screenshot(SCREENSHOTS / "webkit-1024.png")

        click_tab(driver, "Parameters")
        driver.wait_js("document.querySelector('#units').offsetParent !== null")
        driver.execute(
            """
            const input = document.querySelectorAll('#units input')[0];
            const setter = Object.getOwnPropertyDescriptor(
                HTMLInputElement.prototype, 'value'
            ).set;
            setter.call(input, '25');
            input.dispatchEvent(new Event('input', {bubbles: true}));
            """
        )
        driver.wait_js(
            "document.querySelector('#flowchart-preview symbol#rect rect')"
            ".getAttribute('height') === '25'"
        )
        checks.add("Параметры применяются к SVG", True)

        click_tab(driver, "Editor")
        set_editor(
            driver,
            'term "start"\nif "ok?" {\n  do "yes"\n} else {\n  io "no"\n}\nterm "end"\n',
        )
        driver.wait_js(
            "document.querySelectorAll('#flowchart-preview .block-text').length === 5"
        )
        decision = driver.execute(
            """
            return {
                diamonds: document.querySelectorAll(
                    '#flowchart-preview > use[href="#diamond"]'
                ).length,
                arrows: document.querySelectorAll('#flowchart-preview > g path').length,
            };
            """
        )
        checks.add("Ветвление if/else отображается", decision["diamonds"] == 1
                   and decision["arrows"] >= 5, str(decision))
        driver.screenshot(SCREENSHOTS / "webkit-decision.png")

        click_tab(driver, "Export")
        driver.wait_js("document.querySelector('#export').offsetParent !== null")
        checks.add(
            "Вкладка Export доступна",
            driver.execute("return !!document.querySelector('#export .export-input')"),
        )

        driver.window_rect(390, 844)
        time.sleep(0.3)
        mobile = driver.execute(
            """
            return {
                width: document.documentElement.scrollWidth,
                clientWidth: document.documentElement.clientWidth,
                editor: !!document.querySelector('#editor-area'),
            };
            """
        )
        checks.add("Мобильная ширина 390 px: приложение загружается", mobile["editor"])
        driver.screenshot(SCREENSHOTS / "webkit-390.png")

        report = {
            "browser": f"WebKitGTK {version}",
            "version": version,
            "checks": checks.items,
            "passed": checks.passed,
            "failed": checks.failed,
        }
        Path(args.output).parent.mkdir(parents=True, exist_ok=True)
        Path(args.output).write_text(
            json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        print(f"\n{checks.passed} passed, {checks.failed} failed")
        print(f"report: {args.output}")
        return 0 if checks.failed == 0 else 1
    finally:
        driver.stop()
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()


if __name__ == "__main__":
    raise SystemExit(main())
