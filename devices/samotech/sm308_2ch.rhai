// Samotech SM308-2CH — Zigbee 2 channel in wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM308-2CH").

device(#{
    zigbee_model: ["SM308-2CH"],
    model: "SM308-2CH",
    vendor: "Samotech",
    description: "Zigbee 2 channel in wall switch",
    multi_endpoint_skip: ["power", "energy", "voltage", "current"],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        electricity_meter(),
    ],
});
