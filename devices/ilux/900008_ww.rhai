// ilux 900008-WW — Dimmable A60 E27 LED Bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ilux.ts, "900008-WW").

device(#{
    zigbee_model: ["LEColorLight"],
    model: "900008-WW",
    vendor: "ilux",
    description: "Dimmable A60 E27 LED Bulb",

    extend: [
        light(),
    ],
});
