// Tuya SGS02Z — Soil sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SGS02Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nt4pquef" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_nt4pquef" },
    ],
    model: "SGS02Z",
    vendor: "Tuya",
    description: "Soil sensor",

    exposes: [
        e::temperature(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::enum_("illuminance_level", access::STATE, ["low-", "low", "nor", "high", "high+"]).with_description("Illuminance level"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, "illuminance_level", #{ lookup: #{ "low-": 0, "low": 1, "nor": 2, "high": 3, "high+": 4 } }],
            [3, "soil_moisture", "raw"],
            [5, "temperature", "divideBy10"],
            [9, "temperature_unit", "temperatureUnitEnum"],
            [15, "battery", "raw"],
        ]),
    ],
});
