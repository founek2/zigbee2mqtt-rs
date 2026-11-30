// ORVIBO DM10ZW — 0-10v dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "DM10ZW").

device(#{
    zigbee_model: ["cb7ce9fe2cb147e69c5ea700b39b3d5b"],
    model: "DM10ZW",
    vendor: "ORVIBO",
    description: "0-10v dimmer",

    extend: [
        light(#{ color_temp: #{ range: [153, 371] } }),
    ],
});
