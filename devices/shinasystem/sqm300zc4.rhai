// ShinaSystem SQM300ZC4 — SiHAS remote control 4 full button
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SQM300ZC4").

import "local";

device(#{
    zigbee_model: ["SQM300ZC4"],
    model: "SQM300ZC4",
    vendor: "ShinaSystem",
    description: "SiHAS remote control 4 full button",
    ota: true,
    multi_endpoint: true,

    exposes: [
        e::action(["1_single", "1_double", "1_long", "2_single", "2_double", "2_long", "3_single", "3_double", "3_long", "4_single", "4_double", "4_long"]),
    ],

    from_zigbee: [local::fz_sihas_action()],

    extend: [
        battery(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
