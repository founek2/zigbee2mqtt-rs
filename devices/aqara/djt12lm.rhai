// Aqara DJT12LM — Vibration sensor T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.vibration.agl01").
// The converters of `lumiVibration` are ported below.

device(#{
    zigbee_model: ["lumi.vibration.agl01"],
    model: "DJT12LM",
    vendor: "Aqara",
    description: "Vibration sensor T1",
    ota: true,

    exposes: [e::action(["shake", "triple_strike", "movement"])],
    from_zigbee: [
        // `{action: {1: "shake", 2: "triple_strike"}[msg.data[45]]}`
        #{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let status = msg.data["45"];
               if status == () { return (); }
               if status == 1 { #{ action: "shake" } } else if status == 2 { #{ action: "triple_strike" } } else { #{} }
           } },
        #{ cluster: "genMultistateInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.presentValue == 1 { #{ action: "triple_strike" } } },
        #{ cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.movement == 1 { #{ action: "movement" } } },
    ],

    extend: [
        lumi::manu_specific_cluster(),
        enum_lookup(#{
            name: "report_interval",
            lookup: [["1s", 0x01], ["5s", 0x02], ["10s", 0x03]],
            cluster: "manuSpecificLumi",
            attribute: #{ id: 0x0110, type: 0x20 },
            description: "Reporting interval for the device",
            manufacturer_code: lumi::MANUFACTURER_CODE,
            access: access::SET,
            entity_category: "config",
        }),
        enum_lookup(#{
            name: "sensitivity_adjustment",
            lookup: [["high", 1], ["medium", 2], ["low", 3]],
            cluster: "manuSpecificLumi",
            attribute: #{ id: 0x010e, type: 0x20 },
            description: "Sensitivity adjustment for the device",
            manufacturer_code: lumi::MANUFACTURER_CODE,
            access: access::SET,
            entity_category: "config",
        }),
        lumi::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::zigbee_ota(),
        quirk_checkin_interval("1_HOUR"),
    ],
});
