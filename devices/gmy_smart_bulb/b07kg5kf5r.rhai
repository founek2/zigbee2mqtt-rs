// GMY Smart Bulb B07KG5KF5R — GMY Smart bulb, 470lm, vintage dimmable, 2700-6500k, E27
// Port of the zigbee-herdsman-converters definition (src/devices/gmy.ts, "B07KG5KF5R").

device(#{
    zigbee_model: ["CCT box"],
    model: "B07KG5KF5R",
    vendor: "GMY Smart Bulb",
    description: "GMY Smart bulb, 470lm, vintage dimmable, 2700-6500k, E27",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
