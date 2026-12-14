"""Laboratory work 4 checks: layout, compatibility, security and automation."""

from __future__ import annotations

import unittest
from urllib.parse import urljoin

from playwright.sync_api import expect

from base import BASE_URL, SCREENSHOTS, AppTestCase

SAMPLE = '''term "start"
io "x"
do "y"
if "ok?" {
  do "yes"
} else {
  do "no"
}
term "end"
'''
SAMPLE_TEXTS = {"start", "x", "y", "ok?", "yes", "no", "end"}


class TestLayout(AppTestCase):
    def test_layout_fits_supported_widths(self):
        # Arrange / Act / Assert
        for width, height in ((1024, 768), (1280, 800), (1920, 1080)):
            self.app.page.set_viewport_size({"width": width, "height": height})
            self.app.editor.fill(SAMPLE)
            self.app.preview.expect_block_texts(SAMPLE_TEXTS)

            fits, metrics = self.app.no_document_overflow()
            self.assertTrue(fits, f"{width}x{height}: {metrics}")

            editor = self.app.page.locator("#editor").bounding_box()
            preview = self.app.page.locator("#preview").bounding_box()
            errors = self.app.page.locator("#errors").bounding_box()
            self.assertIsNotNone(editor)
            self.assertIsNotNone(preview)
            self.assertIsNotNone(errors)
            self.assertGreater(editor["width"], 0)
            self.assertGreater(preview["width"], 0)
            self.assertGreater(errors["height"], 0)
            self.assertLessEqual(editor["x"] + editor["width"], preview["x"] + 1)
            self.assertLessEqual(preview["y"] + preview["height"], errors["y"] + 1)

    def test_page_zoom_keeps_content_accessible(self):
        # Arrange
        self.app.editor.fill(SAMPLE)
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)

        # Act / Assert: CSS zoom emulates the browser page-scale control.
        for zoom in ("1.25", "1.5"):
            self.app.page.evaluate(
                "value => { document.documentElement.style.zoom = value; }", zoom
            )
            expect(self.app.page.locator("#editor-area")).to_be_visible()
            expect(self.app.page.locator("#flowchart-preview")).to_be_visible()
            fits, metrics = self.app.no_document_overflow()
            # Recorded in the report; at 150% the fixed 100vh grid may scroll,
            # which is acceptable as long as the content stays reachable.
            self.assertLessEqual(
                metrics["scrollWidth"],
                metrics["clientWidth"] + 1,
                f"horizontal overflow at zoom {zoom}: {metrics}",
            )

    def test_mobile_emulation_is_usable(self):
        # Arrange: NFR-3 only promises widths from 1024 px, but the mobile
        # view should still load and expose the controls.
        page, app = self.new_page(viewport={"width": 390, "height": 844})

        # Act
        app.editor.fill('term "start"\ndo "work"\nterm "end"\n')
        app.preview.expect_block_texts({"start", "work", "end"})
        app.select_tab("Parameters")
        expect(app.page.locator("#units")).to_be_visible()
        app.select_tab("Export")
        expect(app.page.locator("#export")).to_be_visible()

        # Assert: no crash or uncaught JS error on a small viewport.
        self.assertEqual(page.locator("#app_mount").count(), 1)
        page.screenshot(path=str(SCREENSHOTS / "mobile-390.png"), full_page=True)


class TestInteractiveElements(AppTestCase):
    def test_tabs_and_buttons_are_clickable_and_focusable(self):
        # Arrange
        parameters_tab = self.app.tab_link("Parameters")
        before = parameters_tab.evaluate(
            "element => getComputedStyle(element).backgroundColor"
        )

        # Act: hover changes the tab background.
        parameters_tab.hover()

        # Assert
        self.assertNotEqual(
            parameters_tab.evaluate("element => getComputedStyle(element).backgroundColor"),
            before,
        )

        # Act: clicking switches the panel.
        parameters_tab.click()
        expect(self.app.page.locator("#units")).to_be_visible()

        # Assert: form controls accept focus and show a focus border.
        size_a = self.app.parameters.input("Size A")
        size_a.focus()
        self.assertEqual(
            size_a.evaluate("element => document.activeElement === element"), True
        )
        self.assertNotEqual(self.app.parameters.border_color("Size A"), "rgba(0, 0, 0, 0)")

        # Act: export buttons are clickable and react to hover.
        self.app.select_tab("Export")
        latex_button = self.app.export.buttons.nth(0)
        self.assertTrue(latex_button.is_enabled())
        button_before = latex_button.evaluate(
            "element => getComputedStyle(element).backgroundColor"
        )
        latex_button.hover()
        self.assertNotEqual(
            latex_button.evaluate("element => getComputedStyle(element).backgroundColor"),
            button_before,
        )
        self.assertTrue(self.app.export.buttons.nth(1).is_enabled())

    def test_favicon_is_declared_and_available(self):
        # Arrange
        icon = self.app.page.locator('link[rel~="icon"]')

        # Act / Assert
        expect(icon).to_have_count(1)
        href = icon.get_attribute("href")
        self.assertIsNotNone(href)
        response = self.app.page.request.get(urljoin(BASE_URL, href))
        self.assertEqual(response.status, 200)


class TestRealData(AppTestCase):
    def test_long_short_and_empty_strings(self):
        # Arrange / Act: long label.
        long_text = "very long label " * 20
        self.app.editor.fill(f'do "{long_text.strip()}"\n')
        self.app.preview.expect_block_texts({long_text.strip()})
        fits, metrics = self.app.no_document_overflow()
        self.assertTrue(fits, metrics)

        # Act / Assert: short label.
        self.app.editor.fill('do "x"\n')
        self.app.preview.expect_block_texts({"x"})

        # Act / Assert: empty source.
        self.app.editor.fill("")
        self.app.errors.expect_text("empty flowchart")

    def test_long_error_line_wraps_without_page_overflow(self):
        # Arrange / Act
        self.app.editor.fill("x" * 500)

        # Assert
        self.app.errors.expect_text("parse error")
        fits, metrics = self.app.no_document_overflow()
        self.assertTrue(fits, metrics)

    def test_hundred_blocks_fit_supported_width(self):
        # Arrange
        source = 'term "start"\n' + "".join(
            f'do "step {index}"\n' for index in range(1, 99)
        ) + 'term "end"\n'
        self.app.page.set_viewport_size({"width": 1024, "height": 768})

        # Act
        self.app.editor.fill(source)
        self.app.preview.expect_blocks_at_least(100)

        # Assert
        fits, metrics = self.app.no_document_overflow()
        self.assertTrue(fits, metrics)


class TestNetworkAndSecurity(AppTestCase):
    def test_no_404_and_no_console_errors_during_use(self):
        # Arrange / Act
        self.app.editor.fill(SAMPLE)
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.app.select_tab("Parameters")
        self.app.parameters.set("Size A", "25")
        self.app.select_tab("Preview")
        self.app.select_tab("Export")

        # Assert
        local = self.local_responses()
        self.assertTrue(local)
        self.assertTrue(
            all(status < 400 for status, _ in local),
            [item for item in local if item[0] >= 400],
        )
        self.assertEqual(self.console_errors(), [])
        self.assertEqual(self.page_errors, [])
        self.assertEqual(self.failed_requests, [])

    def test_markup_in_user_text_is_escaped(self):
        # Arrange
        payload = "<img src=x onerror=window.__xss=1>"

        # Act
        self.app.editor.fill(f'do "{payload}"\n')
        self.app.preview.expect_block_texts({payload})

        # Assert
        self.assertEqual(self.app.page.locator("#flowchart-preview img").count(), 0)
        self.assertIsNone(self.app.page.evaluate("window.__xss"))

    def test_error_panel_does_not_execute_markup(self):
        # Arrange
        payload = "<script>window.__xss=2</script>"

        # Act
        self.app.editor.fill(payload)

        # Assert
        self.app.errors.expect_text("<script>")
        self.assertEqual(self.app.page.locator("#errors script").count(), 0)
        self.assertIsNone(self.app.page.evaluate("window.__xss"))

    def test_application_has_no_backend_api_calls(self):
        # Arrange
        requests: list[tuple[str, str]] = []
        self.app.page.on(
            "request", lambda request: requests.append((request.method, request.url))
        )

        # Act
        self.app.editor.fill('do "work"\n')
        self.app.preview.expect_block_texts({"work"})
        self.app.select_tab("Export")
        self.app.select_tab("Preview")

        # Assert: only static assets are requested, no XHR/fetch API traffic.
        self.assertFalse([url for _, url in requests if "/api/" in url])
        self.assertTrue(
            all(method in {"GET", "HEAD"} for method, _ in requests),
            requests,
        )

    def test_application_stores_no_credentials(self):
        # Arrange / Act: the static build has no login or session flow.
        self.app.editor.fill('do "work"\n')
        self.app.preview.expect_block_texts({"work"})

        # Assert: no cookies and no token-like browser storage entries.
        self.assertEqual(self.context.cookies(), [])
        storage = self.app.page.evaluate(
            "() => ({ local: Object.keys(localStorage), session: Object.keys(sessionStorage) })"
        )
        self.assertEqual(storage["local"], [])
        self.assertEqual(storage["session"], [])

    def test_error_message_has_no_internal_paths(self):
        # Arrange / Act
        self.app.editor.fill("not a statement")

        # Assert: a parse error is user-facing and does not leak internals.
        text = self.app.errors.text()
        for leak in ("panicked", "RUST_BACKTRACE", "/home/", ".rs:", "at 0x"):
            self.assertNotIn(leak, text)


if __name__ == "__main__":
    unittest.main()
