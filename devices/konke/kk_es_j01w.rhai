// Konke KK-ES-J01W — Temperature, relative humidity and illuminance sensor
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-ES-J01W").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TYZB01_fi5yftwv" },
        #{ model_id: "3AFE090103021000" },
    ],
    model: "KK-ES-J01W",
    vendor: "Konke",
    description: "Temperature, relative humidity and illuminance sensor",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::humidity(),
        e::temperature(),
    ],

    from_zigbee: [fz::battery(), fz::humidity(), fz::temperature()],

    extend: [
        illuminance(),
    ],
});
