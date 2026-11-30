// BlitzWolf BW-IS9 — ZigBee Water Leak Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/blitzwolf.ts, "BW-IS9").

device(#{
    fingerprint: [
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_eit7p838 " },
    ],
    model: "BW-IS9",
    vendor: "BlitzWolf",
    description: "ZigBee Water Leak Sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
