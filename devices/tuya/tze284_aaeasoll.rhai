// SMARTERCURRY TZE284_aaeasoll — Illuminance sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TZE284_aaeasoll").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_aaeasoll" },
    ],
    model: "TZE284_aaeasoll",
    vendor: "SMARTERCURRY",
    description: "Illuminance sensor",

    exposes: [
        e::illuminance(),
        e::battery(),
        e::enum_("report_interval", access::STATE_SET, ["5m", "10m", "15m", "20m", "30m", "1h"]).with_description("Data reporting interval"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [2, "illuminance", "raw"],
            [4, "battery", "raw"],
            [101, "report_interval", #{ lookup: #{ "5m": 0, "10m": 1, "15m": 2, "20m": 3, "30m": 4, "1h": 5 } }],
        ]),
    ],
});
