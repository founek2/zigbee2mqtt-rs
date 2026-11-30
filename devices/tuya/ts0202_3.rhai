// Tuya TS0202_3 — Motion detector with illuminance
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0202_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TYZB01_vwqnz1sn" },
    ],
    model: "TS0202_3",
    vendor: "Tuya",
    description: "Motion detector with illuminance",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), fz::ias_occupancy_alarm_1_report()],

    extend: [
        illuminance(),
        tuya::base(),
    ],
});
