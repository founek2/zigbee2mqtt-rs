// PushOk Hardware POK006 — Battery powered garden valve
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK006").

device(#{
    zigbee_model: ["POK006"],
    model: "POK006",
    vendor: "PushOk Hardware",
    description: "Battery powered garden valve",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: true, percentage_reporting: false }),
        enum_lookup(#{ name: "status", lookup: [["OFF", 0], ["ON", 1], ["MOVING", 2], ["STUCK", 3]], cluster: "genMultistateInput", attribute: "presentValue", description: "Actual valve status", access: "STATE_GET", reporting: false }),
        identify(#{ is_sleepy: true }),
        numeric(#{ name: "stall_time", cluster: "genMultistateValue", attribute: "presentValue", description: "Timeout for state transition", unit: "s", access: "ALL", value_min: 0, value_max: 60, value_step: 1, reporting: false }),
    ],
});
