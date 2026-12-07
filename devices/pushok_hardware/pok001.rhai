// PushOk Hardware POK001 — Battery powered retrofit valve
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK001").

device(#{
    zigbee_model: ["POK001"],
    model: "POK001",
    vendor: "PushOk Hardware",
    description: "Battery powered retrofit valve",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: true, percentage_reporting: false }),
        enum_lookup(#{ name: "status", lookup: [["OFF", 0], ["ON", 1], ["MOVING", 2], ["STUCK", 3], ["OFFLINE_CLOSE", 4], ["OFFLINE_OPEN", 5], ["BLOCKED", 6]], cluster: "genMultistateInput", attribute: "presentValue", description: "Actual valve status", access: "STATE_GET", reporting: false }),
        identify(#{ is_sleepy: true }),
        enum_lookup(#{ name: "kamikaze", lookup: [["OFF", 0], ["ON", 1]], cluster: "genBinaryValue", attribute: "presentValue", description: "Allow operation on low battery (can destroy battery)", access: "ALL", reporting: false }),
        numeric(#{ name: "stall_time", cluster: "genMultistateValue", attribute: "presentValue", description: "Timeout for state transition", unit: "s", access: "ALL", value_min: 0, value_max: 60, value_step: 1, reporting: false }),
        enum_lookup(#{ name: "battery_type", lookup: [["LIION", 0], ["ALKALINE", 1], ["NIMH", 2]], cluster: "genMultistateOutput", attribute: "presentValue", description: "Battery type", access: "ALL", reporting: false }),
        numeric(#{ name: "end_lag", cluster: "genAnalogValue", attribute: "presentValue", description: "Endstop lag angle (wrong value can cause damage)", unit: "°", access: "ALL", value_min: 0, value_max: 15, value_step: 1, reporting: false }),
        enum_lookup(#{ name: "offline_action", lookup: [["NONE", 1], ["CLOSE_RESTORE", 2], ["OPEN_RESTORE", 3], ["CLOSE", 4], ["OPEN", 5]], cluster: "genAnalogOutput", attribute: "presentValue", description: "What the valve does when the coordinator stops answering. The RESTORE variants return to the previous position once it answers again", access: "ALL", reporting: false }),
        binary(#{ name: "inverted", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genBinaryOutput", attribute: "presentValue", description: "Swap the two valve positions, for actuators fitted the other way round. Changing this does not move the valve, it only changes which position is reported as on and which command drives where", access: "ALL", reporting: false }),
    ],
});
