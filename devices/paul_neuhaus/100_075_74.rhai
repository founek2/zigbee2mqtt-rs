// Paul Neuhaus 100.075.74 — Q-VIDAL RGBW ceiling lamp, 6032-55
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "100.075.74").

device(#{
    zigbee_model: ["JZ-RGBW-Z01"],
    model: "100.075.74",
    vendor: "Paul Neuhaus",
    description: "Q-VIDAL RGBW ceiling lamp, 6032-55",
    omit_optional_level_and_color_params: true,
    endpoints: #{ "default": 2 },

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
