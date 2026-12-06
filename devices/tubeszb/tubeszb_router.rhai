// TubesZB tubeszb.router — CC2652 Router
// Port of the zigbee-herdsman-converters definition (src/devices/tubeszb.ts, "tubeszb.router").

device(#{
    zigbee_model: ["tubeszb.router"],
    model: "tubeszb.router",
    vendor: "TubesZB",
    description: "CC2652 Router",

    from_zigbee: [fz::linkquality_from_basic()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 8 }),
        zcl::report("genBasic", "zclVersion", 0, 3600, 0, #{ endpoint: 8 }),
    ],
});
