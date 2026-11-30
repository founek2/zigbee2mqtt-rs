// GE POTLK-WH02 — Outlink smart remote outlet
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "POTLK-WH02").

device(#{
    zigbee_model: ["ZHA Smart Plug"],
    model: "POTLK-WH02",
    vendor: "GE",
    description: "Outlink smart remote outlet",

    extend: [
        on_off(),
    ],
});
