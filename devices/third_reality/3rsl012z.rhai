// Third Reality 3RSL012Z — Smart light BR30
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSL012Z").

device(#{
    zigbee_model: ["3RSL012Z"],
    model: "3RSL012Z",
    vendor: "Third Reality",
    description: "Smart light BR30",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
