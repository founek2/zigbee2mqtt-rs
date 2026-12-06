// Paul Neuhaus 100.001.96 — Q-LED Lamp RGBW E27 socket
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "100.001.96").

device(#{
    zigbee_model: ["JZD60-J4R150"],
    model: "100.001.96",
    vendor: "Paul Neuhaus",
    description: "Q-LED Lamp RGBW E27 socket",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
