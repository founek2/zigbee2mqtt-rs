// Legrand 064888 — Wired micromodule switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "064888").

device(#{
    zigbee_model: [" Micromodule switch\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "064888",
    vendor: "Legrand",
    description: "Wired micromodule switch",
    white_label: [
        #{ vendor: "Legrand", model: "199142", description: "Micromodule switch" },
        #{ vendor: "BTicino", model: "3584C", description: "Connected lighting micromodule" },
    ],
    ota: true,

    from_zigbee: [fz::identify()],
    to_zigbee: [legrand::tz_identify()],

    extend: [
        on_off(),
    ],

    configure: [
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
    ],
});
