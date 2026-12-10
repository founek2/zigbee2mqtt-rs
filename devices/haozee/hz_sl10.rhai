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
                e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
                e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
                e::numeric("soil_calibration", access::STATE_SET).with_label("Soil moisture calibration").with_unit("%").with_description("Offset for measured soil moisture").with_value_min(-30).with_value_max(30).with_value_step(1),
                e::numeric("temperature_sampling", access::STATE_SET).with_unit("s").with_description("Air temperature and humidity sampling").with_value_min(5).with_value_max(3600).with_value_step(1),
                e::numeric("soil_sampling", access::STATE_SET).with_label("Soil sampling interval").with_unit("s").with_description("Time interval between soil samplings").with_value_min(5).with_value_max(3600).with_value_step(1),
                e::numeric("illuminance_sampling", access::STATE_SET).with_unit("s").with_description("Brightness acquisition interval (refresh and update only while active)").with_value_min(5).with_value_max(3600).with_value_step(1),
            ];
        } else {
            exposes += [
                e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
                e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
                e::numeric("soil_calibration", access::STATE_SET).with_label("Soil moisture calibration").with_unit("%").with_description("Offset for measured soil moisture").with_value_min(-30).with_value_max(30).with_value_step(1),
                e::numeric("temperature_sampling", access::STATE_SET).with_unit("s").with_description("Air temperature and humidity sampling").with_value_min(5).with_value_max(3600).with_value_step(1),
                e::numeric("soil_sampling", access::STATE_SET).with_label("Soil sampling interval").with_unit("s").with_description("Time interval between soil samplings").with_value_min(5).with_value_max(3600).with_value_step(1),
            ];
        }
        exposes += [
            e::numeric("soil_warning", access::STATE_SET).with_unit("%").with_description("Soil water shortage humidity value").with_value_min(0).with_value_max(100).with_value_step(1),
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
