// SONOFF ZBMINI — Zigbee two way smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["01MINIZB"],
    model: "ZBMINI",
    vendor: "SONOFF",
    description: "Zigbee two way smart switch",
    extend: [on_off(#{ power_on_behavior: false }), force_power_source("Mains (single phase)")],
});
