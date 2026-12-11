"""The extends translated by a function of their own: `@extend(name)` registers it.

A handler takes the extend's arguments and returns its fragments; it raises NoMatch when the
arguments are not a form it knows (the blocker is then `extend <name>`), Unsupported with a more
precise reason otherwise."""

from collections.abc import Callable
from typing import Any

from ..script import Fragment

Handler = Callable[[list[Any]], list[Fragment]]
HANDLERS: dict[str, Handler] = {}


class NoMatch(Exception):
    """The arguments are not a form the handler translates."""


def extend(*names: str) -> Callable[[Handler], Handler]:
    def register(f: Handler) -> Handler:
        for name in names:
            if name in HANDLERS:
                raise AssertionError(f"extend {name} registered twice")
            HANDLERS[name] = f
        return f

    return register


def first_arg(args: list[Any]) -> dict[str, Any]:
    """The options object most extends take, `{}` when left out."""
    return args[0] if args else {}


def no_args(args: list[Any]) -> None:
    if args:
        raise NoMatch
