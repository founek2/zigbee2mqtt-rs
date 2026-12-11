// PushOk Hardware POK009 — Voltage monitor
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK009").

import "local";

device(#{
    zigbee_model: ["POK009"],
    model: "POK009",
    vendor: "PushOk Hardware",
    description: "Voltage monitor",
    ota: true,

    extend: [
        numeric(#{ name: "ext_voltage", cluster: "genAnalogInput", attribute: "presentValue", description: "Mains voltage", unit: "V", precision: 1, access: "STATE_GET", reporting: false }),
        binary(#{ name: "comp_state", value_on: ["NORMAL", 1], value_off: ["LOW", 0], cluster: "genBinaryInput", attribute: "presentValue", description: "Voltage status", access: "STATE_GET", reporting: false }),
        numeric(#{ name: "tgt_voltage", cluster: "genMultistateValue", attribute: "presentValue", description: "Voltage threshold", unit: "V", access: "ALL", value_min: 4, value_max: 340, value_step: 1, reporting: false }),
        enum_lookup(#{ name: "voltage_type", lookup: [["AC", 0], ["DC", 1], ["DC_COUNTER", 2]], cluster: "genMultistateOutput", attribute: "presentValue", description: "Mode", access: "ALL", reporting: false }),
        identify(#{ is_sleepy: true }),
        battery(#{ percentage: true, voltage: true, low_status: true, percentage_reporting: false }),
        local::pulse_counter(),
    ],
});
