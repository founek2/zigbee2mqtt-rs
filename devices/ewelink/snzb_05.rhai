// eWeLink SNZB-05 — Zigbee water sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "SNZB-05").

device(#{
    zigbee_model: ["SNZB-05", "CK-TLSR8656-SS5-01(7019)", "CK-TLSR8656-Z23SE11HW-01(7019)"],
    model: "SNZB-05",
    vendor: "eWeLink",
    description: "Zigbee water sensor",
    white_label: [
        #{ vendor: "eWeLink", model: "CK-TLSR8656-SS5-01(7019)", fingerprint: [#{ type: "EndDevice", manufacturer_name: "eWeLink", model_id: "CK-TLSR8656-SS5-01(7019)" }] },
        #{ vendor: "eWeLink", model: "CK-TLSR8656-Z23SE11HW-01(7019)", fingerprint: [#{ type: "EndDevice", manufacturer_name: "eWeLink", model_id: "CK-TLSR8656-Z23SE11HW-01(7019)" }] },
    ],

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
