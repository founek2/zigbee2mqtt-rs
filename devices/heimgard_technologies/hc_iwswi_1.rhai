// Heimgard Technologies HC-IWSWI-1 — In wall light switch
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HC-IWSWI-1").

device(#{
    zigbee_model: ["HC-IWSWI-1"],
    model: "HC-IWSWI-1",
    vendor: "Heimgard Technologies",
    description: "In wall light switch",

    exposes: [
        e::switch_(),
    ],

    from_zigbee: [fz::on_off()],
    to_zigbee: [tz::identify(), tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
