// Sylvania 72922-A — SMART+ Smart Plug
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "72922-A").

device(#{
    zigbee_model: ["PLUG"],
    model: "72922-A",
    vendor: "Sylvania",
    description: "SMART+ Smart Plug",
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true }),
    ],
});
