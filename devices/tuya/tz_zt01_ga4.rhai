// Tuya TZ-ZT01_GA4 — Temperature & humidity Sensor with external probe
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TZ-ZT01_GA4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_8se38w3c" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_8se38w3c" },
    ],
    model: "TZ-ZT01_GA4",
    vendor: "Tuya",
    description: "Temperature & humidity Sensor with external probe",

    exposes: [
        e::temperature(),
        e::numeric("temperature_probe", access::STATE).with_unit("°C").with_description("Probe temperature"),
        e::humidity(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [3, "battery_state", "batteryState"],
            [38, "temperature_probe", "divideBy10"],
        ]),
    ],
});
