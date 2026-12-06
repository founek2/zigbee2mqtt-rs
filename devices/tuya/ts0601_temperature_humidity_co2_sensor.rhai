// Tuya TS0601_temperature_humidity_co2_sensor — CO2 sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_temperature_humidity_co2_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ogkdpgy2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3ejwxpmu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_3ejwxpmu" },
    ],
    model: "TS0601_temperature_humidity_co2_sensor",
    vendor: "Tuya",
    description: "CO2 sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::co2(),
    ],

    from_zigbee: [tuya::fz_air_quality()],
});
