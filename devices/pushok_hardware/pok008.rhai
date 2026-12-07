// PushOk Hardware POK008 — Battery powered thermostat relay
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK008").

device(#{
    zigbee_model: ["POK008"],
    model: "POK008",
    vendor: "PushOk Hardware",
    description: "Battery powered thermostat relay",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        temperature(#{ reporting: false }),
        numeric(#{ name: "tgt_temperature", cluster: "genAnalogOutput", attribute: "presentValue", description: "Target temperature", unit: "C", access: "ALL", value_min: -45, value_max: 125, value_step: 1, reporting: false }),
        numeric(#{ name: "hysteresis", cluster: "genAnalogValue", attribute: "presentValue", description: "Temperature hysteresis", unit: "C", access: "ALL", value_min: 0.1, value_max: 40, value_step: 0.1, reporting: false }),
        enum_lookup(#{ name: "set_op_mode", lookup: [["monitor", 0], ["heater", 1], ["cooler", 2], ["monitor_inverted", 3], ["heater_inverted", 4], ["cooler_inverted", 5]], cluster: "genMultistateOutput", attribute: "presentValue", description: "Operation mode", access: "ALL", reporting: false }),
    ],
});
