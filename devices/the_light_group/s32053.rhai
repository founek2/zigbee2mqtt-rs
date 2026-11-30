// The Light Group S32053 — SLC SmartOne CV led dimmable driver
// Port of the zigbee-herdsman-converters definition (src/devices/the_light_group.ts, "S32053").

device(#{
    zigbee_model: ["S32053"],
    model: "S32053",
    vendor: "The Light Group",
    description: "SLC SmartOne CV led dimmable driver",

    extend: [
        light(),
    ],
});
