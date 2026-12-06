// Konke 2AJZ4KPBS — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "2AJZ4KPBS").

device(#{
    zigbee_model: ["3AFE14010402000D", "3AFE27010402000D", "3AFE28010402000D"],
    model: "2AJZ4KPBS",
    vendor: "Konke",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],
});
