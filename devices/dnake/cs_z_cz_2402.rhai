// DNAKE CS-Z-CZ-2402 — Smart socket
// Port of the zigbee-herdsman-converters definition (src/devices/dnake.ts, "CS-Z-CZ-2402").

device(#{
    zigbee_model: ["CS-Z-CZ-2402"],
    model: "CS-Z-CZ-2402",
    vendor: "DNAKE",
    description: "Smart socket",

    extend: [
        on_off(),
    ],
});
