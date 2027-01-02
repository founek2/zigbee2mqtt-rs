// Leviton ZK700-D0W — Zigbee dimmer
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/leviton/dimmer.py
// (zha-quirks 2.6.0), which covers the LU107 too: the device doesn't answer its level commands
// with a default response, so none is asked for (`disable_default_response`, as zigbee2mqtt does
// for Leviton's ZS057).

device(#{
    zigbee_model: ["ZK700-D0W"],
    model: "ZK700-D0W",
    vendor: "Leviton",
    description: "Zigbee dimmer",
    disable_default_response: true,
    white_label: [
        #{ vendor: "Leviton", model: "LU107", description: "Zigbee dimmer", fingerprint: [#{ model_id: "LU107" }] },
    ],
    fingerprint: [
        #{ model_id: "LU107" },
    ],

    extend: [
        light(#{ effect: false, configure_reporting: true }),
    ],
});
