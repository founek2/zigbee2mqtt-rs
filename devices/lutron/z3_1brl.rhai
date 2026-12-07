// Lutron Z3-1BRL — Aurora smart bulb dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/lutron.ts, "Z3-1BRL").

import "local";

device(#{
    zigbee_model: ["Z3-1BRL"],
    model: "Z3-1BRL",
    vendor: "Lutron",
    description: "Aurora smart bulb dimmer",
    ota: true,

    exposes: [
        e::action(["brightness"]),
        e::numeric("brightness", access::STATE),
    ],

    from_zigbee: [local::fz_custom_command_move_to_level()],

    extend: [
        battery(),
    ],

    configure: [
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
    ],
});
