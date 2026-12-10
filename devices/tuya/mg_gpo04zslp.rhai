// Tuya MG-GPO04ZSLP — 2 x socket + 1 x light with master switch and metering
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MG-GPO04ZSLP").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_oyti2ums" },
    ],
    model: "MG-GPO04ZSLP",
    vendor: "Tuya",
    description: "2 x socket + 1 x light with master switch and metering",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_description("Master switch controlling all relays").with_endpoint("master"),
        e::switch_().set_access("state", access::STATE_SET).with_description("Light relay").with_endpoint("light"),
        e::switch_().set_access("state", access::STATE_SET).with_description("Left socket").with_endpoint("left"),
        e::switch_().set_access("state", access::STATE_SET).with_description("Right socket").with_endpoint("right"),
        e::voltage().with_description("Line voltage reported by the outlet"),
        e::current().with_description("Line current reported by the outlet"),
        e::numeric("energy_wh", access::STATE).with_unit("Wh").with_description("Accumulated energy (raw Wh counter)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_right", "onOff"],
            [2, "state_light", "onOff"],
            [3, "state_left", "onOff"],
            [13, "state_master", "onOff"],
            [21, "current", "divideBy1000"],
            [22, "energy_wh", "raw"],
            [23, "voltage", "divideBy10"],
        ]),
        device_endpoints(#{ endpoints: [["master", 1], ["light", 1], ["left", 1], ["right", 1]] }),
    ],
});
