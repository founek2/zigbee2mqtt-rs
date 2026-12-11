"""python3 -m rhaiport <command> (run from the skill's scripts/ directory; README.md)."""

import argparse

from .commands import batch, blockers, classify, cmp, compare, emit, regen

COMMANDS = (emit, batch, compare, cmp, regen, blockers, classify)


def main(argv: list[str] | None = None) -> None:
    p = argparse.ArgumentParser(prog="python3 -m rhaiport", description=__doc__)
    sub = p.add_subparsers(required=True, metavar="command")
    for command in COMMANDS:
        command.add_parser(sub)
    a = p.parse_args(argv)
    a.run(a)


if __name__ == "__main__":
    main()
