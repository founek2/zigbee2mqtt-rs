// Somfy 1871157 — Ysia 1 channel blinds remote
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1871157").

device(#{
    zigbee_model: ["Ysia 1 Zigbee Europe", "Ysia 1 HP Zigbee"],
    model: "1871157",
    vendor: "Somfy",
    description: "Ysia 1 channel blinds remote",
    white_label: [
        #{ vendor: "Somfy", model: "5163664A" },
    ],

    extend: [
        battery(),
        commands_on_off(),
        commands_window_covering(),
    ],
});
