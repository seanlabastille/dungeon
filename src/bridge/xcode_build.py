#!/usr/bin/env python3
"""xcode-build: Convenience wrapper for Xcode builds via dungeon bridge.

Usage: xcode-build [xcodebuild args...]

Translates container paths to host paths using DUNGEON_HOST_CWD,
then calls dungeon-bridge xcodebuild with the translated arguments.
"""

import os
import sys


def translate_path(arg, container_cwd, host_cwd):
    """Replace container working directory prefix with host equivalent."""
    if container_cwd and host_cwd and arg.startswith(container_cwd):
        return host_cwd + arg[len(container_cwd):]
    return arg


def main():
    host_cwd = os.environ.get("DUNGEON_HOST_CWD", "")
    container_cwd = os.getcwd()

    args = []
    for arg in sys.argv[1:]:
        args.append(translate_path(arg, container_cwd, host_cwd))

    os.execvp("dungeon-bridge", ["dungeon-bridge", "xcodebuild"] + args)


if __name__ == "__main__":
    main()
