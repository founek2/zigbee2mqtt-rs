// TERNCY TERNCY-PP01 — Awareness switch
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "TERNCY-PP01").

import "local";

device(#{
    zigbee_model: ["TERNCY-PP01"],
    model: "TERNCY-PP01",
    vendor: "TERNCY",
    description: "Awareness switch",
    from_zigbee: [fz::occupancy_with_timeout(), local::terncy_raw(), fz::battery(#{ dont_divide_percentage: true })],
    to_zigbee: [],
    exposes: [e::occupancy(), e::action(["single", "double", "triple", "quadruple"])],
    extend: [
        local::aduro_smart_cluster(),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 }, description: "Measured temperature value", unit: "°C", scale: 10, access: "STATE_GET" }),
        illuminance(),
    ],
});
