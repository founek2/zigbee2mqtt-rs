// Soanalarm SNT858Z — Soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/soanalarm.ts, "SNT858Z").

device(#{
    zigbee_model: ["SNT858Z"],
    model: "SNT858Z",
    vendor: "Soanalarm",
    description: "Soil moisture sensor",

    exposes: [
        e::temperature(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "soil_moisture", "raw"],
            [5, "temperature", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
            [15, "battery", "raw"],
        ]),
    ],
});
