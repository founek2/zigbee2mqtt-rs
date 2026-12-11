"""`parse` functions of `m.actionEnumLookup` (`(msg, attr) => ..`): a closure `|msg, attr| ..`
returning the value looked up."""

from . import HandTable

PAIRS = [
    # tuya.ts F00XN00-04-1: the scene in the second byte of `tuyaAction`'s data
    ("(msg, attr) => msg.data[attr][1]", "|msg, attr| msg.data[attr][1]"),
]


PARSES = HandTable(PAIRS)
