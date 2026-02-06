#!/usr/bin/env python3
"""android-build: Convenience wrapper for Android/Gradle builds via dungeon bridge.

Usage: android-build [gradle args...]

Auto-detects ./gradlew if present on the host, otherwise falls back to gradle.
Calls dungeon-bridge with the appropriate command and arguments.
"""

import os
import sys


def main():
    host_cwd = os.environ.get("DUNGEON_HOST_CWD", "")

    # Check if gradlew exists in the host working directory
    cmd = "gradle"
    if host_cwd:
        gradlew_path = os.path.join(host_cwd, "gradlew")
        if os.path.isfile(gradlew_path):
            cmd = "./gradlew"

    args = sys.argv[1:]

    os.execvp("dungeon-bridge", ["dungeon-bridge", cmd] + args)


if __name__ == "__main__":
    main()
