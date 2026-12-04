// HZC Electric D077-ZG — Zigbee dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/hzc_electric.ts, "D077-ZG").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "Shyugj", model_id: "Dimmer-Switch-ZB3.0" },
    ],
    model: "D077-ZG",
    vendor: "HZC Electric",
    description: "Zigbee dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
