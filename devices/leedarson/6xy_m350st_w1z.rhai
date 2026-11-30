// Leedarson 6xy-M350ST-W1Z — PAR16 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "6xy-M350ST-W1Z").

device(#{
    zigbee_model: ["TWGU10Bulb02UK"],
    model: "6xy-M350ST-W1Z",
    vendor: "Leedarson",
    description: "PAR16 tunable white",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
