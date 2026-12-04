// Heatit 1444420 — Zig Dim 250W
// Port of the zigbee-herdsman-converters definition (src/devices/heatit.ts, "1444420").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "Heatit Controls AB", model_id: "Dimmer-Switch-ZB3.0" },
    ],
    model: "1444420",
    vendor: "Heatit",
    description: "Zig Dim 250W",

    extend: [
        light(#{ configure_reporting: true, power_on_behavior: false }),
    ],
});
