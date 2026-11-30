// RTX ZMS4 — Zigbee PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/rtx.ts, "ZMS4").

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_mwd3c2at" },
    ],
    model: "ZMS4",
    vendor: "RTX",
    description: "Zigbee PIR sensor",

    exposes: [
        e::battery_low(),
        e::occupancy(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
