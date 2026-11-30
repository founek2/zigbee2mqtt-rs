// SLC S32052 — SLC SmartOne Driver CC LED dimmable driver 2CH TW 350-1500mA 50W
// Port of the zigbee-herdsman-converters definition (src/devices/the_light_group.ts, "S32052").

device(#{
    zigbee_model: ["S32052"],
    model: "S32052",
    vendor: "SLC",
    description: "SLC SmartOne Driver CC LED dimmable driver 2CH TW 350-1500mA 50W",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
