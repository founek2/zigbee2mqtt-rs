// Zorro Alert ZR360CDB — Multifunctional CO2 detector
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZR360CDB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_pl31aqf5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xpvamyfz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xpvamyfz" },
    ],
    model: "ZR360CDB",
    vendor: "Zorro Alert",
    description: "Multifunctional CO2 detector",
    white_label: [
        #{ vendor: "Nous", model: "E10", description: "Multifunctional CO2 detector", fingerprint: [#{ manufacturer_name: "_TZE200_xpvamyfz" }, #{ manufacturer_name: "_TZE284_xpvamyfz" }] },
    ],

    exposes: [
        e::humidity(),
        e::temperature(),
        e::co2(),
        e::enum_("alarm_ringtone", access::STATE_SET, ["melody_1", "melody_2", "OFF"]).with_description("Ringtone of the alarm"),
        e::numeric("backlight_mode", access::STATE_SET).with_description("Backlight").with_value_min(1).with_value_max(3).with_value_step(1),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::enum_("air_quality", access::STATE_GET, ["excellent", "moderate", "poor"]),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "air_quality", #{ lookup: #{ "excellent": tuya::enum_(0), "moderate": tuya::enum_(1), "poor": tuya::enum_(2) } }],
            [2, "co2", "raw"],
            [5, "alarm_ringtone", #{ lookup: #{ "melody_1": tuya::enum_(0), "melody_2": tuya::enum_(1), "OFF": tuya::enum_(2) } }],
            [14, "battery_state", "batteryState"],
            [17, "backlight_mode", "raw"],
            [18, "temperature", "raw"],
            [19, "humidity", "raw"],
        ]),
    ],
});
