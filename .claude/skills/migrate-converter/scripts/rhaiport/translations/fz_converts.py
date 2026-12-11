"""`fzConvert` functions of `m.numeric` / `m.enumLookup` & co, which replace the extend's converter:
the `convert` closure of a script converter (`|msg, meta| ..`, `()` publishes nothing)."""

from . import HandTable

PAIRS = [
    # ZG-303Z-z (pvvx/ZigbeeTLc): air humidity on endpoint 1, soil moisture on endpoint 2
    (
        """(_model, msg) => {
        if (msg.endpoint.ID !== 1 || msg.data.measuredValue === undefined)
            return;
        return { humidity: msg.data.measuredValue / 100 };
    }""",
        """|msg, meta| {
                if msg.endpoint != 1 || !("measuredValue" in msg.data) {
                    return ();
                }
                #{ humidity: msg.data.measuredValue / 100.0 }
            }""",
    ),
    (
        """(_model, msg) => {
        if (msg.endpoint.ID !== 2 || msg.data.measuredValue === undefined)
            return;
        return { soil_moisture: msg.data.measuredValue / 100 };
    }""",
        """|msg, meta| {
                if msg.endpoint != 2 || !("measuredValue" in msg.data) {
                    return ();
                }
                #{ soil_moisture: msg.data.measuredValue / 100.0 }
            }""",
    ),
    # namron.ts 4512785: temperatures, an invalid reading (0x8000) publishes nothing
    (
        """(model, msg) => {
                    if (msg.data.currentTemperature !== undefined) {
                        const raw = msg.data.currentTemperature;
                        if (raw !== -32768 && raw !== 0x8000) {
                            return { device_temperature: utils.precisionRound(raw, 2) / 10 };
                        }
                    }
                }""",
        """|msg, meta| {
                if "currentTemperature" in msg.data {
                    let raw = msg.data.currentTemperature;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ device_temperature: precision_round(raw, 2) / 10.0 };
                    }
                }
                ()
            }""",
    ),
    (
        """(model, msg) => {
                    if (msg.data.measuredValue !== undefined) {
                        const raw = msg.data.measuredValue;
                        if (raw !== -32768 && raw !== 0x8000) {
                            return { ntc1_temperature: utils.precisionRound(raw, 2) / 100 };
                        }
                    }
                }""",
        """|msg, meta| {
                if "measuredValue" in msg.data {
                    let raw = msg.data.measuredValue;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ ntc1_temperature: precision_round(raw, 2) / 100.0 };
                    }
                }
                ()
            }""",
    ),
    (
        """(model, msg) => {
                    if (msg.data.ntc2Temperature !== undefined) {
                        const raw = msg.data.ntc2Temperature;
                        if (raw !== -32768 && raw !== 0x8000) {
                            return { ntc2_temperature: utils.precisionRound(raw, 2) / 100 };
                        }
                    }
                }""",
        """|msg, meta| {
                if "ntc2Temperature" in msg.data {
                    let raw = msg.data.ntc2Temperature;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ ntc2_temperature: precision_round(raw, 2) / 100.0 };
                    }
                }
                ()
            }""",
    ),
    # lib/ikea.ts ikeaMotionSensorTriggerMode: published for any report of the cluster
    (
        """fzConvert(model, msg, publish, options, meta) {
        return { lux_value: msg.data.onOnlyWhenDark ? "only_when_dark" : "always" };
    }""",
        """|msg, meta| #{ lux_value: if js_truthy(msg.data.onOnlyWhenDark) { "only_when_dark" } else { "always" } }""",
    ),
]


FZ_CONVERTS = HandTable(PAIRS)
