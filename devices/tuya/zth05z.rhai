// Tuya ZTH05Z — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZTH05Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vvmbj46n" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_vvmbj46n" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_w6n8jeuu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_cwyqwqbf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_qf5mzewi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_qf5mzewi" },
    ],
    model: "ZTH05Z",
    vendor: "Tuya",
    description: "Temperature and humidity sensor",
    white_label: [
        #{ vendor: "ONENUO", model: "TH05Z", description: "Temperature & humidity sensor with clock and humidity display", fingerprint: [#{ manufacturer_name: "_TZE200_vvmbj46n" }, #{ manufacturer_name: "_TZE284_qf5mzewi" }, #{ manufacturer_name: "_TZE2841000000_qf5mzewi" }] },
        #{ vendor: "Tuya", model: "TZE284_cwyqwqbf", description: "Temperature & humidity sensor with LCD clock", fingerprint: [#{ manufacturer_name: "_TZE284_cwyqwqbf" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::temperature(),
            e::humidity(),
            e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
            e::numeric("max_temperature_alarm", access::STATE_SET).with_unit("°C").with_description("Alarm temperature max").with_value_min(-20).with_value_max(60),
            e::numeric("min_temperature_alarm", access::STATE_SET).with_unit("°C").with_description("Alarm temperature min").with_value_min(-20).with_value_max(60),
            e::numeric("max_humidity_alarm", access::STATE_SET).with_unit("%").with_description("Alarm humidity max").with_value_min(0).with_value_max(100),
            e::numeric("min_humidity_alarm", access::STATE_SET).with_unit("%").with_description("Alarm humidity min").with_value_min(0).with_value_max(100),
            e::enum_("temperature_alarm", access::STATE, ["lower_alarm", "upper_alarm", "cancel"]).with_description("Temperature alarm"),
            e::enum_("humidity_alarm", access::STATE, ["lower_alarm", "upper_alarm", "cancel"]).with_description("Humidity alarm"),
            e::numeric("temperature_periodic_report", access::STATE_SET).with_unit("min").with_description("Temp periodic report").with_value_min(1).with_value_max(120),
        ];
        if device.manufacturer_name == "_TZE284_cwyqwqbf" {
            exposes += [
                e::numeric("humidity_periodic_report", access::STATE_SET).with_unit("min").with_description("Humidity periodic report").with_value_min(1).with_value_max(120),
                e::numeric("temperature_sensitivity", access::STATE_SET).with_unit("°C").with_description("Sensitivity of temperature").with_value_min(0.3).with_value_max(1).with_value_step(0.1),
                e::numeric("humidity_sensitivity", access::STATE_SET).with_unit("%").with_description("Sensitivity of humidity").with_value_min(3).with_value_max(10).with_value_step(1),
                e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
            ];
        } else if device.manufacturer_name in ["_TZE2841000000_qf5mzewi", "_TZE284_qf5mzewi"] {
            exposes += [
                e::numeric("temperature_sensitivity", access::STATE_SET).with_unit("°C").with_description("Sensitivity of temperature").with_value_min(0.6).with_value_max(2).with_value_step(0.1),
                e::numeric("humidity_sensitivity", access::STATE_SET).with_unit("%").with_description("Sensitivity of humidity").with_value_min(6).with_value_max(20).with_value_step(1),
                e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Calibration offset applied to the measured temperature. Takes effect on the device's next report/wake cycle, not instantly.").with_value_min(-2).with_value_max(2).with_value_step(0.1),
                e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Calibration offset applied to the measured humidity. Takes effect on the device's next report/wake cycle, not instantly.").with_value_min(-20).with_value_max(20).with_value_step(1),
                e::battery(),
            ];
        } else {
            exposes += [
                e::numeric("humidity_periodic_report", access::STATE_SET).with_unit("min").with_description("Humidity periodic report").with_value_min(1).with_value_max(120),
                e::numeric("temperature_sensitivity", access::STATE_SET).with_unit("°C").with_description("Sensitivity of temperature").with_value_min(0.3).with_value_max(1).with_value_step(0.1),
                e::numeric("humidity_sensitivity", access::STATE_SET).with_unit("%").with_description("Sensitivity of humidity").with_value_min(3).with_value_max(10).with_value_step(1),
                e::battery(),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(#{ query_on_device_announce: #{ manufacturer_name: ["_TZE2841000000_qf5mzewi"], not: true }, query_on_configure: true, time_start: "1970" }),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [3, "battery_state", "batteryState"],
            [4, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnitEnum"],
            [10, "max_temperature_alarm", "divideBy10"],
            [11, "min_temperature_alarm", "divideBy10"],
            [12, "max_humidity_alarm", "raw"],
            [13, "min_humidity_alarm", "raw"],
            [14, "temperature_alarm", #{ lookup: #{ "lower_alarm": tuya::enum_(0), "upper_alarm": tuya::enum_(1), "cancel": tuya::enum_(2) } }],
            [15, "humidity_alarm", #{ lookup: #{ "lower_alarm": tuya::enum_(0), "upper_alarm": tuya::enum_(1), "cancel": tuya::enum_(2) } }],
            [17, "temperature_periodic_report", "raw"],
            [18, "humidity_periodic_report", "raw"],
            [19, "temperature_sensitivity", "divideBy10"],
            [20, "humidity_sensitivity", "raw"],
            [23, "temperature_calibration", "divideBy10"],
            [24, "humidity_calibration", "raw"],
        ]),
    ],
});
