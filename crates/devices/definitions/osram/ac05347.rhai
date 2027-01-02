// OSRAM AC05347 — SMART+ spot GU10 tunable white
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/osram/smartplusac05347.py
// (zha-quirks 2.6.0): a color temperature light on endpoint 3 with OSRAM's light cluster, the
// building block of OSRAM's tunable white lights in zigbee2mqtt. The quirk doesn't give the color
// temperature range: 153 to 370 mired (6500 to 2700 K) is that of OSRAM's other tunable white spots.

device(#{
    zigbee_model: ["Smart+ AC05347"],
    model: "AC05347",
    vendor: "OSRAM",
    description: "SMART+ spot GU10 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
