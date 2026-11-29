// ClickSmart+ CSP051 — 1 gang smart dimmer switch module without neutral
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CSP051").

device(#{
    fingerprint: [
        #{ model_id: "TS110F", manufacturer_name: "_TZ3000_estfrmup" },
        #{ model_id: "TS110F", manufacturer_name: "_TZ3000_ktuoyvt5" },
    ],
    model: "CSP051",
    vendor: "ClickSmart+",
    description: "1 gang smart dimmer switch module without neutral",
    white_label: [
        #{ vendor: "Lonsonho", model: "QS-Zigbee-D02-TRIAC-L", description: "1 gang smart dimmer switch module without neutral", fingerprint: [#{ manufacturer_name: "_TZ3000_ktuoyvt5" }] },
    ],

    extend: [
        light(),
    ],
});
