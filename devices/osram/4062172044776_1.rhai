// OSRAM 4062172044776_1 — Zigbee 3.0 DALI CONV LI dimmer for DALI-based luminaires (only one device)
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4062172044776_1").

device(#{
    zigbee_model: ["Zigbee 3.0 DALI CONV LI", "Zigbee 3.0 DALI CONV LI\u0000"],
    model: "4062172044776_1",
    vendor: "OSRAM",
    description: "Zigbee 3.0 DALI CONV LI dimmer for DALI-based luminaires (only one device)",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
