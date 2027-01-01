// Innr SP 240 — Smart plug (EU)
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SP 240").

device(#{
    zigbee_model: ["SP 240", "SP 242", "SP 244"],
    model: "SP 240",
    vendor: "Innr",
    description: "Smart plug (EU)",
    version: "0.0.1",
    white_label: [
        #{ vendor: "Innr", model: "SP 242", description: "Smart plug (UK)", fingerprint: [#{ model_id: "SP 242" }] },
        #{ vendor: "Innr", model: "SP 244", description: "Smart plug (US)", fingerprint: [#{ model_id: "SP 244" }] },
    ],
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
