#!/usr/bin/env python3
"""Runs the Playwright UI suite and writes a machine-readable report.

Examples:
    python3 labs/lab4/e2e/run.py
    BROWSER=firefox python3 labs/lab4/e2e/run.py
    python3 labs/lab4/e2e/run.py --base-url http://127.0.0.1:8123/
"""

from __future__ import annotations

import argparse
import functools
import json
import os
import socket
import sys
import threading
import time
import unittest
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
LAB4 = HERE.parent
DIST = LAB4.parents[1] / "caelus" / "dist"
EVIDENCE = LAB4 / "evidence"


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
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, f"http://127.0.0.1:{port}/"


class JsonResult(unittest.TextTestResult):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.started: dict[str, float] = {}
        self.records: dict[str, dict] = {}

    def startTest(self, test):
        super().startTest(test)
        self.started[test.id()] = time.perf_counter()

    def _record(self, test, status: str, details: str = ""):
        self.records[test.id()] = {
            "id": test.id(),
            "name": test._testMethodName,
            "status": status,
            "duration_s": round(time.perf_counter() - self.started[test.id()], 3),
            "details": details,
        }

    def addSuccess(self, test):
        super().addSuccess(test)
        self._record(test, "passed")

    def addFailure(self, test, err):
        super().addFailure(test, err)
        self._record(test, "failed", self._exc_info_to_string(err, test))

    def addError(self, test, err):
        super().addError(test, err)
        self._record(test, "error", self._exc_info_to_string(err, test))

    def addSkip(self, test, reason):
        super().addSkip(test, reason)
        self._record(test, "skipped", reason)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--browser", default=os.environ.get("BROWSER", "chromium"))
    parser.add_argument("--headed", action="store_true")
    parser.add_argument("--base-url", default=os.environ.get("BASE_URL"))
    parser.add_argument("--pattern", default="test_*.py")
    parser.add_argument("--output", default=None)
    args = parser.parse_args()

    os.environ["BROWSER"] = args.browser
    os.environ["HEADLESS"] = "0" if args.headed else "1"

    server = None
    base_url = args.base_url
    if not base_url:
        if not DIST.exists():
            print(f"error: {DIST} is missing; run `trunk build --release` first", file=sys.stderr)
            return 2
        server, base_url = serve(DIST)
    os.environ["BASE_URL"] = base_url

    sys.path.insert(0, str(HERE))
    import base  # noqa: E402  (environment must be configured first)

    suite = unittest.defaultTestLoader.discover(str(HERE), pattern=args.pattern)
    runner = unittest.TextTestRunner(verbosity=2, resultclass=JsonResult)
    result: JsonResult = runner.run(suite)

    output = Path(args.output) if args.output else EVIDENCE / f"results-{args.browser}.json"
    output.parent.mkdir(parents=True, exist_ok=True)
    records = list(result.records.values())
    passed = sum(record["status"] == "passed" for record in records)
    failed = sum(record["status"] in {"failed", "error"} for record in records)
    report = {
        "browser": args.browser,
        "base_url": base_url,
        "headless": not args.headed,
        "started_at": time.strftime("%Y-%m-%dT%H:%M:%S"),
        "total": len(records),
        "passed": passed,
        "failed": failed,
        "skipped": sum(record["status"] == "skipped" for record in records),
        "pass_rate": round(passed / len(records) * 100, 2) if records else 0.0,
        "duration_s": round(sum(record["duration_s"] for record in records), 3),
        "tests": records,
    }
    output.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"\nreport: {output}")
    print(
        f"total={report['total']} passed={report['passed']} "
        f"failed={report['failed']} pass_rate={report['pass_rate']}%"
    )

    base.stop_browser()
    if server is not None:
        server.shutdown()
        server.server_close()
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main())
