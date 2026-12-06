// eWeLink MG3-5RZ — Zigbee human presence radar (5.8 GHz)
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "MG3-5RZ").

device(#{
    zigbee_model: ["CK-BL702-MWS-01(7016)"],
    model: "MG3-5RZ",
    vendor: "eWeLink",
    description: "Zigbee human presence radar (5.8 GHz)",

    extend: [
        occupancy(#{ reporting: false }),
        numeric(#{ name: "occupied_to_unoccupied_delay", cluster: 1030, attribute: #{ id: 32, type: 33 }, description: "Ultrasonic occupied → unoccupied delay (seconds)", value_min: 60, value_max: 65535 }),
        numeric(#{ name: "unoccupied_to_occupied_delay", cluster: 1030, attribute: #{ id: 33, type: 33 }, description: "Ultrasonic unoccupied → occupied delay (seconds)", value_min: 0, value_max: 65535 }),
        enum_lookup(#{ name: "occupancy_sensitivity", lookup: [["low", 1], ["medium", 2], ["high", 3]], cluster: 1030, attribute: #{ id: 34, type: 32 }, description: "Sensitivity of human presence detection" }),
    ],
});
