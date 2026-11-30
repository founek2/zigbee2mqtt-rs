// Alchemy AL8TC13W-AP — Downlight with tuneable white
// Port of the zigbee-herdsman-converters definition (src/devices/alchemy.ts, "AL8TC13W-AP").

device(#{
    zigbee_model: ["AL8TC13W-AP"],
    model: "AL8TC13W-AP",
    vendor: "Alchemy",
    description: "Downlight with tuneable white",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
