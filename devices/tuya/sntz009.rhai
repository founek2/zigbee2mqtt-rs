// Tuya SNTZ009 — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SNTZ009").

device(#{
    zigbee_model: ["q9mpfhw"],
    model: "SNTZ009",
    vendor: "Tuya",
    description: "Water leak sensor",

    exposes: [
        e::water_leak(),
    ],

    from_zigbee: [tuya::fz_water_leak()],
});
