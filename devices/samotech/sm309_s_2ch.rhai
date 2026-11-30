// Samotech SM309-S-2CH — Zigbee 2 channel in wall dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM309-S-2CH").

device(#{
    zigbee_model: ["SM309-S-2CH"],
    model: "SM309-S-2CH",
    vendor: "Samotech",
    description: "Zigbee 2 channel in wall dimmer",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        light(#{ endpoint_names: ["1", "2"] }),
    ],
});
