// Lincukoo G91E-ZH — Zigbee Router
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "G91E-ZH").

device(#{
    zigbee_model: ["G91E-ZH", "G94E"],
    model: "G91E-ZH",
    vendor: "Lincukoo",
    description: "Zigbee Router",
    white_label: [
        #{ vendor: "Lincukoo", model: "G94E", fingerprint: [#{ model_id: "G94E" }] },
    ],
});
