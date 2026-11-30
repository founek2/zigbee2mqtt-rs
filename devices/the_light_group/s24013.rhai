// The Light Group S24013 — SLC SmartOne AC dimmer mini 200W Zigbee LN
// Port of the zigbee-herdsman-converters definition (src/devices/the_light_group.ts, "S24013").

device(#{
    zigbee_model: ["S24013"],
    model: "S24013",
    vendor: "The Light Group",
    description: "SLC SmartOne AC dimmer mini 200W Zigbee LN",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
