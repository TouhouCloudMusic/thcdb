from __future__ import annotations

import argparse
import base64
import getpass
import sys
from collections.abc import Mapping


def add_admin_auth_arguments(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "--admin-user",
        default=None,
        help="Admin username (default: Admin)",
    )
    password = parser.add_mutually_exclusive_group()
    password.add_argument(
        "--admin-pass",
        default=None,
        help="Admin password (default: prompt in a terminal)",
    )
    password.add_argument(
        "--password-stdin",
        action="store_true",
        help="Read the admin password from a pipe or redirected file",
    )


def build_admin_auth_header(
    options: argparse.Namespace,
    env_from_file: Mapping[str, str],
) -> str:
    if not options.run_mode:
        return ""

    admin_user = options.admin_user or env_from_file.get("ADMIN_USERNAME") or "Admin"
    admin_pass = options.admin_pass
    if admin_pass is None:
        if options.password_stdin:
            if sys.stdin.isatty():
                raise RuntimeError(
                    "--password-stdin requires a pipe or redirected file"
                )
            admin_pass = sys.stdin.readline().rstrip("\r\n")
        elif sys.stdin.isatty():
            admin_pass = getpass.getpass("Admin password: ")
        else:
            raise RuntimeError("Provide the admin password with --password-stdin")

    if not admin_pass:
        raise RuntimeError("Admin password cannot be empty")

    credentials = base64.b64encode(f"{admin_user}:{admin_pass}".encode()).decode()
    return f"Basic {credentials}"
