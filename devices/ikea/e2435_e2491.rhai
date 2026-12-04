// IKEA E2435/E2491 — TOFSMYGGA/GRILLPLATS smart plug (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2435/E2491").

device(#{
    zigbee_model: ["GRILLPLATS Plug\u0000", "GRILLPLATS Plug"],
    model: "E2435/E2491",
    vendor: "IKEA",
    description: "TOFSMYGGA/GRILLPLATS smart plug (Matter)",
    white_label: [
        #{ vendor: "IKEA", model: "E2435", description: "TOFSMYGGA smart plug (Matter)" },
        #{ vendor: "IKEA", model: "E2491", description: "GRILLPLATS smart plug (Matter)" },
    ],

    extend: [
        on_off(),
        identify(),
    ],
});
