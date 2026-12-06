// Tuya TS0601_water_sensor — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_water_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qq9mpfhw" },
    ],
    model: "TS0601_water_sensor",
    vendor: "Tuya",
    description: "Water leak sensor",
    white_label: [
        #{ vendor: "NEO", model: "NAS-WS02B0" },
    ],

    exposes: [
        e::water_leak(),
    ],

    from_zigbee: [tuya::fz_water_leak()],
});
