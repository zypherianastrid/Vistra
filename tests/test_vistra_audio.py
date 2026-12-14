"""E2E Playwright verification for Vistra Audio Formats, Gallery Audio Filter & Audio Stage."""

from __future__ import annotations

import os
import subprocess
import sys
import time
import traceback
import urllib.request
from pathlib import Path

from playwright.sync_api import Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parent.parent
BASE_URL = "http://127.0.0.1:1420"


def wait_for_server(url: str, timeout_s: float = 20.0) -> None:
    deadline = time.time() + timeout_s
    while time.time() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=1.5) as resp:
                if resp.status == 200:
                    return
        except Exception:
            time.sleep(0.25)
    raise TimeoutError(f"Vite dev server did not respond at {url} within {timeout_s}s")


def start_vite() -> subprocess.Popen[bytes]:
    npm_cmd = "npm.cmd" if os.name == "nt" else "npm"
    return subprocess.Popen(
        [npm_cmd, "run", "dev"],
        cwd=str(ROOT),
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )


def assert_no_native_interactive(page: Page) -> None:
    forbidden = page.locator(
        "button, input, select, textarea, option, dialog, details, progress"
    )
    assert forbidden.count() == 0, f"Found forbidden native elements: {forbidden.count()}"


def run_tests() -> None:
    proc = start_vite()
    try:
        wait_for_server(BASE_URL)
        with sync_playwright() as p:
            browser = p.chromium.launch()
            page = browser.new_page(viewport={"width": 1280, "height": 800})
            errors: list[str] = []
            page.on("pageerror", lambda err: errors.append(str(err)))

            page.goto(BASE_URL, wait_until="networkidle")
            expect(page.get_by_test_id("gallery-view")).to_be_visible()

            # 1. Verify Audio filter pill exists and filters strictly to audio items
            audio_filter = page.get_by_test_id("media-filter-audio")
            expect(audio_filter).to_be_visible()
            audio_filter.click()
            expect(page.get_by_test_id("gallery-view")).to_have_attribute("data-total-count", "3")

            tiles = page.locator("[data-testid^='photo-tile-']")
            assert tiles.count() == 3, f"Expected 3 demo audio tiles, got {tiles.count()}"
            expect(page.locator("[data-testid^='audio-thumb-placeholder-']").first).to_be_visible()
            expect(page.locator("[data-testid^='audio-badge-']").first).to_be_visible()

            # 2. Verify extension filter for FLAC & MP3 narrows audio results cleanly
            page.get_by_test_id("gallery-filter-btn").click()
            expect(page.get_by_test_id("gallery-filter-popover")).to_be_visible()
            page.get_by_test_id("filter-ext-flac").click()
            expect(page.get_by_test_id("gallery-view")).to_have_attribute("data-total-count", "1")
            page.get_by_test_id("filter-ext-mp3").click()
            expect(page.get_by_test_id("gallery-view")).to_have_attribute("data-total-count", "2")
            page.get_by_test_id("gallery-filter-reset-btn").click()
            page.keyboard.press("Escape")

            # 3. Verify photo-only Compare & Batch Edit remain disabled when selecting audio items
            tiles.nth(0).click(modifiers=["Control"])
            tiles.nth(1).click(modifiers=["Control"])
            expect(page.get_by_test_id("selection-toolbar")).to_be_visible()
            assert page.get_by_test_id("bulk-compare-btn").count() == 0
            assert page.get_by_test_id("bulk-batch-edit-btn").count() == 0
            page.keyboard.press("Escape")

            # 4. Open first audio item -> dedicated Audio Stage & VLC DSP controls
            tiles.first.click()
            expect(page.get_by_test_id("video-player")).to_be_visible()
            expect(page.get_by_test_id("audio-stage")).to_be_visible()
            expect(page.get_by_test_id("audio-visualizer")).to_be_visible()
            expect(page.get_by_test_id("audio-element")).to_have_count(1)
            page.wait_for_function(
                "() => { const a = document.querySelector('[data-testid=\"audio-element\"]'); return Boolean(a && Number.isFinite(a.duration) && a.duration > 0.3); }",
                timeout=8000,
            )

            # Video-only buttons hidden, audio-relevant controls kept
            assert page.get_by_test_id("video-capture-btn").count() == 0
            assert page.get_by_test_id("video-pip-btn").count() == 0
            assert page.get_by_test_id("video-aspect-btn").count() == 0
            assert page.get_by_test_id("video-crop-btn").count() == 0

            # Toggle Play, Speed, EQ, Info Panel, and Hide UI -> Esc restore
            page.get_by_test_id("video-play-btn").click()
            page.wait_for_timeout(150)
            page.keyboard.press("]")
            expect(page.get_by_test_id("video-osd")).to_be_visible()

            page.get_by_test_id("video-advanced-toggle").click()
            expect(page.get_by_test_id("video-advanced-panel")).to_be_visible()
            page.get_by_test_id("video-effects-tab-audio").click()
            page.get_by_test_id("video-eq-toggle").click()
            page.get_by_test_id("video-advanced-toggle").click()

            page.get_by_test_id("video-info-btn").click()
            info_panel = page.get_by_test_id("viewer-info-panel")
            expect(info_panel).to_be_visible()
            assert info_panel.get_attribute("data-audio-panel") == "true"
            expect(info_panel).to_contain_text("Audio")
            page.get_by_test_id("video-info-btn").click()

            page.get_by_test_id("video-hide-ui-btn").click()
            assert page.get_by_test_id("video-player").get_attribute("data-ui-hidden") == "true"
            page.keyboard.press("Escape")
            page.wait_for_timeout(100)
            assert page.get_by_test_id("video-player").get_attribute("data-ui-hidden") == "false"

            # Next audio track
            fname1 = page.get_by_test_id("viewer-filename").inner_text()
            page.get_by_test_id("video-next-btn").click()
            fname2 = page.get_by_test_id("viewer-filename").inner_text()
            assert fname2 != fname1, f"Expected navigation to next audio track, got {fname2}"

            page.get_by_test_id("viewer-back-btn").click()
            expect(page.get_by_test_id("gallery-view")).to_be_visible()

            assert_no_native_interactive(page)
            assert not errors, f"Uncaught page errors: {errors}"
            browser.close()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()

    print("ALL VISTRA AUDIO FORMATS PLAYWRIGHT CHECKS PASSED")


if __name__ == "__main__":
    try:
        run_tests()
    except Exception:
        traceback.print_exc()
        sys.exit(1)
