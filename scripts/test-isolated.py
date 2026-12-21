#!/usr/bin/env python3
"""Run every test of a Rust test binary, each in its own process, several at a time.

A Cargo runner: Cargo calls it with the binary, in the test's directory and environment.

    cargo test --config "target.'cfg(all())'.runner=['python3', '$PWD/scripts/test-isolated.py']" \\
        -p server --test integration

For test binaries whose tests change process-wide state (environment variables, data directories)
and so hold a lock that makes plain `cargo test` run them one by one. The list comes from the
binary itself, ignored tests included, so no test can be left out by a filter.
"""

import concurrent.futures
import os
import subprocess
import sys


def main():
    if len(sys.argv) != 2:
        sys.exit("error: expected the test binary alone; this runner takes no filters")
    binary = sys.argv[1]
    listing = subprocess.run(
        [binary, "--list", "--format=terse"], capture_output=True, text=True, check=True
    )
    tests = [
        line.removesuffix(": test")
        for line in listing.stdout.splitlines()
        if line.endswith(": test")
    ]
    if not tests:
        sys.exit(f"error: {binary} lists no tests")

    def run(test):
        return subprocess.run(
            [binary, "--exact", test, "--include-ignored"],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            errors="replace",
            check=False,
        )

    failed = []
    print(f"running {len(tests)} tests, one process each", flush=True)
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        pending = {pool.submit(run, test): test for test in tests}
        for done in concurrent.futures.as_completed(pending):
            test, result = pending[done], done.result()
            # An exact name that matches nothing also exits zero, so require the one pass.
            if result.returncode == 0 and "test result: ok. 1 passed" in result.stdout:
                print(f"test {test} ... ok", flush=True)
            else:
                failed.append(test)
                print(f"test {test} ... FAILED\n{result.stdout}", flush=True)

    verdict = "FAILED" if failed else "ok"
    print(f"\ntest result: {verdict}. {len(tests) - len(failed)} passed; {len(failed)} failed; 0 ignored")
    for test in failed:
        print(f"    {test}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
