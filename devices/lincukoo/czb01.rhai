// Lincukoo CZB01 — Wireless switch with 1 button
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "CZB01").

device(#{
    zigbee_model: ["CZB01"],
    model: "CZB01",
    vendor: "Lincukoo",
    description: "Wireless switch with 1 button",

    extend: [
        battery(),
        commands_on_off(),
    ],
});
