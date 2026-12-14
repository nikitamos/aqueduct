"""Page Object model for the Caelus web UI.

The tests talk to the application through these objects only. Locators are
kept in one place, which makes the suite resilient to markup changes.
"""

from __future__ import annotations

import re
from pathlib import Path

from playwright.sync_api import Download, Locator, Page, expect

PARAMETERS = {
    "Size A": 0,
    "Size B": 1,
    "Horizontal distance": 2,
    "Vertical distance": 3,
    "Arrow offset": 4,
    "Line width": 5,
}

PANELS = {
    "Editor": "#editor-container",
    "Parameters": "#units",
    "Preview": "#flowchart-preview",
    "Export": "#export",
}


class EditorPane:
    """Editor tab: textarea and line-number gutter."""

    def __init__(self, page: Page) -> None:
        self.page = page
        self.textarea = page.locator("#editor-area")
        self.line_numbers = page.locator(".line-numbers .line-number")

    def fill(self, source: str) -> None:
        self.textarea.fill(source)

    def text(self) -> str:
        return self.textarea.input_value()

    def line_count(self) -> int:
        return self.line_numbers.count()

    def line_number_texts(self) -> list[str]:
        return self.line_numbers.all_inner_texts()

    def expect_line_count(self, count: int) -> None:
        expect(self.line_numbers).to_have_count(count)


class ParametersPane:
    """Parameters tab: six validated numeric inputs."""

    def __init__(self, page: Page) -> None:
        self.page = page
        self.inputs = page.locator("#units .validated-input input")
        self.rows = page.locator("#units .validated-input")

    def row(self, name: str) -> Locator:
        return self.rows.nth(PARAMETERS[name])

    def input(self, name: str) -> Locator:
        return self.inputs.nth(PARAMETERS[name])

    def set(self, name: str, value: str) -> None:
        self.input(name).fill(value)

    def value(self, name: str) -> str:
        return self.input(name).input_value()

    def error(self, name: str) -> Locator:
        return self.row(name).locator(".error")

    def error_text(self, name: str) -> str:
        error = self.error(name)
        return error.inner_text() if error.count() else ""

    def has_error(self, name: str) -> bool:
        return self.error(name).count() > 0

    def border_color(self, name: str) -> str:
        return self.input(name).evaluate(
            "element => getComputedStyle(element).borderColor"
        )

    def expect_error(self, name: str, text: str | None = None) -> None:
        error = self.error(name)
        expect(error).to_be_visible()
        if text is not None:
            expect(error).to_contain_text(text)

    def expect_no_error(self, name: str) -> None:
        expect(self.error(name)).to_have_count(0)


class PreviewPane:
    """Preview tab: SVG flowchart."""

    def __init__(self, page: Page) -> None:
        self.page = page
        self.svg = page.locator("#flowchart-preview")
        self.blocks = page.locator("#flowchart-preview .block-text")
        self.block_uses = page.locator("#flowchart-preview > use")
        self.arrow_groups = page.locator("#flowchart-preview > g")
        self.arrow_paths = page.locator("#flowchart-preview > g path")
        self.visible_tips = page.locator("#flowchart-preview > g use")

    def block_texts(self) -> list[str]:
        return self.blocks.all_inner_texts()

    def block_count(self) -> int:
        return self.blocks.count()

    def shape_hrefs(self) -> list[str]:
        return self.block_uses.evaluate_all(
            "elements => elements.map(element => element.getAttribute('href'))"
        )

    def shape_count(self, href: str) -> int:
        return self.shape_hrefs().count(href)

    def block_boxes(self) -> list[dict]:
        return self.block_uses.evaluate_all(
            """
            elements => elements.map(element => {
                const box = element.getBBox();
                return {
                    href: element.getAttribute('href'),
                    x: box.x, y: box.y,
                    width: box.width, height: box.height,
                    cx: box.x + box.width / 2,
                    cy: box.y + box.height / 2,
                };
            })
            """
        )

    def arrow_count(self) -> int:
        return self.arrow_paths.count()

    def visible_tip_hrefs(self) -> list[str]:
        return self.visible_tips.evaluate_all(
            "elements => elements.map(element => element.getAttribute('href'))"
        )

    def view_box(self) -> list[float]:
        value = self.svg.get_attribute("viewBox") or ""
        return [float(part) for part in value.split()]

    def expect_block_texts(self, texts: set[str]) -> None:
        expect(self.blocks).to_have_count(len(texts))
        for text in texts:
            expect(self.svg).to_contain_text(text)

    def expect_blocks_at_least(self, count: int) -> None:
        expect(self.blocks).to_have_count(count)

    def textbox_widths(self) -> list[float]:
        return self.page.locator("#flowchart-preview foreignObject").evaluate_all(
            "elements => elements.map(element => parseFloat(element.getAttribute('width')))"
        )

    def symbol_path(self, symbol: str) -> str:
        return self.page.locator(
            f"#flowchart-preview symbol#{symbol} path"
        ).get_attribute("d") or ""


class ExportPane:
    """Export tab: base-name input and two download buttons."""

    def __init__(self, page: Page) -> None:
        self.page = page
        self.root = page.locator("#export")
        self.name_input = page.locator("#export .export-input")
        self.buttons = page.locator("#export button")

    def set_name(self, name: str) -> None:
        self.name_input.fill(name)

    def name(self) -> str:
        return self.name_input.input_value()

    def download_latex(self, destination: Path) -> Download:
        with self.page.expect_download(timeout=10_000) as info:
            self.buttons.nth(0).click()
        download = info.value
        download.save_as(str(destination))
        return download

    def download_svg(self, destination: Path) -> Download:
        with self.page.expect_download(timeout=10_000) as info:
            self.buttons.nth(1).click()
        download = info.value
        download.save_as(str(destination))
        return download


class ErrorsPane:
    """Bottom error panel."""

    def __init__(self, page: Page) -> None:
        self.page = page
        self.root = page.locator("#errors")
        self.text_locator = page.locator("#errors pre")

    def text(self) -> str:
        return self.text_locator.inner_text()

    def expect_text(self, text: str) -> None:
        expect(self.text_locator).to_contain_text(text)

    def expect_empty(self) -> None:
        expect(self.text_locator).to_have_text("")


class AppPage:
    """Root page object: navigation, tabs and application-level assertions."""

    def __init__(self, page: Page, base_url: str) -> None:
        self.page = page
        self.base_url = base_url
        self.editor = EditorPane(page)
        self.parameters = ParametersPane(page)
        self.preview = PreviewPane(page)
        self.export = ExportPane(page)
        self.errors = ErrorsPane(page)

    def goto(self) -> None:
        self.page.goto(self.base_url, wait_until="domcontentloaded")
        expect(self.editor.textarea).to_be_visible(timeout=15_000)

    def tab_link(self, name: str) -> Locator:
        return self.page.locator(".tab-link", has_text=re.compile(rf"^{re.escape(name)}$"))

    def select_tab(self, name: str) -> None:
        self.tab_link(name).click()
        expect(self.page.locator(PANELS[name])).to_be_visible()

    def is_tab_active(self, name: str) -> bool:
        return self.page.locator(PANELS[name]).is_visible()

    def body_background(self) -> str:
        return self.page.locator("body").evaluate(
            "element => getComputedStyle(element).backgroundColor"
        )

    def no_document_overflow(self) -> tuple[bool, dict]:
        metrics = self.page.evaluate(
            """
            () => ({
                scrollWidth: document.documentElement.scrollWidth,
                clientWidth: document.documentElement.clientWidth,
                scrollHeight: document.documentElement.scrollHeight,
                clientHeight: document.documentElement.clientHeight,
            })
            """
        )
        fits = (
            metrics["scrollWidth"] <= metrics["clientWidth"] + 1
            and metrics["scrollHeight"] <= metrics["clientHeight"] + 1
        )
        return fits, metrics
