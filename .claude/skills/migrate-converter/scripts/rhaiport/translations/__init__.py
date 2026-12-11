"""Hand translations of herdsman JavaScript, recognised by its source: data only.

Each module holds one kind (converter sides, `fzConvert` functions, scales, validators, endpoint
functions, local converters, onEvent handlers). Add a translation when a batch reports the kind as
the blocker, take it from the source in the dump, test it against herdsman's JavaScript, then rerun
the batch.
"""

from ..js import normalize


class HandTable:
    """JavaScript -> Rhai, the JavaScript compared by `js.normalize` (comments dropped, whitespace
    collapsed)."""

    def __init__(self, pairs: list[tuple[str, str]]):
        self._rhai = {normalize(js): rhai for js, rhai in pairs}

    def get(self, src: str) -> str | None:
        """The Rhai translation of `src`, or None."""
        return self._rhai.get(normalize(src))
