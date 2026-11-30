// Candeo C202.1 — Zigbee LED smart dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C202.1").

device(#{
    zigbee_model: ["HK-DIM-A", "Candeo Zigbee Dimmer", "HK_DIM_A"],
    fingerprint: [
        #{ model_id: "Dimmer-Switch-ZB3.0", manufacturer_name: "Candeo" },
        #{ model_id: "HK_DIM_A", manufacturer_name: "Shyugj" },
    ],
    model: "C202.1",
    vendor: "Candeo",
    description: "Zigbee LED smart dimmer switch",

    extend: [
        light(#{ configure_reporting: true, power_on_behavior: false }),
    ],
});
