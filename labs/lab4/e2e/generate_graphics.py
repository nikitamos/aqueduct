#!/usr/bin/env python3
"""Regenerates the UI screenshots and measurements used in labs 3–4.

The script captures a fixed set of deterministic application states (startup,
all block shapes, branches, parameters, export, errors, themes, responsive
viewports) and writes a manifest plus a JSON file with layout and performance
measurements. Re-run it after any frontend change:

    trunk build --release
    python3 labs/lab4/e2e/generate_graphics.py

By default the built ``caelus/dist`` directory is served on a free local port.
To use an already running server:

    python3 labs/lab4/e2e/generate_graphics.py --base-url http://127.0.0.1:8123/

Only Chromium is required; the suite itself is browser-agnostic.
"""

from __future__ import annotations

import argparse
import functools
import json
import shutil
import socket
import sys
import threading
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from playwright.sync_api import Browser, Page, sync_playwright

HERE = Path(__file__).resolve().parent
LAB4 = HERE.parent
ROOT = LAB4.parents[1]
DIST = ROOT / "caelus" / "dist"
DEFAULT_OUTPUT = LAB4 / "evidence" / "graphics"

sys.path.insert(0, str(HERE))
from pages import AppPage  # noqa: E402

SAMPLE = '''term "start"
io "x"
do "y"

if "??" {
  do "z"
  io "w"
} else {
  do "8"
}
term "end"
'''
SAMPLE_TEXTS = {"start", "x", "y", "??", "z", "w", "8", "end"}

NESTED = '''term "start"
if "outer" {
  if "inner" {
    do "yes"
  } else {
    do "no"
  }
} else {
  do "other"
}
term "end"
'''
NESTED_TEXTS = {"start", "outer", "inner", "yes", "no", "other", "end"}

LINEAR = 'term "start"\ndo "work"\nterm "end"\n'
LINEAR_TEXTS = {"start", "work", "end"}


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, _format, *_args):
        pass


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def serve(directory: Path) -> tuple[ThreadingHTTPServer, str]:
    port = free_port()
    handler = functools.partial(QuietHandler, directory=str(directory))
    server = ThreadingHTTPServer(("127.0.0.1", port), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{port}/"


class Graphics:
    """Captures named screenshots plus the metrics quoted in the reports."""

    def __init__(self, page: Page, app: AppPage, output: Path) -> None:
        self.page = page
        self.app = app
        self.output = output
        self.entries: list[dict] = []
        self.metrics: dict[str, dict] = {}

    def shot(self, filename: str, title: str, description: str) -> None:
        path = self.output / filename
        self.page.screenshot(path=str(path), full_page=False)
        self.entries.append(
            {
                "file": filename,
                "title": title,
                "description": description,
                "viewport": self.page.viewport_size,
            }
        )

    def document_metrics(self) -> dict:
        return self.page.evaluate(
            """
            () => ({
                scrollWidth: document.documentElement.scrollWidth,
                clientWidth: document.documentElement.clientWidth,
                scrollHeight: document.documentElement.scrollHeight,
                clientHeight: document.documentElement.clientHeight,
            })
            """
        )

    def preview_box(self) -> dict:
        box = self.app.preview.svg.bounding_box()
        return {
            "width": round(box["width"], 1) if box else None,
            "height": round(box["height"], 1) if box else None,
        }

    def startup(self) -> None:
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.app.editor.expect_line_count(len(SAMPLE.splitlines()))
        self.metrics["startup"] = {
            "blocks": self.app.preview.block_count(),
            "line_numbers": self.app.editor.line_count(),
            "document": self.document_metrics(),
            "preview": self.preview_box(),
        }
        self.shot(
            "01-startup-light.png",
            "Стартовое состояние",
            "SAMPLE загружен, предпросмотр построен без ввода пользователя.",
        )

    def all_blocks(self) -> None:
        self.app.editor.fill(SAMPLE)
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.shot(
            "02-all-block-types.png",
            "Все формы блоков",
            "term, io, do, if/else: терминаторы, параллелограммы, прямоугольники, ромб.",
        )

    def nested(self) -> None:
        self.app.editor.fill(NESTED)
        self.app.preview.expect_block_texts(NESTED_TEXTS)
        self.shot(
            "03-nested-decision.png",
            "Вложенное ветвление",
            "Два ромба, отдельные строки сетки, ветви else на разных уровнях.",
        )

    def parameters(self) -> None:
        self.app.select_tab("Parameters")
        for name, value in (
            ("Size A", "30"),
            ("Size B", "45"),
            ("Horizontal distance", "55"),
            ("Vertical distance", "40"),
            ("Arrow offset", "3"),
            ("Line width", "0.8"),
        ):
            self.app.parameters.set(name, value)
        self.app.parameters.expect_no_error("Size A")
        self.shot(
            "04-parameters.png",
            "Параметры отрисовки",
            "Все шесть параметров изменены; ошибок валидации нет.",
        )

    def export(self) -> None:
        self.app.select_tab("Export")
        self.app.export.set_name("course-work")
        self.shot(
            "05-export.png",
            "Экспорт",
            "Базовое имя course-work, кнопки LaTeX и SVG доступны.",
        )

    def error_state(self) -> None:
        self.app.select_tab("Editor")
        self.app.editor.fill('term "start"\n???\n')
        self.app.errors.expect_text("parse error at line 2")
        self.app.select_tab("Preview")
        self.shot(
            "06-parse-error.png",
            "Ошибка разбора",
            "Панель ошибок содержит позицию (строка 2) и описание.",
        )

    def empty_state(self) -> None:
        self.app.editor.fill("")
        self.app.errors.expect_text("empty flowchart")
        self.app.select_tab("Preview")
        self.shot(
            "07-empty.png",
            "Пустой исходник",
            "Предпросмотр очищен, показано сообщение empty flowchart.",
        )

    def dark(self) -> None:
        self.page.emulate_media(color_scheme="dark")
        self.page.wait_for_function(
            "window.matchMedia('(prefers-color-scheme: dark)').matches"
        )
        self.app.editor.fill(SAMPLE)
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.metrics["dark_background"] = self.app.body_background()
        self.shot(
            "08-dark-theme.png",
            "Тёмная тема",
            "Палитра переключается по prefers-color-scheme.",
        )
        self.page.emulate_media(color_scheme="light")
        self.page.wait_for_function(
            "!window.matchMedia('(prefers-color-scheme: dark)').matches"
        )

    def narrow(self) -> None:
        self.page.set_viewport_size({"width": 1024, "height": 768})
        self.app.editor.fill(SAMPLE)
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.metrics["viewport_1024"] = {
            "document": self.document_metrics(),
            "preview": self.preview_box(),
        }
        self.shot(
            "09-narrow-1024.png",
            "Ширина 1024×768",
            "Минимальная поддерживаемая ширина; переполнения нет.",
        )

    def widths(self) -> None:
        for width, height in ((1024, 768), (1280, 800), (1920, 1080)):
            self.page.set_viewport_size({"width": width, "height": height})
            self.app.editor.fill(SAMPLE)
            self.app.preview.expect_block_texts(SAMPLE_TEXTS)
            self.metrics[f"viewport_{width}"] = {
                "document": self.document_metrics(),
                "preview": self.preview_box(),
            }

    def zoom(self) -> None:
        self.page.set_viewport_size({"width": 1280, "height": 800})
        self.app.editor.fill(SAMPLE)
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        for zoom in ("1", "1.25", "1.5"):
            self.page.evaluate(
                "value => { document.documentElement.style.zoom = value; }", zoom
            )
            self.metrics[f"zoom_{zoom}"] = {
                "document": self.document_metrics(),
                "editor_visible": self.app.editor.textarea.is_visible(),
                "preview_visible": self.app.preview.svg.is_visible(),
            }
        self.page.evaluate("() => { document.documentElement.style.zoom = '1'; }")

    def hundred_blocks(self) -> None:
        self.page.set_viewport_size({"width": 1024, "height": 768})
        source = 'term "start"\n' + "".join(
            f'do "step {index}"\n' for index in range(1, 99)
        ) + 'term "end"\n'
        elapsed_ms = self.page.evaluate(
            """
            async source => {
                const textarea = document.querySelector('#editor-area');
                const start = performance.now();
                textarea.value = source;
                textarea.dispatchEvent(new InputEvent('input', {bubbles: true}));
                await new Promise(resolve =>
                    requestAnimationFrame(() => requestAnimationFrame(resolve))
                );
                return performance.now() - start;
            }
            """,
            source,
        )
        self.app.preview.expect_blocks_at_least(100)
        self.metrics["hundred_blocks"] = {
            "render_ms": round(elapsed_ms, 1),
            "blocks": self.app.preview.block_count(),
            "document": self.document_metrics(),
            "preview": self.preview_box(),
            "budget_ms": 500,
            "within_budget": elapsed_ms < 500,
        }
        self.shot(
            "10-hundred-blocks.png",
            "100 блоков",
            "Предельный объём из NFR-1; схема масштабируется внутри панели.",
        )

    def mobile(self, browser: Browser, base_url: str) -> None:
        context = browser.new_context(
            viewport={"width": 390, "height": 844},
            color_scheme="light",
            locale="en-US",
        )
        page = context.new_page()
        app = AppPage(page, base_url)
        app.goto()
        app.editor.fill(LINEAR)
        app.preview.expect_block_texts(LINEAR_TEXTS)
        app.select_tab("Parameters")
        app.select_tab("Editor")
        page.screenshot(path=str(self.output / "11-mobile-390.png"), full_page=False)
        self.metrics["mobile_390"] = {
            "document": page.evaluate(
                """
                () => ({
                    scrollWidth: document.documentElement.scrollWidth,
                    clientWidth: document.documentElement.clientWidth,
                    scrollHeight: document.documentElement.scrollHeight,
                    clientHeight: document.documentElement.clientHeight,
                })
                """
            ),
            "editor_visible": app.editor.textarea.is_visible(),
        }
        self.entries.append(
            {
                "file": "11-mobile-390.png",
                "title": "Мобильная эмуляция 390×844",
                "description": "Приложение загружается и остаётся управляемым вне гарантированной ширины NFR-3.",
                "viewport": {"width": 390, "height": 844},
            }
        )
        context.close()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-url", default=None)
    parser.add_argument("--dist", default=str(DIST))
    parser.add_argument("--output", default=str(DEFAULT_OUTPUT))
    parser.add_argument("--browser", default="chromium")
    parser.add_argument("--headed", action="store_true")
    args = parser.parse_args()

    output = Path(args.output).resolve()
    output.mkdir(parents=True, exist_ok=True)
    server = None
    base_url = args.base_url
    if base_url is None:
        dist = Path(args.dist).resolve()
        if not (dist / "index.html").exists():
            print(f"error: {dist}/index.html is missing; run `trunk build --release`", file=sys.stderr)
            return 2
        server, base_url = serve(dist)

    with sync_playwright() as playwright:
        browser_type = getattr(playwright, args.browser)
        browser = browser_type.launch(headless=not args.headed)
        context = browser.new_context(
            viewport={"width": 1280, "height": 800},
            color_scheme="light",
            locale="en-US",
            device_scale_factor=1,
        )
        page = context.new_page()
        page.set_default_timeout(5_000)
        page.set_default_navigation_timeout(20_000)
        app = AppPage(page, base_url)
        app.goto()

        graphics = Graphics(page, app, output)
        graphics.startup()
        graphics.all_blocks()
        graphics.nested()
        graphics.parameters()
        graphics.export()
        graphics.error_state()
        graphics.empty_state()
        graphics.dark()
        graphics.narrow()
        graphics.widths()
        graphics.zoom()
        graphics.hundred_blocks()
        graphics.mobile(browser, base_url)

        favicon = Path(args.dist).resolve().parent / "public" / "favicon.svg"
        if not favicon.exists():
            favicon = Path(args.dist).resolve() / "favicon.svg"
        if favicon.exists():
            shutil.copyfile(favicon, output / "favicon.svg")
            graphics.entries.append(
                {
                    "file": "favicon.svg",
                    "title": "Favicon",
                    "description": "Иконка вкладки браузера из статической сборки.",
                    "viewport": None,
                }
            )

        manifest = {
            "generated_at": time.strftime("%Y-%m-%dT%H:%M:%S"),
            "base_url": base_url,
            "browser": args.browser,
            "browser_version": browser.version,
            "screenshots": graphics.entries,
            "metrics": graphics.metrics,
        }
        (output / "manifest.json").write_text(
            json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )

        print(f"generated {len(graphics.entries)} files in {output}")
        for entry in graphics.entries:
            print(f"  {entry['file']}: {entry['title']}")
        print(f"metrics: {output / 'manifest.json'}")
        context.close()
        browser.close()

    if server is not None:
        server.shutdown()
        server.server_close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
