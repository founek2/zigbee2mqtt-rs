// Nova Digital ZVL-PRO — Water walve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZVL-PRO").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fphxkxue" },
    ],
    model: "ZVL-PRO",
    vendor: "Nova Digital",
    description: "Water walve",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::battery(),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown time in seconds").with_value_min(0).with_value_max(86400),
        e::enum_("work_state", access::STATE, ["auto", "manual", "idle"]).with_description("Current state of operation"),
        e::numeric("water_once", access::STATE).with_unit("L").with_description("Consumption from the last watering"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [7, "battery", "raw"],
            [11, "countdown", "raw"],
            [12, "work_state", "raw"],
            [5, "water_once", "raw"],
            [4, "fault", "raw"],
        ]),
    ],
});
