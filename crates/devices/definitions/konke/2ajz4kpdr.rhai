// Konke 2AJZ4KPDR — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "2AJZ4KPDR").

device(#{
    // "3AFE140104020015": from ZHA (zhaquirks/konke/magnet.py, zha-quirks 2.6.0), not in zigbee2mqtt.
    zigbee_model: ["3AFE130104020015", "3AFE270104020015", "3AFE280104020015", "3AFE140104020015"],
    model: "2AJZ4KPDR",
    vendor: "Konke",
    description: "Contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],
});
