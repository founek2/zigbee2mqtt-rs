// Tuya ZT08 — Weather station with clock, internal/external temperature and humidity
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZT08").

import "local";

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
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [3, "battery_state", "batteryState"],
            [17, "time_format", "onOff"],
            [38, "external_temperature", "divideBy10"],
        ]),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
