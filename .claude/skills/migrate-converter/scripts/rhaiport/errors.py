"""The one error of the translators."""


class Unsupported(Exception):
    """The definition uses something the translators don't know: it is left for a hand port.

    The message is the reason, as `blockers` and `classify` group it."""
