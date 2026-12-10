// Excellux ZG-301A — PIR Motion Sensor Light with Night Light Function
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-301A").

device(#{
    fingerprint: [
        #{ model_id: "Excellux", manufacturer_name: "C6B7KM9" },
    ],
    model: "ZG-301A",
    vendor: "Excellux",
    description: "PIR Motion Sensor Light with Night Light Function",

    exposes: [
        e::switch_("Light trigger switch").set_access("state", access::STATE_SET).with_description("Button/switch style control from HA: ON triggers light-on behavior, OFF sends light-off command."),
        e::enum_("presence_state", access::STATE, ["NONE", "PRESENCE"]).with_description("NONE: no presence, PRESENCE: presence"),
        e::numeric("battery_value", access::STATE).with_description("Battery value in %"),
        e::illuminance(),
        e::numeric("bright_value", access::STATE_SET).with_description("When the light brightness is activated after the lights are turned on").with_value_min(5).with_value_max(100).with_value_step(1),
        e::numeric("presence_time", access::STATE_SET).with_unit("s").with_description("How long to wait before turning on the lights after detecting a person and meeting the light conditions").with_value_min(0).with_value_max(60).with_value_step(1),
        e::numeric("presence_delay", access::STATE_SET).with_unit("s").with_description("How long after no one is detected will the lights turn off").with_value_min(5).with_value_max(1800).with_value_step(1),
        e::numeric("illuminance_trig", access::STATE_SET).with_unit("lx").with_description("Detection is only allowed when the illuminance is less than the current value.").with_value_min(0).with_value_max(10000).with_value_step(1),
        e::numeric("detection_cycle", access::STATE_SET).with_unit("s").with_description("How often is the battery level and illuminance detected").with_value_min(10).with_value_max(1200).with_value_step(5),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence_state", #{ lookup: #{ "NONE": tuya::enum_(0), "PRESENCE": tuya::enum_(1) } }],
            [13, "state", "onOff"],
            [14, "battery_value", "raw"],
            [20, "illuminance", "raw"],
            [100, "bright_value", "raw"],
            [101, "illuminance_trig", "raw"],
            [102, "presence_time", "raw"],
            [103, "presence_delay", "raw"],
            [104, "detection_cycle", "raw"],
        ]),
    ],
});
