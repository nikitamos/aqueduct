"""Shared Playwright test infrastructure.

Every test gets its own browser context and page, so test data and browser
state never leak between test cases. Screenshots are captured after every test
(including failing ones) into ``labs/lab4/evidence/screenshots``.
"""

from __future__ import annotations

import os
import re
import unittest
from pathlib import Path

from playwright.sync_api import Browser, Page, sync_playwright

from pages import AppPage

ROOT = Path(__file__).resolve().parents[3]
EVIDENCE = Path(
    os.environ.get("EVIDENCE_DIR", Path(__file__).resolve().parents[1] / "evidence")
)
SCREENSHOTS = EVIDENCE / "screenshots"
DOWNLOADS = EVIDENCE / "downloads"

BASE_URL = os.environ.get("BASE_URL", "http://127.0.0.1:8123/")
BROWSER_NAME = os.environ.get("BROWSER", "chromium")
HEADLESS = os.environ.get("HEADLESS", "1") != "0"

_playwright = None
_browser: Browser | None = None


def get_browser() -> Browser:
    """Launches the browser once for the whole test run."""
    global _playwright, _browser
    if _browser is None:
        _playwright = sync_playwright().start()
        browser_type = getattr(_playwright, BROWSER_NAME)
        _browser = browser_type.launch(headless=HEADLESS)
    return _browser


def stop_browser() -> None:
    global _playwright, _browser
    if _browser is not None:
        _browser.close()
        _browser = None
    if _playwright is not None:
        _playwright.stop()
        _playwright = None


def case_id(test: unittest.TestCase) -> str:
    """Maps ``test_tc07_...`` to ``TC-07``; other tests keep their name."""
    match = re.match(r"test_(tc\d+)_", test._testMethodName)
    if match:
        return match.group(1).upper().replace("TC", "TC-")
    return test._testMethodName


class AppTestCase(unittest.TestCase):
    """Base class for UI tests: fresh context, network/console capture, screenshot."""

    viewport = {"width": 1280, "height": 800}
    color_scheme = "light"

    def setUp(self) -> None:
        SCREENSHOTS.mkdir(parents=True, exist_ok=True)
        DOWNLOADS.mkdir(parents=True, exist_ok=True)
        self.browser = get_browser()
        self.context = self.browser.new_context(
            viewport=self.viewport,
            color_scheme=self.color_scheme,
            accept_downloads=True,
            locale="en-US",
        )
        self.page: Page = self.context.new_page()
        self.page.set_default_timeout(5_000)
        self.page.set_default_navigation_timeout(20_000)

        self.console_messages: list[tuple[str, str]] = []
        self.page_errors: list[str] = []
        self.responses: list[tuple[int, str]] = []
        self.failed_requests: list[tuple[str, str]] = []
        self.page.on("console", lambda msg: self.console_messages.append((msg.type, msg.text)))
        self.page.on("pageerror", lambda error: self.page_errors.append(str(error)))
        self.page.on("response", lambda response: self.responses.append((response.status, response.url)))
        self.page.on(
            "requestfailed",
            lambda request: self.failed_requests.append(
                (request.url, str(request.failure or "unknown failure"))
            ),
        )

        self.app = AppPage(self.page, BASE_URL)
        self.app.goto()

    def tearDown(self) -> None:
        # A screenshot is stored for every test. When a test fails, this image
        # captures the failing state and is referenced from the test report.
        try:
            if self.page and not self.page.is_closed():
                self.page.screenshot(
                    path=str(SCREENSHOTS / f"{case_id(self)}.png"),
                    full_page=True,
                )
        finally:
            self.context.close()

    def new_page(self, *, viewport=None, color_scheme=None) -> tuple[Page, AppPage]:
        """Creates an additional isolated page (used by responsive tests)."""
        context = self.browser.new_context(
            viewport=viewport or self.viewport,
            color_scheme=color_scheme or self.color_scheme,
            accept_downloads=True,
        )
        page = context.new_page()
        page.set_default_timeout(5_000)
        app = AppPage(page, BASE_URL)
        app.goto()
        self.addCleanup(context.close)
        return page, app

    def console_errors(self) -> list[str]:
        return [text for level, text in self.console_messages if level == "error"]

    def local_responses(self) -> list[tuple[int, str]]:
        return [(status, url) for status, url in self.responses if url.startswith(BASE_URL)]
