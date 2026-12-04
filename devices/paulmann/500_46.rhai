// Paulmann 500.46 — SmartHome Zigbee MaxLED tunable white controller max. 144W / 24V DC
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "500.46").
// The fingerprint also matches 50064's `{CCT, Paulmann Licht GmbH}`. herdsman lists candidates in
// reverse definition order, so the later 500.46 wins that tie; `priority: 1` gives the same result
// here (herdsman's fingerprint has no priority).

device(#{
    zigbee_model: ["500.46"],
    fingerprint: [
        #{ model_id: "CCT", manufacturer_name: "Paulmann Licht GmbH", date_code: "20190515", priority: 1 },
    ],
    model: "500.46",
    vendor: "Paulmann",
    description: "SmartHome Zigbee MaxLED tunable white controller max. 144W / 24V DC",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
