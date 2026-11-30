// Sinopé RM3250ZB — 50A Smart electrical load controller
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "RM3250ZB").

device(#{
    zigbee_model: ["RM3250ZB"],
    model: "RM3250ZB",
    vendor: "Sinopé",
    description: "50A Smart electrical load controller",

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
