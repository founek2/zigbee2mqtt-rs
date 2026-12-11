// Moes ZC-LP01 — Smart sliding window pusher
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZC-LP01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZ3210_5rta89nj" },
    ],
    model: "ZC-LP01",
    vendor: "Moes",
    description: "Smart sliding window pusher",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position(),
        e::binary("charging", access::STATE, true, false).with_description("Whether the device is being charged via USB-C"),
        e::binary("automatic_mode", access::STATE_SET, "ON", "OFF").with_description("When set to `ON`, the device will start pushing in the same direction the window was pushed"),
        e::binary("slow_mode", access::STATE_SET, "ON", "OFF").with_description("Operate the motor slower and quieter than normal").with_category("config"),
        e::enum_("button_position", access::STATE_SET, ["UP", "DOWN"]).with_description("Swaps the behavior of the device's physical buttons"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [102, "state", #{ lookup: #{ "OPEN": 0, "STOP": 2, "CLOSE": 1 }, when: [#{ option: "invert_cover", lookup: #{ "OPEN": 1, "STOP": 2, "CLOSE": 0 } }] }],
            [104, "position", "coverPosition"],
            [105, "charging", "trueFalse1"],
            [106, "automatic_mode", #{ lookup: #{ "ON": 1, "OFF": 0 } }],
            [110, "slow_mode", "onOffEnumOn1"],
            [112, "button_position", #{ lookup: #{ "UP": 1, "DOWN": 0 } }],
        ], #{ send_command: "sendData" }),
        tuya::dp_numeric(#{ name: "battery", type: 2, read_only: true, expose: e::battery(), dp: 4, send_command: "sendData" }),
    ],
});
