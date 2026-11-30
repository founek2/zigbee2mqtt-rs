// LELLKI JZ-ZB-001 — Smart plug (without power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "JZ-ZB-001").

device(#{
    zigbee_model: ["JZ-ZB-001"],
    model: "JZ-ZB-001",
    vendor: "LELLKI",
    description: "Smart plug (without power monitoring)",

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
