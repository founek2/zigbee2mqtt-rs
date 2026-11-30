// eWeLink CK-TLSR8656-SS5-01(7035) — Zigbee smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "CK-TLSR8656-SS5-01(7035)").

device(#{
    zigbee_model: ["CK-TLSR8656-SS5-01(7035)", "CK-TLSR8656-Z123SE22DY-01(7035)"],
    model: "CK-TLSR8656-SS5-01(7035)",
    vendor: "eWeLink",
    description: "Zigbee smoke alarm",
    white_label: [
        #{ vendor: "eWeLink", model: "CK-TLSR8656-Z123SE22DY-01(7035)", fingerprint: [#{ model_id: "CK-TLSR8656-Z123SE22DY-01(7035)", manufacturer_name: "eWeLink" }] },
    ],
    ota: true,

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1"] }),
        binary(#{ name: "tamper", cluster: 64529, attribute: #{ id: 8192, type: 32 }, description: "Tamper-proof status", value_on: [true, 1], value_off: [false, 0], manufacturer_code: 4742, access: "STATE_GET" }),
    ],

    configure: [
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["zoneStatus", "zoneState", "iasCieAddr", "zoneId"], #{ endpoint: 1 }),
    ],
});
