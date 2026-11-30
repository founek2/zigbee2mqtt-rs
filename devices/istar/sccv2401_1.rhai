// iStar SCCV2401-1 — Zigbee 3.0 LED controller, dimmable white 12-36V DC max. 5A
// Port of the zigbee-herdsman-converters definition (src/devices/istar.ts, "SCCV2401-1").

device(#{
    zigbee_model: ["iStar DIM Light"],
    model: "SCCV2401-1",
    vendor: "iStar",
    description: "Zigbee 3.0 LED controller, dimmable white 12-36V DC max. 5A",

    extend: [
        light(#{ turns_off_at_brightness_1: true }),
    ],
});
