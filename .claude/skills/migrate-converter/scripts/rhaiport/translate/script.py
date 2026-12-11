"""What the translators produce besides Rhai expressions, and the script they make up."""

from dataclasses import dataclass

from ..paths import script_name


@dataclass(frozen=True)
class Poll:
    """An entry of the definition's `poll:` (m.poll without an option, m.writeTimeDaily)."""

    rhai: str


@dataclass(frozen=True)
class DeviceType:
    """The definition key `device_type` (m.forceDeviceType)."""

    name: str


# an extend's translation: Rhai for the definition's `extend:` list, or a definition key
Fragment = str | Poll | DeviceType


@dataclass(frozen=True)
class Script:
    """The Rhai script of a definition."""

    model: str
    vendor: str
    text: str

    @property
    def name(self) -> str:
        return script_name(self.model)
