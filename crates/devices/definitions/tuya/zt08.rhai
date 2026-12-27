// Tuya ZT08 — Weather station with clock, internal/external temperature and humidity
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZT08").

import "local";

/// The low 16 bits of `v` as a signed integer (JavaScript's `(v << 16) >> 16`).
fn int16(v) {
    let low = v & 0xffff;
    if low >= 0x8000 { low - 0x10000 } else { low }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hodyryli" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_hodyryli" },
    ],
    model: "ZT08",
    vendor: "Tuya",
    description: "Weather station with clock, internal/external temperature and humidity",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::numeric("external_temperature", access::STATE).with_unit("°C").with_description("External probe temperature"),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::enum_("time_format", access::STATE, ["12h", "24h"]).with_description("Clock time format on LCD"),
    ],

    from_zigbee: [local::fz_zt08_clock_sync()],

    extend: [
        tuya::datapoints([
            // a signed 16-bit value, the upper word may be garbage (e.g. 0xFFFF0000 for -0.0):
            // herdsman's `((v << 16) >> 16) / 10`
            [1, "temperature", #{ from: |v, meta| int16(v) / 10.0 }],
            [2, "humidity", "raw"],
            [3, "battery_state", "batteryState"],
            [17, "time_format", "onOff"],
            [38, "external_temperature", #{ from: |v, meta| int16(v) / 10.0 }],
        ]),
    ],

    configure: [
        tuya::configure_magic_packet(),
    ],
});
