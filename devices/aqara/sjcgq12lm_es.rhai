// Aqara SJCGQ12LM-ES — Water leak sensor T1 engineering test version
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.flood.agl02\tF\x01").

device(#{
    zigbee_model: ["lumi.flood.agl02\tF\x01"],
    model: "SJCGQ12LM-ES",
    vendor: "Aqara",
    description: "Water leak sensor T1 engineering test version (no specific battery percentage support, not compatible with Aqara Home app)",

    extend: [ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] })],
});
