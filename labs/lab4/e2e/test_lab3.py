"""System/UI test cases for laboratory work 3.

The cases are numbered according to ``labs/lab3/TEST_CASES.md``. Each test is
independent: a fresh browser context and a fresh application instance are
created in ``AppTestCase.setUp``.
"""

from __future__ import annotations

import time
import unittest
from pathlib import Path

from playwright.sync_api import expect

from base import DOWNLOADS, AppTestCase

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

LINEAR = 'term "start"\ndo "work"\nterm "end"\n'
LINEAR_TEXTS = {"start", "work", "end"}

DECISION = '''term "start"
if "ok?" {
  do "yes"
} else {
  io "no"
}
term "end"
'''
DECISION_TEXTS = {"start", "ok?", "yes", "no", "end"}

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


class TestCases(AppTestCase):
    # ------------------------------------------------------------------
    # Editor / parser
    # ------------------------------------------------------------------

    def test_tc01_valid_dsl_with_all_statements_renders(self):
        # Arrange / Act
        self.app.editor.fill(SAMPLE)

        # Assert
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.app.errors.expect_empty()

    def test_tc02_empty_source_reports_empty_state(self):
        # Arrange / Act
        self.app.editor.fill("  \n\t; \n")

        # Assert
        self.app.errors.expect_text("empty flowchart")
        expect(self.app.preview.blocks).to_have_count(0)

    def test_tc03_parse_error_contains_position_and_message(self):
        # Arrange / Act
        self.app.editor.fill("not a statement")

        # Assert
        self.app.errors.expect_text("parse error at line 1, column 1")
        self.app.errors.expect_text("unexpected input")
        self.app.errors.expect_text("not a statement")

    def test_tc04_parse_error_reports_correct_line(self):
        # Arrange / Act
        self.app.editor.fill('term "start"\n\nnot a statement\n')

        # Assert
        self.app.errors.expect_text("parse error at line 3, column 1")

    def test_tc05_initial_line_numbers_match_sample(self):
        # Arrange
        expected = len(SAMPLE.splitlines())

        # Act / Assert
        self.app.editor.expect_line_count(expected)

    def test_tc06_line_numbers_update_with_input(self):
        # Arrange / Act / Assert
        self.app.editor.fill('term "a"\ndo "b"\nterm "c"')
        self.app.editor.expect_line_count(3)

        self.app.editor.fill('term "only"')
        self.app.editor.expect_line_count(1)

    def test_tc07_preview_updates_on_input(self):
        # Arrange / Act
        self.app.editor.fill(LINEAR)

        # Assert
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        self.assertEqual(set(self.app.preview.block_texts()), LINEAR_TEXTS)

    def test_tc08_parse_error_is_shown_in_errors_panel(self):
        # Arrange / Act
        self.app.editor.fill('term "start"\n???\n')

        # Assert
        self.app.errors.expect_text("parse error at line 2")
        # The error panel is a separate region, not a part of the preview SVG.
        self.assertEqual(self.app.page.locator("#errors").count(), 1)
        self.assertEqual(self.app.page.locator("#flowchart-preview #errors").count(), 0)

    def test_tc09_if_else_renders_both_branches(self):
        # Arrange / Act
        self.app.editor.fill(DECISION)

        # Assert
        self.app.preview.expect_block_texts(DECISION_TEXTS)
        self.assertEqual(self.app.preview.shape_count("#diamond"), 1)
        self.assertGreaterEqual(self.app.preview.arrow_count(), 5)

    def test_tc10_nested_if_else_has_distinct_rows(self):
        # Arrange / Act
        self.app.editor.fill(NESTED)

        # Assert
        self.app.preview.expect_block_texts(NESTED_TEXTS)
        self.assertEqual(self.app.preview.shape_count("#diamond"), 2)
        centers = {
            (round(box["cx"], 1), round(box["cy"], 1))
            for box in self.app.preview.block_boxes()
        }
        self.assertEqual(len(centers), len(NESTED_TEXTS))

    # ------------------------------------------------------------------
    # Preview / geometry
    # ------------------------------------------------------------------

    def test_tc11_all_block_shapes_are_rendered(self):
        # Arrange / Act
        self.app.editor.fill(SAMPLE)

        # Assert
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.assertEqual(self.app.preview.shape_count("#terminal"), 2)
        self.assertEqual(self.app.preview.shape_count("#io"), 2)
        self.assertEqual(self.app.preview.shape_count("#rect"), 3)
        self.assertEqual(self.app.preview.shape_count("#diamond"), 1)

    def test_tc12_arrow_tips_follow_entry_side(self):
        # Arrange: a straight top-to-bottom chain uses line tips.
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)

        # Assert: no visible arrow-head symbols for line tips.
        self.assertEqual(self.app.preview.arrow_count(), 2)
        self.assertEqual(self.app.preview.visible_tip_hrefs(), [])

        # Act: branching flow needs a dotted/arrow head at the merge point.
        self.app.editor.fill(DECISION)
        self.app.preview.expect_block_texts(DECISION_TEXTS)

        # Assert
        self.assertGreaterEqual(self.app.preview.arrow_count(), 5)
        tips = self.app.preview.visible_tip_hrefs()
        self.assertTrue("#tip-dotted" in tips or "#tip-arrow" in tips)

    def test_tc13_preview_is_svg_with_positive_viewbox(self):
        # Arrange / Act
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)

        # Assert
        self.assertEqual(self.app.preview.svg.evaluate("element => element.tagName"), "svg")
        view_box = self.app.preview.view_box()
        self.assertEqual(len(view_box), 4)
        self.assertGreater(view_box[2], 0)
        self.assertGreater(view_box[3], 0)
        self.assertEqual(self.app.preview.block_count(), 3)
        self.assertEqual(self.app.preview.arrow_count(), 2)

    def test_tc14_linear_layout_centers_blocks_on_grid(self):
        # Arrange / Act
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        boxes = sorted(self.app.preview.block_boxes(), key=lambda box: box["cy"])

        # Assert
        self.assertEqual(len(boxes), 3)
        for box in boxes[1:]:
            self.assertAlmostEqual(box["cx"], boxes[0]["cx"], delta=0.1)
        self.assertAlmostEqual(boxes[1]["cy"] - boxes[0]["cy"], 30.0, delta=0.2)
        self.assertAlmostEqual(boxes[2]["cy"] - boxes[1]["cy"], 30.0, delta=0.2)

    def test_tc15_narrow_blocks_keep_valid_geometry(self):
        # Arrange
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        self.app.select_tab("Parameters")
        self.app.parameters.set("Size B", "8")

        # Act
        self.app.select_tab("Preview")

        # Assert
        self.assertTrue(all(width >= 0 for width in self.app.preview.textbox_widths()))
        terminal_path = self.app.preview.symbol_path("terminal").lower()
        self.assertNotIn("nan", terminal_path)
        self.assertNotIn("inf", terminal_path)
        view_box = self.app.preview.view_box()
        self.assertGreater(view_box[2], 0)
        self.assertGreater(view_box[3], 0)

    def test_tc16_size_parameters_update_symbols(self):
        # Arrange
        self.app.select_tab("Parameters")
        self.app.parameters.set("Size A", "40")
        self.app.parameters.set("Size B", "60")

        # Act
        self.app.select_tab("Preview")
        rect = self.app.page.locator("#flowchart-preview symbol#rect rect")

        # Assert
        expect(rect).to_have_attribute("width", "60")
        expect(rect).to_have_attribute("height", "40")

    def test_tc17_distance_and_line_width_update_preview(self):
        # Arrange
        self.app.select_tab("Parameters")
        self.app.parameters.set("Vertical distance", "50")
        self.app.parameters.set("Horizontal distance", "60")
        self.app.parameters.set("Line width", "1.2")
        self.app.select_tab("Editor")

        # Act
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)

        # Assert
        boxes = sorted(self.app.preview.block_boxes(), key=lambda box: box["cy"])
        self.assertAlmostEqual(boxes[1]["cy"] - boxes[0]["cy"], 50.0, delta=0.2)
        self.assertAlmostEqual(boxes[2]["cy"] - boxes[1]["cy"], 50.0, delta=0.2)
        strokes = self.app.preview.arrow_paths.evaluate_all(
            "elements => elements.map(element => element.getAttribute('stroke-width'))"
        )
        self.assertTrue(strokes)
        self.assertTrue(all(value == "1.2" for value in strokes), strokes)

    # ------------------------------------------------------------------
    # Parameters validation
    # ------------------------------------------------------------------

    def test_tc18_non_numeric_parameter_is_highlighted(self):
        # Arrange
        self.app.select_tab("Parameters")
        before = self.app.parameters.border_color("Size A")

        # Act
        self.app.parameters.set("Size A", "abc")

        # Assert
        self.app.parameters.expect_error("Size A", "invalid float literal")
        self.assertNotEqual(self.app.parameters.border_color("Size A"), before)
        rect = self.app.page.locator("#flowchart-preview symbol#rect rect")
        expect(rect).to_have_attribute("height", "20")

        # Act: a valid value clears the error.
        self.app.parameters.set("Size A", "20")

        # Assert
        self.app.parameters.expect_no_error("Size A")

    def test_tc19_negative_parameter_is_rejected(self):
        # Arrange
        self.app.select_tab("Parameters")

        # Act
        self.app.parameters.set("Size A", "-20")

        # Assert
        self.app.parameters.expect_error("Size A")
        self.app.parameters.expect_no_error("Size B")
        rect = self.app.page.locator("#flowchart-preview symbol#rect rect")
        expect(rect).to_have_attribute("height", "20")
        self.assertGreater(self.app.preview.view_box()[2], 0)

    def test_tc20_non_finite_parameter_is_rejected(self):
        # Arrange
        self.app.select_tab("Parameters")

        # Act / Assert
        for value in ("NaN", "inf"):
            self.app.parameters.set("Size A", value)
            self.app.parameters.expect_error("Size A")
            rect = self.app.page.locator("#flowchart-preview symbol#rect rect")
            expect(rect).to_have_attribute("height", "20")

    # ------------------------------------------------------------------
    # Tabs
    # ------------------------------------------------------------------

    def test_tc21_tabs_switch_panels(self):
        # Act / Assert
        self.app.select_tab("Parameters")
        expect(self.app.page.locator("#units")).to_be_visible()
        expect(self.app.page.locator("#editor-container")).to_be_hidden()

        self.app.select_tab("Export")
        expect(self.app.page.locator("#export")).to_be_visible()
        expect(self.app.page.locator("#flowchart-preview")).to_be_hidden()

        self.app.select_tab("Editor")
        expect(self.app.page.locator("#editor-container")).to_be_visible()

        self.app.select_tab("Preview")
        expect(self.app.page.locator("#flowchart-preview")).to_be_visible()

    def test_tc22_left_and_right_tabs_are_independent(self):
        # Act
        self.app.select_tab("Export")
        self.app.select_tab("Parameters")

        # Assert: left pane shows Parameters, right pane still shows Export.
        expect(self.app.page.locator("#units")).to_be_visible()
        expect(self.app.page.locator("#export")).to_be_visible()
        expect(self.app.page.locator("#editor-container")).to_be_hidden()
        expect(self.app.page.locator("#flowchart-preview")).to_be_hidden()

        # Act / Assert: both panes can return to their first tabs.
        self.app.select_tab("Editor")
        self.app.select_tab("Preview")
        expect(self.app.page.locator("#editor-container")).to_be_visible()
        expect(self.app.page.locator("#flowchart-preview")).to_be_visible()

    # ------------------------------------------------------------------
    # Export
    # ------------------------------------------------------------------

    def test_tc23_latex_export_downloads_file(self):
        # Arrange
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        self.app.select_tab("Export")

        # Act
        self.assertEqual(self.app.export.name(), "flowchart")
        download = self.app.export.download_latex(DOWNLOADS / "TC-23.tex")
        content = (DOWNLOADS / "TC-23.tex").read_text(encoding="utf-8")

        # Assert
        self.assertEqual(download.suggested_filename, "flowchart.tex")
        self.assertIn(r"\documentclass", content)
        self.assertIn(r"\begin{tikzpicture}", content)
        self.assertIn(r"\node", content)
        self.assertIn("{start}", content)
        self.assertIn(r"\draw", content)

    def test_tc24_latex_export_uses_configured_units(self):
        # Arrange
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        self.app.select_tab("Parameters")
        self.app.parameters.set("Size A", "40")
        self.app.parameters.set("Line width", "1.2")
        self.app.select_tab("Export")

        # Act
        self.app.export.download_latex(DOWNLOADS / "TC-24.tex")
        content = (DOWNLOADS / "TC-24.tex").read_text(encoding="utf-8")

        # Assert
        self.assertIn(r"\setlength{\sizea}{40mm}", content)
        self.assertIn(r"\newcommand{\basicthin}{1.2mm}", content)

    def test_tc25_latex_export_escapes_special_characters(self):
        # Arrange
        self.app.editor.fill('do "100% of A_B & C#1 $5"\n')
        self.app.preview.expect_block_texts({"100% of A_B & C#1 $5"})
        self.app.select_tab("Export")

        # Act
        self.app.export.download_latex(DOWNLOADS / "TC-25.tex")
        content = (DOWNLOADS / "TC-25.tex").read_text(encoding="utf-8")

        # Assert
        self.assertIn(r"100\% of A\_B \& C\#1 \$5", content)

    def test_tc26_svg_export_downloads_file(self):
        # Arrange
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        self.app.select_tab("Export")

        # Act
        download = self.app.export.download_svg(DOWNLOADS / "TC-26.svg")
        content = (DOWNLOADS / "TC-26.svg").read_text(encoding="utf-8")

        # Assert
        self.assertEqual(download.suggested_filename, "flowchart.svg")
        self.assertIn("<svg", content)
        self.assertIn('id="flowchart-preview"', content)
        self.assertIn('<symbol id="rect"', content)
        self.assertIn(">start<", content)

    def test_tc27_custom_export_base_name(self):
        # Arrange
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        self.app.select_tab("Export")
        self.app.export.set_name("my-scheme")

        # Act
        latex = self.app.export.download_latex(DOWNLOADS / "TC-27.tex")
        svg = self.app.export.download_svg(DOWNLOADS / "TC-27.svg")

        # Assert
        self.assertEqual(latex.suggested_filename, "my-scheme.tex")
        self.assertEqual(svg.suggested_filename, "my-scheme.svg")

    def test_tc28_empty_export_name_falls_back_to_flowchart(self):
        # Arrange
        self.app.editor.fill(LINEAR)
        self.app.preview.expect_block_texts(LINEAR_TEXTS)
        self.app.select_tab("Export")
        self.app.export.set_name("")

        # Act
        latex = self.app.export.download_latex(DOWNLOADS / "TC-28.tex")
        svg = self.app.export.download_svg(DOWNLOADS / "TC-28.svg")

        # Assert
        self.assertEqual(latex.suggested_filename, "flowchart.tex")
        self.assertEqual(svg.suggested_filename, "flowchart.svg")

    # ------------------------------------------------------------------
    # Theme and non-functional requirements
    # ------------------------------------------------------------------

    def test_tc29_theme_follows_system_preference(self):
        # Arrange
        light = self.app.body_background()

        # Act
        self.app.page.emulate_media(color_scheme="dark")
        self.app.page.wait_for_function(
            "window.matchMedia('(prefers-color-scheme: dark)').matches"
        )
        dark = self.app.body_background()

        # Assert
        self.assertNotEqual(light, dark)
        self.assertEqual(light, "rgb(239, 241, 245)")
        self.assertEqual(dark, "rgb(30, 30, 46)")

        # Act: returning to the light preference restores the light palette.
        self.app.page.emulate_media(color_scheme="light")
        self.app.page.wait_for_function(
            "!window.matchMedia('(prefers-color-scheme: dark)').matches"
        )
        self.assertEqual(self.app.body_background(), light)

    def test_tc30_hundred_blocks_render_within_budget(self):
        # Arrange
        source = 'term "start"\n' + "".join(
            f'do "step {index}"\n' for index in range(1, 99)
        ) + 'term "end"\n'

        # Act
        elapsed_ms = self.app.page.evaluate(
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

        # Assert
        self.assertLess(elapsed_ms, 500.0, f"render took {elapsed_ms:.1f} ms")

    def test_tc31_1024_layout_has_no_overflow(self):
        # Arrange
        self.app.page.set_viewport_size({"width": 1024, "height": 768})
        self.app.editor.fill(SAMPLE)
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)

        # Act
        fits, metrics = self.app.no_document_overflow()

        # Assert
        self.assertTrue(fits, metrics)

    def test_tc32_initial_preview_matches_sample(self):
        # Arrange / Act: no input events have been sent, the editor still
        # contains the SAMPLE source loaded at startup.

        # Assert
        self.app.preview.expect_block_texts(SAMPLE_TEXTS)
        self.app.errors.expect_empty()

    def test_tc33_empty_flowchart_does_not_export_file(self):
        # Arrange
        self.app.editor.fill("")
        self.app.errors.expect_text("empty flowchart")
        self.app.select_tab("Export")
        anchor = self.app.page.locator("#export a")

        # Act
        self.app.export.buttons.nth(0).click()
        self.app.export.buttons.nth(1).click()

        # Assert: no blob URL and no download were produced.
        self.assertIsNone(anchor.get_attribute("href"))


if __name__ == "__main__":
    unittest.main()
