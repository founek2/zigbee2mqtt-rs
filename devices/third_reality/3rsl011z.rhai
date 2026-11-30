// Third Reality 3RSL011Z — Smart light A19
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSL011Z").

device(#{
    zigbee_model: ["3RSL011Z"],
    model: "3RSL011Z",
    vendor: "Third Reality",
    description: "Smart light A19",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
