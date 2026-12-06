// Paul Neuhaus 100.110.51 — Q-FLAG LED panel, Smart-Home CCT
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "100.110.51").

device(#{
    zigbee_model: ["JZ-CT-Z01"],
    model: "100.110.51",
    vendor: "Paul Neuhaus",
    description: "Q-FLAG LED panel, Smart-Home CCT",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
