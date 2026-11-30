// LEDVANCE 4058075173989 — SMART+ indoor undercabinet light
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075173989").

device(#{
    zigbee_model: ["Undercabinet TW Z3"],
    model: "4058075173989",
    vendor: "LEDVANCE",
    description: "SMART+ indoor undercabinet light",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
