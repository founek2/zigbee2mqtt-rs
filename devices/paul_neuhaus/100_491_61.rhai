// Paul Neuhaus 100.491.61 — Q-MIA LED RGBW wall lamp, 9185-13
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "100.491.61").

device(#{
    zigbee_model: ["Neuhaus RGB+CCT light"],
    model: "100.491.61",
    vendor: "Paul Neuhaus",
    description: "Q-MIA LED RGBW wall lamp, 9185-13",
    omit_optional_level_and_color_params: true,

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
