// Tuya TS0601_cover_15 — Curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_15").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bjzrowv2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bjzrowv2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_bjzrowv2" },
    ],
    model: "TS0601_cover_15",
    vendor: "Tuya",
    description: "Curtain motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
        e::numeric("total_time", access::STATE).with_unit("ms").with_description("Total running time in milliseconds"),
        e::text("fault", access::STATE).with_description("Fault details"),
        e::binary("auto_power", access::STATE_SET, true, false),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [5, "motor_direction", "tubularMotorDirection"],
            [6, "auto_power", "raw"],
            [7, "motor_state", "motorState"],
            [10, "total_time", "raw"],
            [12, "fault", "raw"],
        ]),
    ],
});
