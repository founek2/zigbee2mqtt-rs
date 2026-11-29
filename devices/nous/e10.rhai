// Nous E10 — Multifunctional CO2 detector
// Port of the zigbee-herdsman-converters definition "ZR360CDB" (Zorro Alert, src/devices/tuya.ts); E10 is
// its whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "E10", ..., ["_TZE200_xpvamyfz", "_TZE284_xpvamyfz"])`.

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xpvamyfz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xpvamyfz" },
    ],
    model: "E10",
    vendor: "Nous",
    description: "Multifunctional CO2 detector",
    extend: [
        tuya::base(),
        tuya::datapoints([
        [1, "air_quality", #{ lookup: #{ excellent: tuya::enum_(0), moderate: tuya::enum_(1), poor: tuya::enum_(2) } }],
        [2, "co2", "raw"],
        [5, "alarm_ringtone", #{ lookup: #{ melody_1: tuya::enum_(0), melody_2: tuya::enum_(1), OFF: tuya::enum_(2) } }],
        [14, "battery_state", "batteryState"],
        [17, "backlight_mode", "raw"],
        [18, "temperature", "raw"],
        [19, "humidity", "raw"],
        ]),
    ],
    exposes: [
        e::numeric("humidity", access::STATE).with_unit("%").with_description("Measured relative humidity"),
        e::numeric("temperature", access::STATE).with_unit("°C").with_description("Measured temperature value"),
        e::numeric("co2", access::STATE).with_label("CO2").with_unit("ppm").with_description("The measured CO2 (carbon dioxide) value"),
        e::enum_("alarm_ringtone", access::STATE_SET, ["melody_1", "melody_2", "OFF"]).with_description("Ringtone of the alarm"),
        e::numeric("backlight_mode", access::STATE_SET).with_value_min(1).with_value_max(3).with_value_step(1).with_description("Backlight"),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::enum_("air_quality", access::STATE_GET, ["excellent", "moderate", "poor"]),
    ],
});
