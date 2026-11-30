// Tuya SM0201 — Temperature & humidity sensor with LED screen
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SM0201").

device(#{
    fingerprint: [
        #{ model_id: "SM0201", manufacturer_name: "_TYZB01_cbiezpds" },
        #{ model_id: "SM0201", manufacturer_name: "_TYZB01_zqvwka4k" },
    ],
    model: "SM0201",
    vendor: "Tuya",
    description: "Temperature & humidity sensor with LED screen",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity()],
});
