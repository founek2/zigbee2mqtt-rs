// The Light Group S32055 — SLC SmartOne TW led dimmable driver 24V/75W
// Port of the zigbee-herdsman-converters definition (src/devices/the_light_group.ts, "S32055").

device(#{
    zigbee_model: ["S32055"],
    model: "S32055",
    vendor: "The Light Group",
    description: "SLC SmartOne TW led dimmable driver 24V/75W",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
