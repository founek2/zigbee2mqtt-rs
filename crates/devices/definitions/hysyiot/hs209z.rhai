// HYSYIOT HS209Z — PIR and millimeter-wave radar human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HS209Z").

device(#{
    zigbee_model: ["HS209Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZD200_bgjlfsuy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bgjlfsuy" },
        #{ model_id: "TS0202", manufacturer_name: "_TZD200_bgjlfsuy" },
        #{ model_id: "TS0202", manufacturer_name: "_TZE200_bgjlfsuy" },
    ],
    model: "HS209Z",
    vendor: "HYSYIOT",
    description: "PIR and millimeter-wave radar human presence sensor",

    extend: [
        tuya::base(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(),
        tuya::dp_enum_lookup(#{ name: "battery_state", type: 4, lookup: #{ "low": 0, "medium": 1, "high": 2 }, read_only: true, expose: tuya::exposes::battery_state(), dp: 3 }),
        tuya::dp_numeric(#{ name: "pir_delay", dp: 12, type: 2, value_min: 30, value_max: 28800, value_step: 30, unit: "s", description: "PIR occupancy keep time" }),
        tuya::dp_numeric(#{ name: "detection_distance", dp: 103, type: 2, value_min: 1, value_max: 500, unit: "cm", description: "Radar detection distance" }),
        tuya::dp_numeric(#{ name: "static_sensitivity", dp: 104, type: 2, value_min: 1, value_max: 10, description: "Radar static detection sensitivity" }),
        tuya::dp_numeric(#{ name: "detection_sensitivity", dp: 123, type: 2, value_min: 1, value_max: 10, description: "Radar motion detection sensitivity" }),
        tuya::dp_binary(#{ name: "indicator", dp: 107, type: 1, value_on: ["ON", true], value_off: ["OFF", false], description: "LED indicator" }),
    ],
});
