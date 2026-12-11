// TERNCY TERNCY-SD01 — Knob smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "TERNCY-SD01").

import "local";

device(#{
    zigbee_model: ["TERNCY-SD01"],
    model: "TERNCY-SD01",
    vendor: "TERNCY",
    description: "Knob smart dimmer",
    from_zigbee: [local::terncy_raw(), local::fz_knob(), fz::battery(#{ dont_divide_percentage: true })],
    to_zigbee: [],
    extend: [local::aduro_smart_cluster()],
    ota: true,
    exposes: [e::battery(), e::action(["single", "double", "triple", "quadruple", "rotate"]), e::text("direction", access::STATE)],
});
