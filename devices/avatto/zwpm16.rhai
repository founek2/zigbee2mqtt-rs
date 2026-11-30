// AVATTO ZWPM16 — Zigbee smart energy meter
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZWPM16").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_goecjd1t" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_goecjd1t" },
    ],
    model: "ZWPM16",
    vendor: "AVATTO",
    description: "Zigbee smart energy meter",

    exposes: [
        e::power(),
        e::voltage(),
        e::current(),
        e::energy(),
        e::numeric("daily_energy", access::STATE).with_unit("kWh").with_description("Daily energy"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [18, "current", "divideBy1000"],
            [19, "power", "divideBy10"],
            [20, "voltage", "divideBy10"],
            [104, "energy", "divideBy1000"],
            [105, "daily_energy", "divideBy1000"],
        ]),
    ],
});
