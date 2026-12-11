"""`validate` functions of `m.text`, which throw when a value can't be written: a closure
`|value, meta| ..` (Rhai's `len()` counts characters, JavaScript's `length` UTF-16 units)."""

from . import HandTable

PAIRS = [
    # elko.ts 4523430 display_text
    (
        """(value) => {
                    (0, utils_1.assertString)(value);
                    if (value.length > 14)
                        throw new Error("Length of text is greater than 14");
                }""",
        """|value, meta| {
                assert_string(value);
                if value.len() > 14 {
                    throw "Length of text is greater than 14";
                }
            }""",
    ),
]


VALIDATES = HandTable(PAIRS)
