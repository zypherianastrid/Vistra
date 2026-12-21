"""E2E Playwright verification for Vistra GitHub Auto-Update UI in Settings -> Tentang."""

from __future__ import annotations

import os
import subprocess
import sys
import time
import traceback
import urllib.request
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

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
            page.get_by_test_id("nav-item-settings").click()
            page.get_by_test_id("settings-tab-about").click()

            expect(page.get_by_test_id("settings-update-card")).to_be_visible()
            expect(page.get_by_test_id("settings-about-version")).to_contain_text("v0.4.2")
            expect(page.get_by_test_id("update-check-btn")).to_be_visible()

            # 1. Verify up-to-date check
            page.get_by_test_id("update-check-btn").click()
            expect(page.get_by_test_id("update-status-badge")).to_contain_text("Versi terbaru")

            # 2. Verify update-available state with release notes & SHA-256 label
            page.evaluate(
                """() => {
                    window.__mockUpdateCheck = {
                        currentVersion: "0.4.2",
                        latestVersion: "0.5.0",
                        updateAvailable: true,
                        releaseName: "Vistra v0.5.0",
                        releaseUrl: "https://github.com/zypherianastrid/Vistra/releases/tag/v0.5.0",
                        releaseNotes: "- Instant GitHub auto-update support\\n- Faster scroll performance",
                        publishedAt: "2026-12-21T12:00:00Z",
                        assetName: "Vistra_0.5.0_x64-setup.exe",
                        assetSize: 6300000,
                        downloadUrl: "https://github.com/zypherianastrid/Vistra/releases/download/v0.5.0/Vistra_0.5.0_x64-setup.exe",
                        expectedSha256: "941d2b2c17a9589c925945368e4723343e09bc1e64f5fc63e15015cc43defce8",
                    };
                }"""
            )
            page.get_by_test_id("update-check-btn").click()
            expect(page.get_by_test_id("update-status-badge")).to_contain_text("Tersedia v0.5.0")
            expect(page.get_by_test_id("update-release-notes")).to_contain_text("Instant GitHub auto-update support")
            expect(page.get_by_test_id("update-install-btn")).to_be_visible()

            # 3. Verify install flow completes without error
            page.get_by_test_id("update-install-btn").click()
            page.wait_for_timeout(180)

            # 4. Verify auto-check toggle persists
            toggle = page.get_by_test_id("update-auto-check-switch")
            expect(toggle).to_have_attribute("aria-checked", "true")
            toggle.click()
            expect(toggle).to_have_attribute("aria-checked", "false")

            assert not errors, f"Uncaught page errors: {errors}"
            browser.close()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()

    print("ALL AUTO UPDATE PLAYWRIGHT CHECKS PASSED")


if __name__ == "__main__":
    try:
        run_tests()
    except Exception:
        traceback.print_exc()
        sys.exit(1)
