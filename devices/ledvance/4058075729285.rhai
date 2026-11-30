// LEDVANCE 4058075729285 — SMART+ Plug UK
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729285").

device(#{
    zigbee_model: ["PLUG UK T", "PLUG EU T"],
    model: "4058075729285",
    vendor: "LEDVANCE",
    description: "SMART+ Plug UK",
    white_label: [
        #{ vendor: "LEDVANCE", model: "4058075729261", description: "SMART+ Plug EU", fingerprint: [#{ model_id: "PLUG EU T" }] },
    ],
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true, power_on_behavior: false }),
    ],
});
