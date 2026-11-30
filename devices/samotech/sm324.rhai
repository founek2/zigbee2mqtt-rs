// Samotech SM324 — 220V Zigbee CCT LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM324").

device(#{
    zigbee_model: ["SM324"],
    model: "SM324",
    vendor: "Samotech",
    description: "220V Zigbee CCT LED dimmer",

    extend: [
        light(#{ color_temp: #{ range: [150, 500] }, configure_reporting: true }),
    ],
});
