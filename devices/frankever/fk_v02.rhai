// FrankEver FK_V02 — Zigbee smart water valve
// Port of the zigbee-herdsman-converters definition (src/devices/frankever.ts, "FK_V02").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wt9agwf3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_5uodvhgc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1n2zev06" },
    ],
    model: "FK_V02",
    vendor: "FrankEver",
    description: "Zigbee smart water valve",
    endpoints: #{ state: 1, power_off_state: 1, set_valve_position: 1, countdown: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("power_off_state", access::STATE_SET, ["off", "on", "maintain"]).with_description("Power-off status behavior"),
        e::numeric("set_valve_position", access::STATE_SET).with_unit("%").with_value_min(0).with_value_max(100).with_value_step(10),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown timer in seconds").with_value_min(0).with_value_max(43200),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [9, "countdown", "countdown"],
            [27, "power_off_state", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "maintain": tuya::enum_(2) } }],
            [101, "set_valve_position", "raw"],
        ]),
    ],
});
