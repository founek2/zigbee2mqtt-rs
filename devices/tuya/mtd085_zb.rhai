// LeapMMW MTD085-ZB — Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MTD085-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0225", manufacturer_name: "_TZ321C_fkzihax8" },
        #{ model_id: "TS0225", manufacturer_name: "_TZ321C_4slreunp" },
    ],
    model: "MTD085-ZB",
    vendor: "LeapMMW",
    description: "Human presence sensor",

    exposes: [
        e::occupancy(),
        e::illuminance(),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target"),
        e::numeric("radar_sensitivity", access::STATE_SET).with_unit("%").with_description("Detection threshold for the strength of object energy").with_value_min(10).with_value_max(100).with_value_step(10),
        e::numeric("detection_range", access::STATE_SET).with_unit("m").with_description("Maximum distance detected by the sensor").with_value_min(0).with_value_max(8).with_value_step(0.1),
        e::numeric("shield_range", access::STATE_SET).with_unit("m").with_description("Nearest distance detected by the sensor").with_value_min(0).with_value_max(8).with_value_step(0.1),
        e::numeric("entry_sensitivity", access::STATE_SET).with_unit("%").with_description("Sensitivity threshold triggered for the first time when the target enters the detection range").with_value_min(10).with_value_max(100).with_value_step(10),
        e::numeric("entry_distance", access::STATE_SET).with_unit("m").with_description("Detection distance when unoccupied").with_value_min(0).with_value_max(8).with_value_step(0.1),
        e::numeric("entry_filter_time", access::STATE_SET).with_unit("s").with_description("Sensitivity threshold triggered for the first time when the target enters the detection range ").with_value_min(0).with_value_max(0.5).with_value_step(0.05),
        e::numeric("departure_delay", access::STATE_SET).with_unit("s").with_description("Confirmation time after the target disappears").with_value_min(5).with_value_max(7200).with_value_step(1),
        e::numeric("block_time", access::STATE_SET).with_unit("s").with_description("Time for the target to be detected again after switching from manned(occupy) to unmanned(unoccupy) mode").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::enum_("status_indication", access::STATE_SET, ["OFF", "ON"]).with_description("Indicator light will turn on when human presence is detected"),
        e::enum_("sensor", access::STATE_SET, ["on", "occupied", "unoccupied"]).with_description("The radar sensor can be set in three states: on, occupied and unoccupied. For example, if set to occupied, it will continue to maintain presence regardless of whether someone is present or not. If set to unoccupied, the unoccupied state will be maintained permanently."),
        e::enum_("scene_preset", access::STATE_SET, ["Custom", "Toilet", "Kitchen", "Hallway", "Bedroom", "Livingroom", "Meetingroom", "Factory default"]).with_description("Presets"),
        e::enum_("distance_report_mode", access::STATE_SET, ["Normal", "Occupancy detection"]).with_description("Indicator light will turn on when human presence is detected"),
        e::enum_("debug_mode", access::STATE_SET, ["OFF", "ON"]).with_description("In debug mode, radar will report more information, can be used to identify interference"),
        e::numeric("debug_distance", access::STATE).with_unit("m").with_description("Real time distance to target"),
        e::numeric("debug_countdown", access::STATE).with_unit("s").with_description("Time before the target disappears"),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::ias_occupancy_alarm_1_report()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "entry_sensitivity", "raw"],
            [102, "entry_distance", "divideBy100"],
            [103, "departure_delay", "raw"],
            [104, "entry_filter_time", "divideBy100"],
            [105, "block_time", "divideBy10"],
            [107, "illuminance", "divideBy10"],
            [108, "debug_mode", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [109, "debug_distance", "divideBy100"],
            [110, "debug_countdown", "raw"],
            [111, "scene_preset", #{ lookup: #{ "Custom": tuya::enum_(0), "Toilet": tuya::enum_(1), "Kitchen": tuya::enum_(2), "Hallway": tuya::enum_(3), "Bedroom": tuya::enum_(4), "Livingroom": tuya::enum_(5), "Meetingroom": tuya::enum_(6), "Default": tuya::enum_(7) } }],
            [112, "sensor", #{ lookup: #{ "on": tuya::enum_(0), "occupied": tuya::enum_(1), "unoccupied": tuya::enum_(2) } }],
            [113, "cline", "raw"],
            [114, "status_indication", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [115, "radar_sensitivity", "raw"],
            [116, "shield_range", "divideBy100"],
            [117, "detection_range", "divideBy100"],
            [118, "equipment_status", "raw"],
            [119, "target_distance", "divideBy100"],
            [120, "distance_report_mode", #{ lookup: #{ "Normal": tuya::enum_(0), "Occupancy detection": tuya::enum_(1) } }],
        ], #{ send_command: "sendData" }),
    ],
});
