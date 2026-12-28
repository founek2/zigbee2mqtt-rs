// Haozee HZ-SL10 — Soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HZ-SL10").

device(#{
    zigbee_model: ["ZG-303B", "ZG-303L"],
    model: "HZ-SL10",
    vendor: "Haozee",
    description: "Soil moisture sensor",

    exposes: |device, options| {
        let exposes = [
            e::binary("dry", access::STATE, true, false).with_description("Water shortage warning"),
            e::temperature(),
            e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        ];
        if device.model_id == "ZG-303L" {
            exposes += [
                e::illuminance(),
                tuya::exposes::temperature_unit(),
                tuya::exposes::temperature_calibration(),
                tuya::exposes::soil_calibration(),
                tuya::exposes::temperature_sampling(),
                tuya::exposes::soil_sampling(),
                e::numeric("illuminance_sampling", access::STATE_SET).with_unit("s").with_description("Brightness acquisition interval (refresh and update only while active)").with_value_min(5).with_value_max(3600).with_value_step(1),
            ];
        } else {
            exposes += [
                tuya::exposes::temperature_unit(),
                tuya::exposes::temperature_calibration(),
                tuya::exposes::soil_calibration(),
                tuya::exposes::temperature_sampling(),
                tuya::exposes::soil_sampling(),
            ];
        }
        exposes += [
            tuya::exposes::soil_warning(),
            e::battery(),
        ];
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [106, "dry", "raw"],
            [5, "temperature", "divideBy10"],
            [3, "soil_moisture", "raw"],
            [15, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
            [104, "temperature_calibration", "divideBy10"],
            [102, "soil_calibration", "raw"],
            [111, "temperature_sampling", "raw"],
            [112, "soil_sampling", "raw"],
            [110, "soil_warning", "raw"],
            [105, "illuminance", "raw"],
            [107, "illuminance_sampling", "raw"],
        ]),
    ],
});
