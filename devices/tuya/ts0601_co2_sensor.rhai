// Tuya TS0601_co2_sensor — NDIR co2 sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_co2_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ogkdpgy2" },
    ],
    model: "TS0601_co2_sensor",
    vendor: "Tuya",
    description: "NDIR co2 sensor",

    exposes: [
        e::co2(),
    ],

    from_zigbee: [tuya::fz_air_quality()],
});
