// Enbrighten 43076 — Zigbee in-wall smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/enbrighten.ts, "43076").

device(#{
    zigbee_model: ["43076", "43109", "43102", "43100", "43094", "43084"],
    model: "43076",
    vendor: "Enbrighten",
    description: "Zigbee in-wall smart switch",
    white_label: [
        #{ vendor: "Enbrighten", model: "43109", description: "Zigbee in-wall smart switch", fingerprint: [#{ model_id: "43109" }] },
        #{ vendor: "Enbrighten", model: "43102", description: "Zigbee in-wall tamper-resistant smart outlet", fingerprint: [#{ model_id: "43102" }] },
        #{ vendor: "Enbrighten", model: "43100", description: "Zigbee plug-in outdoor smart switch", fingerprint: [#{ model_id: "43100" }] },
        #{ vendor: "Enbrighten", model: "43094", description: "Zigbee plug-in indoor smart switch with dual outlets on one control", fingerprint: [#{ model_id: "43094" }] },
        #{ vendor: "Enbrighten", model: "43084", description: "Zigbee in-wall smart toggle style switch", fingerprint: [#{ model_id: "43084" }] },
    ],

    extend: [
        identify(),
        on_off(#{ configure_reporting: true, power_on_behavior: false }),
        commands_on_off(#{ commands: ["on", "off"], bind: true }),
    ],
});
