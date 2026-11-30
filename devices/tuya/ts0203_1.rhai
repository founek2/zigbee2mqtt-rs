// Tuya TS0203_1 — Door sensor with scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0203_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0203", manufacturer_name: "_TZ3210_jowhpxop" },
    ],
    model: "TS0203_1",
    vendor: "Tuya",
    description: "Door sensor with scene switch",
    white_label: [
        #{ vendor: "Linkoze", model: "LKDSZ001", description: "Door sensor with scene switch", fingerprint: [#{ manufacturer_name: "_TZ3210_jowhpxop" }] },
    ],

    exposes: [
        e::action(["single", "double", "hold"]),
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(), fz::ias_contact_alarm_1_report()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "action", #{ lookup: #{ "single": 0, "double": 1, "hold": 2 } }],
        ]),
    ],
});
