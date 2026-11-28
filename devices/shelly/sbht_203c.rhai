// Shelly SBHT-203C — Humidity & temperature sensor (BLU H&T ZB)
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).

device(#{
    fingerprint: [#{ model_id: "BLU H&T ZB", manufacturer_name: "Shelly" }],
    model: "SBHT-203C",
    vendor: "Shelly",
    description: "Humidity & temperature sensor",
    extend: [battery(), temperature(), humidity(), identify(#{ is_sleepy: true })],
});
