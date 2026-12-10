// Somfy 9028412A — Glydea Curtain motor Zigbee module
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "9028412A").

device(#{
    zigbee_model: ["Glydea Ultra Curtain"],
    model: "9028412A",
    vendor: "Somfy",
    description: "Glydea Curtain motor Zigbee module",

    extend: [
        somfy::glydea_window_covering(),
    ],
});
