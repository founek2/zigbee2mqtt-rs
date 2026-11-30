// Hampton Bay 54668161 — 12 in. LED smart puff
// Port of the zigbee-herdsman-converters definition (src/devices/hampton_bay.ts, "54668161").

device(#{
    zigbee_model: ["ETI 12-in Puff light"],
    model: "54668161",
    vendor: "Hampton Bay",
    description: "12 in. LED smart puff",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
