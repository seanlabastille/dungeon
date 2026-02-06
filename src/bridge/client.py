#!/usr/bin/env python3
"""dungeon-bridge: TCP client for dungeon bridge server.

Sends a command to the host-side bridge server and streams output back.

Usage: dungeon-bridge <command> [args...]

Environment:
    DUNGEON_BRIDGE_HOST  Host to connect to (default: host.containers.internal)
    DUNGEON_BRIDGE_PORT  Port to connect to (default: 7331)
    DUNGEON_HOST_CWD     Host working directory (set automatically)
"""

import json
import os
import socket
import sys


def main():
    if len(sys.argv) < 2:
        print("Usage: dungeon-bridge <command> [args...]", file=sys.stderr)
        sys.exit(1)

    host = os.environ.get("DUNGEON_BRIDGE_HOST", "host.containers.internal")
    port = int(os.environ.get("DUNGEON_BRIDGE_PORT", "7331"))
    host_cwd = os.environ.get("DUNGEON_HOST_CWD")

    cmd = sys.argv[1]
    args = sys.argv[2:]

    request = {"cmd": cmd, "args": args}
    if host_cwd:
        request["cwd"] = host_cwd

    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    try:
        sock.connect((host, port))
        payload = json.dumps(request) + "\n"
        sock.sendall(payload.encode("utf-8"))

        # Stream response until we see the exit code JSON frame
        buf = b""
        while True:
            chunk = sock.recv(4096)
            if not chunk:
                break
            buf += chunk

            # Check if buffer ends with the exit code frame
            # Protocol: \n{"exit_code": N}\n at the end
            while b"\n" in buf:
                line, _, rest = buf.partition(b"\n")
                stripped = line.strip()
                if stripped:
                    try:
                        data = json.loads(stripped)
                        if "exit_code" in data:
                            # Flush any remaining output before exit code line
                            sys.exit(data["exit_code"])
                        elif "error" in data:
                            print(f"bridge error: {data['error']}", file=sys.stderr)
                            sys.exit(1)
                        else:
                            sys.stdout.buffer.write(line + b"\n")
                            sys.stdout.buffer.flush()
                    except (json.JSONDecodeError, ValueError):
                        sys.stdout.buffer.write(line + b"\n")
                        sys.stdout.buffer.flush()
                buf = rest

        # Handle any remaining data in buffer
        if buf.strip():
            try:
                data = json.loads(buf.strip())
                if "exit_code" in data:
                    sys.exit(data["exit_code"])
                elif "error" in data:
                    print(f"bridge error: {data['error']}", file=sys.stderr)
                    sys.exit(1)
            except (json.JSONDecodeError, ValueError):
                sys.stdout.buffer.write(buf)
                sys.stdout.buffer.flush()

    except ConnectionRefusedError:
        print(f"bridge error: cannot connect to {host}:{port}", file=sys.stderr)
        print("Is 'dungeon bridge' running on the host?", file=sys.stderr)
        sys.exit(1)
    except Exception as e:
        print(f"bridge error: {e}", file=sys.stderr)
        sys.exit(1)
    finally:
        sock.close()


if __name__ == "__main__":
    main()
