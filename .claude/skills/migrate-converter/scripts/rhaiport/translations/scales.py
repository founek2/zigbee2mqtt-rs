"""`scale` functions of read-only numerics (`scale(value, "from")`): a closure `|v, meta| ..`."""

from . import HandTable

PAIRS = [
    # develco.voc(): ppb to µg/m³ (`ppbToUgM3 = 4.5`)
    (
        """(value, type) => {
        if (type === "from") {
            return value * ppbToUgM3;
        }
        return value;
    }""",
        "|v, meta| v * 4.5",
    ),
    # Candeo C-ZB-SEMO luxScale
    (
        """(value, type) => {
        let result = value;
        if (type === "from") {
            result = 10 ** ((result - 1) / 10000);
            if (result > 0 && result <= 2200) {
                result = -7.969192 + 0.0151988 * result;
            }
            else if (result > 2200 && result <= 2500) {
                result = -1069.189434 + 0.4950663 * result;
            }
            else if (result > 2500) {
                result = 78029.21628 - 61.73575 * result + 0.01223567 * result ** 2;
            }
            result = Math.max(result, 1);
        }
        return result;
    }""",
        """|v, meta| {
            let result = 10.0 ** ((v - 1) / 10000.0);
            if result > 0.0 && result <= 2200.0 {
                result = -7.969192 + 0.0151988 * result;
            } else if result > 2200.0 && result <= 2500.0 {
                result = -1069.189434 + 0.4950663 * result;
            } else if result > 2500.0 {
                result = 78029.21628 - 61.73575 * result + 0.01223567 * result ** 2;
            }
            max(result, 1.0)
        }""",
    ),
]


SCALES = HandTable(PAIRS)
