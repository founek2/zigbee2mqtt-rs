// Halemeier HA-ZGMW2-E — LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/halemeier.ts, "HA-ZGMW2-E").

device(#{
    zigbee_model: ["HA-ZGMW2-E"],
    model: "HA-ZGMW2-E",
    vendor: "Halemeier",
    description: "LED driver",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
