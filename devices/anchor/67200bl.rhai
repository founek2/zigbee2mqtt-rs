// Anchor 67200BL — Vetaar smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/anchor.ts, "67200BL").

device(#{
    zigbee_model: ["FB56-SKT17AC1.4"],
    model: "67200BL",
    vendor: "Anchor",
    description: "Vetaar smart plug",

    extend: [
        on_off(),
    ],
});
